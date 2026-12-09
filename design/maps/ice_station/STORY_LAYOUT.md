# RIMEWELL: the story layout

**Status: approved by the user with changes (DIRECTION_LOG 70, 2026-12-09); not built yet.** The answers are in
section 15, and the changes they asked for are worked in: two lifts on station power in place of the drift ramps
(section 6.1), the Cat Barn's gantry hall and Loft (section 6.2), no drop-pod husks, and sections 2-4 as a reference
for other maps, not a standard. It answers DIRECTION_LOG 66 ("maps need a
story: points of interest, not scattered cover") and the user's follow-ups on the same day: views must be limited by
the place itself, sniper nests are points of interest, the space between the big places is filled with small places
that each tell a story, and the whole site must feel **built by people for their own reasons**, never like a
paintball field.

RIMEWELL is the pilot. Sections 2, 3 and 4 (the real place test, the small-places rule, the sightline rules) are a
**reference** for the other maps' story passes (`design/maps/STORY_PASS_BRIEF.md`), not a standard: the rules are
per map (DIRECTION_LOG 70). Each map takes the questions and sets its own spacing, counts and view distances; a
city, a wreck or a reef will not share an ice shelf's numbers.

![plan](story_plan.png)

![before and after](story_before_after.png)

| File | What it is |
|---|---|
| `STORY_LAYOUT.md` | This document. |
| `story_plan.svg`, `story_plan.png` | The top-down plan, to scale (2380 px wide): places, roads in use and drifted, the perimeter, utilities, spawns, extracts, main routes, view blockers, long lanes, nest view cones, open zones, the 21 small places, the two lifts. |
| `story_before_after.png` | Today's in-game top view next to the plan. The in-game picture is a 16:9 shot, so it shows the middle 550 m of the map's 800 m; the plan shows all of it. |
| `src/make_story_plan.py` | The plan's data and drawing code. It reads the kept layout from `make_plan.py`, prints the checks quoted below, and builds the before/after sheet. |
| `MAP.md`, `plan.png` | The first design. Its systems (the whiteout, the core pull, power, the radar, thin ice, the boss, loot boxes) all stand. Where this document differs on layout, this document wins once approved. |

Regenerate:

```bash
cd "F:/git/val etf/design/maps/ice_station/src" && python make_story_plan.py
"C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --hide-scrollbars --screenshot=story_plan.png --window-size=2380,1410 file:///F:/git/val%20etf/design/maps/ice_station/story_plan.svg
python make_story_plan.py --before-after
```

**In short.** Every building stays where it is built. What changes is everything between them: the loop road round
nothing becomes roads that go from somewhere to somewhere; the two 55 m ramps become two lifts that run on station
power (a big freight lift at the ice pier, a small hoist by the slump), with a 9 m road cut and a crevasse gully for
when the power is off; about 1,330 evenly spread fill pieces go, and cover comes from about 30 places that each have a
reason (a cargo yard, a waste yard, two gates, a field camp, a stranded snowcat...); the drill gets a security fence
with gates and two towers; the windward side gets a snow-fence line; and every long view is either blocked on purpose
or kept on purpose as a named lane.

---

## 1. Research: what was studied, and what was taken

Principles only. No layout, building or prop here is taken from another game (CLAUDE.md).

### 1.1 Sources

Game maps and level design:

- 80 Level, interviews with Battlestate on building Escape from Tarkov's locations: each level designer owns an area
  and places props "so the space feels lived-in"; guidance is meant to read as part of the geography, not an overlay.
  <https://80.lv/articles/full-circle-building-terminal-escape-from-tarkov-s-final-location>,
  <https://80.lv/articles/escape-from-tarkov-game-tech-overview/>
- PC Gamer and PCGamesN guides to Tarkov's Customs and Woods: hidden stashes sit between the named places and players
  build routes through them; Woods is the long-view map and is treated as the hard one.
  <https://www.pcgamer.com/escape-from-tarkov-customs-map-exits>,
  <https://www.pcgamesn.com/escape-from-tarkov/customs-map-guide-extracts-stashes>,
  <https://www.pcgamesn.com/escape-from-tarkov/woods-map-extracts-eft>
- Tarkov's Lighthouse: its long open lanes were a known problem, and the rework added barricades to break them.
  <https://allthings.how/escape-from-tarkov-1-1-5-0-what-changed-on-the-reworked-lighthouse/>,
  <https://www.nme.com/guides/escape-from-tarkov-lighthouse-map-guide-3124863>
- Hunt: Showdown: Crytek's level design dev diary and the Mammon's Gulch interviews (long sightlines broken up, more
  cover for attackers, more ways into the boss building; lines trimmed on purpose where scoped rifles should work).
  <https://www.huntshowdown.com/news/hunt-developers-discuss-level-design-in-latest-dev-diary>,
  <https://shacknews.com/article/141007/hunt-showdown-1896-mammons-gulch-dev-interview>,
  <https://huntshowdown.com/news/stillwater-and-lawson-details-of-the-compound-changes-coming-with-up>,
  <https://80.lv/articles/the-development-of-hunt-showdown>
- Arc Raiders: maps based on real places; "you're never far from a point of interest"; the player should "always have
  time to understand and react"; map conditions (night, storm) change a known map.
  <https://www.pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife>,
  <https://kotaku.com/arc-raiders-pvpve-extraction-maps-embark-studios-2000639945>,
  <https://www.destructoid.com/all-arc-raiders-map-conditions-weekend-1-and-how-they-work/>,
  <https://www.pcgamer.com/games/third-person-shooter/arc-raiders-dam-battlegrounds-key-locations>
- DayZ (player guides, not developer statements): the best loot sits in remote, guarded, recognisable military sites,
  and a ladder of risk leads to them.
  <https://server.nitrado.net/en-US/guides/dayz-chernarus-map-guide-every-zone-by-gear-tier>
- Landmarks, spacing and legibility: "A taxonomy of weenies" (tall landmarks and breadcrumbs), "Realism and legibility
  in open world level design", "Prospect and refuge", "The importance of content spacing", the POIs diversity rule, and
  the widely quoted "something every 40 seconds" heuristic (its origin is not confirmed by a studio source).
  <https://gamedeveloper.com/design/a-taxonomy-of-weenies-the-landmarks-that-define-i-ghost-of-tsushima-i->,
  <https://gamedeveloper.com/design/realism-and-legibility-in-open-world-level-design>,
  <https://gamedeveloper.com/design/prospect-and-refuge>,
  <https://gamedeveloper.com/design/the-importance-of-content-spacing-and-level-design-in-free-roam-games->,
  <https://medium.com/my-games-company/how-to-make-an-exciting-open-world-the-pois-diversity-rule-90de6d748eac>,
  <https://resetera.com/threads/40-second-rule-of-open-world-games.142132>

Real polar stations and ice camps:

- WAIS Divide camp layout (a real deep-drilling camp): a town line, tent city, parallel cargo lines, fuel bladders
  beside the skiway. <https://www.waisdivide.unh.edu/docs/WAIS-Camp-Layout_2016-2017.pdf>
- Australian Antarctic Division, buildings: placed so drift is least, long sides along the prevailing wind.
  <https://www.antarctica.gov.au/living-and-working/stations/amenities-and-operations/buildings-and-structures/aanbus-buildings/>
- Snow drifting round buildings: a lee drift about five times the building's height; wind scours under raised floors;
  stilts keep a building clear. <https://web.mit.edu/parmstr/Public/NRCan/CanBldgDigests/cbd146_e.html>,
  <https://cambridge.org/core/services/aop-cambridge-core/content/view/0981341380B79D2109DC7F4F62864179/S0260305500005450a.pdf/snow-control-studies-of-elevated-buildings-in-the-antarctic.pdf>
- US Antarctic Program master plans and field manual: elevated station, fuel on a berm kept away from the buildings,
  flagged routes judged safe for vehicles, camp spacing planned for whiteouts, cargo staged centrally.
  <https://www.usap.gov/news/documents/SouthPoleMasterPlan.pdf>,
  <https://www.usap.gov/news/documents/McMurdoMasterPlan_2.1.pdf>,
  <https://www.usap.gov/USAPgov/travelAndDeployment/documents/USAP-Continental-Field-Manual.pdf>

**What the search did not find,** so the points below rest on general knowledge and are marked as such: developer
statements on how Tarkov or Arc Raiders space their small places or handle fog and sniper spots (only guides and
interviews turned up); black-flag conventions for crevasses and rope hand lines between buildings (common polar
practice, not confirmed by a source found here); the derrick's escape line (drilling rigs carry one from the monkey
board; from general knowledge).

### 1.2 The principles taken

1. **A place first, a level second.** The maps people remember are plausible sites (a customs yard, a dam, a
   spaceport) that someone would have built anyway. Fights happen in them; they were not laid out for fights.
2. **A ladder of risk.** The best loot is in the most guarded, most recognisable place, and the way to it passes
   gates, fences and overlooks that tell the player the risk is rising.
3. **Roads, fences and gates frame a site.** They are what makes a set of buildings read as one place, they give
   players a mental map, and their gates are natural chokepoints.
4. **Cover is what the place holds.** A yard has stacks because it is a yard. Where a place would hold nothing, there
   is nothing, and the designer uses terrain instead.
5. **Small places between the big ones** keep a walk from feeling empty: a stash, a camp, a wreck. Each is a one-look
   story, gives a small reason to stop, and happens to be cover on a route.
6. **Landmarks to steer by.** A few tall things, each a different shape, visible from far: here the derrick, the dome,
   the ship, the plane's orange fin, the met mast.
7. **Long views are designed.** Good maps break long lines on purpose and keep a few on purpose. Where they did not
   (Lighthouse's first version), they went back and broke them.
8. **Weather changes a known map,** it does not replace layout: a storm on top of a readable site is a twist; a
   storm on top of an open field is the only cover there is.
9. **Real ice stations are shaped by wind, fuel and whiteouts:** buildings and cargo lie along the wind; drifts form
   in lees and nowhere else; fuel is kept apart; the skiway lies roughly along the wind with its fuel beside it;
   routes are flagged; science sites and dangerous ground are out at a distance and marked.

---

## 2. The real place test (a reference for other maps)

The main test for this design. RIMEWELL passes when each line below is true. Other maps may take the list as a
starting point and change it to fit: answer each line your way, and mark on your plan what you kept although it
fails.

| # | The test | RIMEWELL |
|---|---|---|
| 1 | **Who and why.** One paragraph says who built the site, what for, what happened, who is there now. | Section 5. |
| 2 | **Every object has an owner and a job.** For anything on the map you can say who put it there and what for. "Cover" is never the answer. | Sections 6 and 7 give each place's reason. |
| 3 | **Nothing exists to be cover.** No lone wall, crate, barrier or drift in open ground. Cover is a side effect of the site's own things being where they would be. | The open-ground fill goes (section 13). |
| 4 | **No even spacing, no symmetry** that function does not ask for. Things cluster where the work was, and thin out away from it. | Places cluster on the roads; the Fetch and the plains are nearly empty. |
| 5 | **Roads go from somewhere to somewhere,** by the easiest ground, and every road was needed. Paths are worn where people walked. | Section 8. The loop round nothing goes. |
| 6 | **Buildings face what they serve.** Doors to the road, loading doors to the yard, service sides to service areas. | The Cat Barn's doors on the spine and the Knoll Road; the drill house's roller door to the Assay Gate; the Stilts' stairs to the Ship Road. |
| 7 | **Safety distances are kept.** Fuel away from living quarters and not upwind of them; waste downwind; dangerous ground marked. | Fuel farm 110 m from the Stilts, its smoke blown past them (wind from the SSE); Retro Yard on the lee rim; black flags round the crevasses. |
| 8 | **Utilities run the shortest practical way** from a source to a consumer, and you can follow each one. | Section 8.3. |
| 9 | **The weather has shaped it.** Wind, snow, water or sun leave marks that follow one rule everywhere. | One wind (from the SSE). Drifts only in lees and behind fences; scoops on windward sides; the skiway 20 degrees off the wind. |
| 10 | **Big shapes have a cause and a size from that cause.** A ramp is as wide as what used it. | Section 10. |
| 11 | **The event left one consistent mark.** What went wrong is visible, and all its traces agree. | The blowout fan, the flattened fence, the abandoned pull at the Cut, the bags at the Air Gate. |
| 12 | **Who came after left their own layer,** distinct from the builders'. | The squatters' camp, the lifeboat camp, the scout team's wrecks: scavengers' things look different from station things. No drop-pod husks (DIRECTION_LOG 70). |
| 13 | **Then gameplay is checked inside it,** and fixed only by moving real things the way a real site might have them. | Section 12. The two exceptions are below. |

**Kept although it fails or strains the test** (marked K2 and K3 on the plan; K1, zipline Z1, is solved: the user
approved re-dressing it as the radar's supply ropeway, ending at a mast in the Cat Barn's yard, not on its roof):

| Mark | What | Why it strains | Why kept | A cheaper-to-defend alternative |
|---|---|---|---|---|
| K2 | Two guard towers on a research site | Scientists do not build guard towers. | The user asked for watchtowers and approved them (question 2), the lore supports security (rime glass was the colony's most valuable product), and the station's PICKET turrets need posts. | None needed. |
| K3 | The knoll's two rock shoulders beside its ledge | They are shaped so the ledge sees a 54 degree slice, not the whole station. Natural-looking, but placed for gameplay. | A 32 m perch that sees everything breaks the sightline rule. | Lower the ledge instead; that loses the map's best nest. |

---

## 3. Small points of interest: the rule (a reference for other maps)

The space between the big places must not feel empty, and the answer is not scatter. It is a thin layer of **small
places**, each a one-look story. The idea carries to other maps; the numbers in the spacing table are RIMEWELL's
own, for an open ice shelf crossed at a sprint.

**What a small place is.**

- **One story a player reads at a glance,** from 20 m: what happened here, in three to seven objects. A stranded
  snowcat with a thrown track, its sledge half unloaded. Never one object alone, never "a crate".
- **Small:** inside a 15 x 15 m square.
- **It belongs to a system of the site:** it is on a road or flag line, at a utility, at a science site, or it is the
  trace of someone who came later. If you cannot say which, it does not belong.
- **A small reason to stop:** one low-tier container or a couple of ground items, sometimes a tool (a siren, a
  lamp, a hand pump). Never more than a big place gives.
- **Cover by accident:** it gives one or two pieces of hard cover, facing wherever the story left them.
- **Odd is welcome** when it reads: a squatters' camp dug into a lee drift, a lifeboat dragged onto the ice.

**Spacing.**

| Rule | Number | RIMEWELL (from `make_story_plan.py`) |
|---|---|---|
| A walk between two big places passes something every 15-20 s at a sprint | 100-140 m apart along likely routes | median nearest neighbour 82 m over 41 places |
| Nowhere a player can stand is far from every place | at most 150 m, except the declared open zones' middles and the map's corners | the emptiest spot is the north-west corner of the sea ice, 182 m |
| Small places keep apart, so each reads alone | at least 60 m between two small places not on the same road stop | met, with one exception: the winch head stands at the Rim Road by the sea cave it serves |
| Open zones stay open | at most 1 small place per 2 ha inside a declared open zone, and none inside a long lane | the Fetch (about 6 ha): 3; the east Fetch: 1; the east plain: 2 at its edges |
| Count | about 25-35 places of all sizes per km² for an open map; more for a built-up one | 41 on 0.69 km² of shelf and sea ice |
| Kinds | no kind more than three times on a map | 21 small places, 17 kinds |

**Placing them, in order:** (1) draw the roads, flag lines and utilities; (2) put a small place where a system has a
natural stop (a junction, a valve, the end of a flag line, a turn-around); (3) add the event's traces (what was
dropped or left when things went wrong); (4) add the later arrivals' traces at the places they would pick (shelter
from the wind, out of sight of the turrets); (5) check the spacing table and move, never add filler.

RIMEWELL's 21 are in section 7.

---

## 4. Sightlines, weather and sniper nests: the rules (a reference for other maps)

The five rules are how RIMEWELL does it; the view distances are this map's and no other's.

**The rules.**

1. **No spot sees most of the map.** On the ground, no view is longer than the map's longest declared lane. From a
   nest, no view covers more than two big places.
2. **Every long view is declared.** It is either blocked by something named (a building, a fence line, a fold) or
   kept as a named lane with a length. The plan shows both.
3. **The layout limits views in the best weather.** Fog and snowfall only shorten them further.
4. **A sniper nest is a point of interest.** It has a story, a limited view cone, a known way up, and a counter (a
   blind side, a flank, or another nest that sees it). No nest sees an always-open extract.
5. **Blockers are the site's own things** (rule 3 of the real place test): buildings, fence lines with their drift
   banks, cargo berms, spoil from the road cut, the cliff's rim, pressure ridges, crevasse lips, rock.

**How far you see, by weather.** Today's data (`rimewell.ron` `whiteout`, `lighting.ron` `rimewell` fog): clear
weather 650 m (fog from 160 m), the whiteout 35 m (fog from 8 m), with a 60 s warning, a 40 s build-up and 30 s of
clearing. Recommended:

| Phase | You see | Share of a raid | Change from today |
|---|---|---|---|
| CLEAR | **420 m** (fog from 140 m) | about 45 % | 650 to 420. The longest lane is 286 m and the longest nest view 270 m, so nothing designed is lost; what goes is the 500-650 m views across the whole site that no gun in the game is tuned for. |
| SNOWFALL (new) | **160 m** (fog from 40 m), steady falling snow | about 35 % | A new phase before and after every whiteout, 90-150 s each side, in place of today's 40 s build-up and 30 s clearing. Every nest's far half goes dark; the lanes shrink to a mid-range fight. |
| WHITEOUT | **35 m** (fog from 8 m) | about 20 % | Unchanged. Hand lines, lamps and the train's lights, as designed. |

The SNOWFALL phase needs a little code (a new phase in `weather.rs` and its fog lerp); the 420 m is one number in
data. The user approved both: 420 m now, SNOWFALL when the weather hookup is built (question 5). Fog cheats are already answered (MAP.md 7.1: the host stops sending far
enemies in a storm); with SNOWFALL the same rule applies at 160 m plus the margin.

**Longest view per zone, clear weather, standing on the ground:**

| Zone | Longest view | What ends it |
|---|---|---|
| The Glass Yard (inside the fence) | 110 m | the drill house, pipe racks, mud tanks, the boarded south and west fence |
| The Stilts | 24 m inside, 60 m in the undercroft | modules, the stilts, drifts under the lee modules |
| The spine road | 140 m (Air Gate to the Assay Gate) | the Cat Barn's corner, the gate's bend |
| Ship Road and the Cut | 120 m; 65 m inside the Cut | the fuel line's trestles, the Shore Gate's spoil berms, the Cut's walls |
| The Rim Road | 150 m | the fan's hummocks, the Retro Yard, the serac |
| The Cargo Lines | 78 m along a berm, 16 m across | the berms and what stands on them |
| **The Fetch** (lane) | **250 m** | the Drift Line's bank to the north, the swales, the ridge |
| **The skiway** (lane) | **286 m** south part, 154 m north part | the plane's gouge and spilled pallets across it at y 430-470; the windrow on its west side |
| **The sea ice** (lane) | **260 m** | pressure ridges 2-4 m, the ship, the cliff |
| The crevasse field | 100 m | crevasse lips and hummocks 1.5 m, the black-flag line marks it |
| West flat, east plain | 180 m | swales, the tank bund, the hangar, the plane |

The cliff's rim has a 1.5 m snow lip (a wind cornice): from the sea ice you do not see onto the shelf, and from the
shelf you do not see the cliff's foot. The boarded south fence of the yard hides a strip 37 m deep behind it from the
knoll's ledge (a 2.5 m wall seen from 20 m higher at 260 m).

**The nine nests.**

| Nest | Story | Height, cone, longest view | Sees | Way up | Counter |
|---|---|---|---|---|---|
| **N1 Monkey board** (derrick) | The derrickman's platform. Wind walls on three sides, as on any rig in this cold. | z 34, 96 degrees to the north-west, 190 m | the Stilts' roofs, the Ship Road, the Shore Gate | the caged stair inside the derrick; Z2 ridden uphill | one stair and one line; blind to the south and east; N2 does not see it but the Stilts' roofs shoot back at 100 m |
| **N2 Knoll ledge** | The radar crew's smoking ledge by the dome's door. | z 32, 54 degrees to the north-north-west, 270 m | the spine's west half, the yard's south fence and South tower, the Old Hatch | the switchback road, two rock chutes | the chutes come up on both blind sides; N9 sees its west chute; the Cat Barn hides everything north-east; Z1 is the way off |
| **N3 Ship's bridge** | The icebreaker's bridge. | z 19, 110 degrees to the east and south-east, 220 m | the ice pier, the Pier Lift's platform all the way up, the Cut's mouth, the sea ice east of the ship | the hull breach and the inside stair; the gangway | blind astern (west) and into the Cut; the rim's lip hides the shelf |
| **N4 Skiway tower** | The flight controller's cab. Windows face the strip; the back wall is radio racks. | z 18, 116 degrees to the east, 200 m | the skiway's middle, the plane, the hangar | the stair on its west side | the stair is on the blind side; N8 looks straight back at it |
| **N5 Met mast platform** | The observers' platform at 9 m, with a storm wall on the windward side. The campaign's SNOWBLIND perch (CANON). | z 21, 110 degrees to the north-west, 200 m | the Power Plant's doors, the Met track, the west flat | one ladder | no cover but the storm wall; blind to the south and east, where X1's path is; the balloon shed's roof is level with it at 25 m |
| **N6 North tower** | Glass Line guard post over the brine pits. | z 18, 110 degrees to the north, 130 m | the Rim Road, the fan, the Retro Yard | a ladder inside the legs | a PICKET turret holds it on FULL power; the flattened fence is under its feet, 20 m away, too steep an angle for its arc |
| **N7 South tower** | Glass Line guard post at the yard's corner. | z 18, 110 degrees to the west, 130 m | the Crew Gate, the Ship Road junction, the Power Road | a ladder inside the legs | blind along the spine to the east, where the Assay Gate is |
| **N8 Plane's tail** | The wreck's tail stands high with its orange fin. | z 17, 68 degrees to the south-west, 200 m | the skiway's north half, the Apron Road, the tower | up the wing, along the fuselage | blind north and east, where S3's route and the Berg Steps come from |
| **N9 Survey cairn** | The first survey's cairn and brass marker on a ridge outcrop, from before the station. | z 34, 76 degrees to the north-east, 230 m | the Fetch's middle, the crashed drone, the knoll's west chute | the saddle path, then along the ridge | open rock, no roof; N2's west shoulder does not hide it from the knoll's road |

SNOWFALL (160 m) cuts every nest to its near half: N2 no longer reaches the spine, N1 no longer reaches the Shore
Gate. A whiteout blinds them all. That is on purpose: a nest is strong for under half the raid.

---

## 5. The site's story

**Who built it and why there.** Rimewell Station is a colony works on Calve's polar shelf, built around colony year
95 to drill for **rime glass**, the crystal halo cores are grown from (CANON; the lore bible's "years 90-125, the big
works"). It stands here because three things meet: the ice is thick enough to hold deep, pure glass; a rock ridge and
knoll give a windbreak and solid ground for the radar; and the shelf ends at a sea-ice edge a supply ship can reach.
About sixty people worked it in the bright half of each year.

**How it worked,** which is why it is laid out as it is. Fuel and heavy cargo came once a season on the icebreaker,
were landed on an ice pier, and at first hauled up a road cut through the cliff. When the loads outgrew the Cut
(drill-mast sections, full fuel sledges), the station built the **Pier Lift** up the cliff face beside it. People and light cargo came by ski plane to
the skiway. A snowcat train hauled everything round a loop: pier, fuel farm, drill, Cat Barn, skiway. Cores came up
the derrick, were logged at the **Assay Gate** (glass was the most valuable thing the colony made, so every tube was
counted out of the fenced **Glass Yard**), and left by beam from the receivers on the derrick, the dome, the ridge
and the ship's mast.

**What happened.** At the end of the year-128 season the drill broke into the chamber under the ice. Brine blew up
the well, sprayed downwind, froze, and flattened the yard's north fence. The season was closing: the ship was at the
pier being loaded, a snowcat was halfway up the Cut with a sledge, the last flight's bags were queued at the Air
Gate. Then the crew were gone. The plane slewed off the skiway with nobody aboard. The ship froze in. (The truth,
for the campaign: the crew went down their own well, and CAIRN staged the rest. The surface only shows a station
that stopped in the middle of a working day.)

**Who is there now.**

- **The Caretakers**, CAIRN's machines, keeping their last orders: the snowcat train still ploughs its loop (which is
  why some roads are clear and others have drifted), plough dogs patrol the east roads, survey drones fly the crevasse
  field and the sea ice, the PICKET turrets wake with the station's power, a walker guards the plane's cargo, and
  KELVIN tends the well.
- **Earlier scavengers and the Unlinked:** frames that dropped before you. A scout team lies in the crevasse field,
  someone camped by a lifeboat on the ship's blind side, and squatters have dug into a lee drift by the hangar.
- **You:** frames from orbit, down by pod, after rime glass and the halo cores grown from it. Up only by beam, from
  the station's own receivers.

**Why this makes a good raid.** The story gives the map a ladder: the edges are empty and safe, the roads lead in,
the gates say "the good part starts here", and the well is in the middle.

---

## 6. The big points of interest

All coordinates are design metres (x east, y north). "Kept" means the building stands where it is built today.

| # | Place | Story | What is in it; its cover, as things that belong | Why go | Size |
|---|---|---|---|---|---|
| 1 | **The Glass Yard** (the Drill), kept, new fence | The reason for the station: the drill house, the derrick, the core store, the brine pits. Fenced because of what came out of it. | Fence x 415-590, y 366-478: **boarded** on the south and west (the windward sides, drift banked against it), mesh on the north and east. Inside: pipe racks on sleepers along the south fence (where trucks from the Assay Gate dropped them), mud tanks by the west wall, the assay office inside the east gate, a core sledge tipped at the gate, the brine pits' berms. The north run is flattened and iced over. | L4: the core store, the core pull, X3, KELVIN. | 175 x 112 m |
| 2 | **The Assay Gate** (new) | The yard's vehicle gate on the spine. Every core tube was weighed and logged here. | A boom barrier, a gate booth, a scanner arch, two barriers forcing a chicane, a floodlight mast, a core sledge with its tubes spilled. A PICKET turret on the booth's roof. | The quiet way into the yard; L3 in the assay office (the driller's cab's secure box moves here, question 9). | 20 x 16 m |
| 3 | **The Crew Gate** (new) | The yard's foot gate, on the worn path and hand line from the Stilts. | A turnstile cage, a boot-brush rack, a notice board, a lamp. | The Stilts' side of the yard, 24 s from the dorms. | 8 x 8 m |
| 4 | **The Stilts**, kept | Where the crew lived, on stilts so the wind scours under them. Their stairs face the Ship Road. | As built. Drift tails only under the two lee (north-west) modules; the windward undercroft is scoured to blue ice. The east modules' walls are rimed with brine from the blowout. | L3; the relay fuse in Comms. | 118 x 78 m |
| 5 | **Power Plant and fuel farm**, kept | Generators and four tanks in a snow bund, 110 m from the dorms and crosswind of them. The fuel line from the ship ends here. | As built: tanks, the bund (kept: a fuel farm has one), the hall. Added: the fuel line's manifold and a hose sledge at the bund's gap; a parked bowser at the hall's door. | L2; the breaker. | 100 x 90 m |
| 6 | **Cat Barn**, kept, with a reason for its height (section 6.2) | The snowcat depot and the station's heavy workshop. It is 10 m to the eaves because a gantry crane runs under its roof, lifting snowcats off their tracks and turning 12 m drill-mast sections. Its doors face the spine (north) and the Knoll Road (south). | As built, plus: the gantry crane with a snowcat hanging from it over the pit, one track off; mast sections on trestles; **the Loft** (the existing parts loft grown to 20 x 12 m, with the dispatcher's office and the mechanics' crew room). Outside the north door: a fuel point, two sledges waiting for the train. In the south yard: the ropeway's mast (Z1). A lee drift 46 m long off its north-west corner. | L2; the Loft's lockers and desk; the train's stop; the ropeway from the knoll. | 70 x 50 m, 10 m tall |
| 7 | **The Cargo Lines** (new) | Where a station keeps what does not fit indoors: four raised snow berms along the wind, so nothing is lost under drift. Between the drill, the Cat Barn and the skiway, because cargo moved between all three. | Four berms, 78 x 6 m, 1 m high, 16 m apart, at x 620-700, y 396-480. On them: containers, crate stacks under tarps, drum pallets, drill-pipe bundles, two loaded sledges. Gaps where the season's last loads were taken. Lanes between berms. | L2 (the cargo sledges move here from the Cat Barn); the covered way from the East Slump to the Assay Gate. | 90 x 85 m |
| 8 | **The Retro Yard** (new) | Waste waiting for the ship: crushed drums, scrap, broken sledges, worn drill bits. On the lee rim, downwind of everything. Its edge went down with the cornice (the East Slump). | A mesh pen x 588-642, y 546-590: skips, drum cages, a scrap heap, flatracks, a baler hut. Debris trails down the slump. | L1, parts and scrap; cover on the Rim Road; the top of the slump. | 54 x 44 m |
| 9 | **Shore Gate, the Cut and the Ice Pier** (new) | The first way cargo got from the ship to the station: a road cut through the 12 m cliff, a gate at its top, a packed-snow pier at its foot. After the lift was built it stayed as the walking way and the way for light loads. | Gate: boom, booth, a light mast, spoil berms from digging the Cut (3 m, both sides). The Cut: 9 m wide (a snowcat and a walking lane), 65 m long, 10.5 degrees; in it a snowcat stopped mid-pull, its sledge slid back against the wall. Pier (x 272-332, y 664-686): the fuel hose on its reel, sledges queued for loading, a pallet stack by the gangway. | L2 on the pier; the way up with the power off; a chokepoint with ways round (the Gully, Z3, the lift on FULL power). | Cut 9 x 65 m; pier 60 x 22 m |
| 9a | **The Pier Lift** (new, section 6.1) | The station's freight lift: how the ship's heavy cargo and fuel sledges came up the cliff. | A 14 x 8 m platform in a bay cut into the rim at x 346-360, a headframe 10 m above the rim with two counterweights in guides down the cliff face, a winch house, a marshalling apron on the rim, an ice road from the pier to its foot. On the platform: the last load, a sledge with a drill-mast section. | The fast, wide way between the pier and the Stilts on FULL power; a landmark seen from all the west sea ice. | bay 14 x 8 m; headframe to z 22 |
| 9b | **The Slump Hoist** (new, section 6.1) | The glaciologists' and waste crew's man-lift down to the sea ice: a cage on a mast bolted to the cliff. The cornice fell right beside it. | A 2.4 x 2.0 m cage on a lattice mast at (680, 600), a landing gantry on the rim by the Retro Yard's gate, a call post at each end, a bent lower landing among the slump's blocks. | The east's way up on FULL power; with the power off the slump is a climb of three jet steps. | cage 2.4 x 2 m; mast 14 m |
| 10 | **The Ship**, kept | The season's supply ship, frozen in at the pier. | As built. Its cargo highline is Z3 (light loads; heavy ones went by the Pier Lift). | L3; X2; N3. | 127 x 24 m |
| 11 | **The Air Gate** (new) | Where the skiway meets the station: arrivals were checked in and their bags weighed. The last flight's bags are still on the sledges. | An arrivals hut (benches, a scale), a boom, a luggage sledge train (duffels), a flag-lined walkway to the strip, a windsock. | L2 duffels; the east way into the station; the hand line to the tower. | 30 x 20 m |
| 12 | **Skiway, tower, the Plane, the Hangar**, kept | The strip lies 20 degrees off the wind. The groomer stopped with the season, so its south third has gone back to rough snow. The plane's gouge crosses the strip to the wreck, with cargo spilled along it. | The two drifts across the strip go. In their place: the gouge and four spilled pallets at y 430-470 (cutting the lane in two), the groomer's windrow along the west edge (1.2 m), the hangar's bladders in their pit. | L3 plane, L2 hangar, L1 tower; N4, N8. | 40 x 500 m strip |
| 13 | **Radar Knoll**, kept | Solid rock and height for the radar. | As built, plus the two rock shoulders (K3) and the generator hut. | L3; X4; the radar; N2. | r 56-78 m |
| 14 | **Met Garden**, kept | Weather instruments upwind of the station's own heat and smoke. The mast is also the radio mast. | As built, plus the mast's platform (N5), the instrument fence, a gas-cylinder cage by the balloon shed. | L1; the siren; the way to X1. | 36 x 28 m |
| 15 | **Strain Camp** (new) | The glaciologists' field camp at the crevasse field's edge, measuring how fast the ice stretches. Out at a distance because that is where the cracks are. | Two skid huts, three tents, a flagged cache, a hot-water drill on a sledge, a rope rack. | L1-L2 survival caches; the door to the crevasse field; a rest stop for S1 and S4. | 30 x 30 m |
| 16 | **Crevasse field, ice caves, the Sea Cave, the Brine Hall**, kept | Natural, and marked: a black-flag line runs round the field. | As designed in MAP.md. | As MAP.md. | as MAP.md |

### 6.1 The two lifts (DIRECTION_LOG 70: "big ass lifts")

Both run **only on FULL station power**, so they join the map's power tug of war: throwing the breaker wakes the
turrets, opens X4, lights the lamps and starts the lifts. With the power off they stand still, and players take the
Cut, the Gully or the slump's steps.

| | **The Pier Lift** (freight) | **The Slump Hoist** (man-lift) |
|---|---|---|
| Story | Built when the loads outgrew the Cut. A counterweighted platform lift on the cliff face, big enough for a snowcat and its sledge. The winch house's log board shows the last lift: a mast section, still on the platform. | The daily way down for the sounding hut's crew and for whoever lowered the Retro Yard's small waste. A builder's mast-climber, cheap and bolted on. |
| Where | A bay cut into the rim at x 346-360, y 592-600, 36 m north of the Stilts and 20 m east of Z3's mast. The Rim Road has a 14 m spur to it. Its foot is on the sea ice, joined to the pier by a 75 m ice road. | On the cliff at (680, 600), at the East Slump's east edge and the Retro Yard's north gate. X6's ledge is 20 m further east under its overhang and is **not** reached by the hoist. |
| Size | Platform 14 x 8 m (a 7 m snowcat and a 6 m sledge), a 1.1 m rail on its long sides, a gate at each end. Headframe: two braced legs 18 m apart, a cross-beam with four sheaves at z 22 (10 m over the rim). Two counterweight stacks, 2 x 1 x 4 m, in guides on the cliff face either side. Winch house 8 x 7 m on the rim. | Cage 2.4 x 2.0 m, 2.3 m tall, mesh sides, a gate at the front: three frames, shoulder to shoulder. Mast: a 14 m lattice, 0.8 m square. Landing gantry 4 x 2 m. |
| Travel | 12 m (z 0 to z 12) at 1.0 m/s: 12 s. | 12 m at 1.5 m/s: 8 s. |
| Cycle | Open 18 s at each end: a **60 s cycle**. A horn and an amber beacon 3 s before it moves, heard 120 m away. | Open 7 s at each end: a **30 s cycle**. A bell. |
| Power | FULL only. The cycle is counted from the moment the power reaches FULL. When the power goes off it finishes the leg it is on, then stays. The raid starts with the power off and the platform **at the bottom**, loaded. | The same. It starts **at the top**. |
| When it is away | The bay in the rim is an open 12 m pit behind shut gates (1.1 m, as the drill's shaft gate: open only while the platform is there). A fall is the cliff's fall. | The landing's gate is shut. |
| Routes | Pier to the Stilts in about 110 m and one ride, against 250 m by the Cut. It lands a whole squad on the rim **inside** the Shore Gate, behind the winch house, 36 m from the Stilts' north modules. The Cut stays the quiet way: no horn, no power needed. | S3's way up without the slump's climb; the quick way from the Retro Yard and the Cargo Lines down to the sounding route and toward X6's climb. |
| Sightlines | The headframe is a new landmark for the whole west sea ice. A rider is in the open for 12 s, on a platform the ship's bridge (N3) sees all the way up; the sledge and its mast section are the only cover on it. From the top, the rim's lip and the winch house hide the platform from the shelf. The monkey board (N1) sees the headframe and the apron, not the platform. | A rider is seen from the east sea ice and from nowhere on the shelf. The cage's mesh stops nothing. |
| Counter | Cut the power at the breaker (240 m away) and it stops at its next stop. Hold the rim: the gate at the top opens toward the apron. Or wait below: the horn says when. | The same; and the slump beside it is the way round. |

**How to build them.** Both are scripted movers, like HOLLOW SUN's Cliff Lift (`hollow_sun/sim/src/movers.rs`:
`Mover { name, parts, offset: fn(t) }`, `cage_at(t)` built from a list of legs, `brushes_at(tick, hz)`) and LANTERN
REEF's Glass Lift (`lantern_reef/sim/src/movers.rs`: `lift_at(t) -> (height, gate_open)`, its gate a piece that is
solid only while the car is away, `pieces_at(t, schedule)`).

- A new `rimewell/sim/src/movers.rs`: `lift_at(lift, tick, hz, &PowerLog) -> (z, gate_open)`. It is a pure function
  of the tick and the power log (`power.rs` `PowerLog`, which already records each throw of the breaker), as LANTERN
  REEF's movers take a schedule: the cycle's clock is the time since the power last reached FULL; after a throw to
  OFF the leg in progress is finished and the height held. Nothing new is sent: the breaker's throws already are.
- Parts as pieces at a rest pose plus one offset: the platform's deck, its two rails and its load; the cage's floor,
  sides and roof; the two counterweights with the opposite offset (art only). The gates are brushes present while
  `gate_open` is false.
- Players and the sledge on the platform are carried (`CollisionWorld::carry`, as the yard crane and the drill's
  man-rider lift M2).
- Every number in `rimewell.ron`, a new `lifts` list: `(id, at, size_m, bottom_z, top_z, speed_mps, open_s,
  horn_lead_s, horn_radius_m, starts: Bottom | Top)`.
- Terrain: a 14 x 8 m notch in the rim for the bay, flat ice at its foot. The hoist needs no terrain change.
- Tests: the cycle closes; the platform is flush with the rim at the top and with the ice at the bottom; the gates
  are shut whenever it is away; with the power off from the start it never moves; a throw to OFF mid-leg ends at a
  stop, never between; nothing a rider can stand on overlaps the cliff.
- This is the map's fifth and sixth mover (M5, M6), after MAP.md's train, man-rider lift, serac and dish.

### 6.2 The Cat Barn: why it is that tall, and its second floor (DIRECTION_LOG 70)

A correction first: question 10 called the barn "22 m tall". Its roof is at **z 22** on a shelf at z 12, so it
is **10 m to the eaves**, which is what a heavy vehicle workshop needs. The user's point stands either way: it
should show why.

- **The reason: the gantry hall.** A 20-tonne overhead crane runs the barn's 70 m length on rails along both long
  walls. It lifts a snowcat clear of its tracks for a track change and turns the derrick's 12 m mast sections, which
  were built up and serviced here before going out to the drill. The catwalks at z 18 that are already built become
  what they would be: the crane rails' service walks. The crane stands mid-hall with a snowcat hanging a metre over
  the service pit, one track off and laid out on the floor: the spare the stranded snowcat on the Knoll Road was
  waiting for.
- **The second floor: the Loft.** The existing south-west parts loft (12 x 9 m at z 18) grows to 20 x 12 m (x
  578-598, y 300-312) and gets two rooms: the **dispatcher's office** (a desk, the train's run board, a glazed
  window over the bays) and the **crew room** (the mechanics' table, stove and lockers). Parts racks stand under it.
  Modest on purpose: 240 m², two rooms, no third level.
- **Ways up:** the loft's stair and the west catwalk (both built), and one new one: an outside steel stair on the
  west wall to a loft door, the crew's own way in from the Knoll Road side.
- **Routes:** the Loft is a second-floor way through the barn (outside stair, crew room, office, catwalk, the roof
  hatch) that never touches the floor the train crosses.
- **Sightlines:** the office window looks along the bays (60 m) and through the north door to the spine's first 40
  m. It is a room with a view, not a nest: glass (one hit shatters it, DIRECTION_LOG 65) and three doors.
- **Loot:** L2 as before. The Loft takes a locker bank, a duffel and the dispatcher's desk from the barn's own
  count; nothing is added.
- **Build:** `gantry_crane` (in the kit, `span_m`, `cab_side`), `truss_row`, `chain_hoist`, `snowcat` with
  `track_thrown`, `pipes` for the mast sections; the Loft as a `gallery` with two `building_shell` rooms and a
  `stair`. The collision change is the larger deck, the two rooms and the outside stair.

---

## 7. The 21 small points of interest

Numbers match the plan. Each: its one-line story, what is there, the loot, the size.

| # | Place (x, y) | Story at a glance | What is there | Loot | Size |
|---|---|---|---|---|---|
| 1 | **Stranded snowcat** (582, 240), Knoll Road | It threw a track hauling fuel to the radar's generator; someone has since taken half its load. | A snowcat slewed across the track, the thrown track laid out behind it, a jack and a tool roll, a sledge with its tarp cut and drums missing. | cargo sledge | 12 x 8 m |
| 2 | **Fuel cache F-3** (314, 150), Met track | The flag line's refuelling stop on the way to the saddle beacon. | Six drums on a pallet, a hand pump, a tall flag, a number board. | survival cache | 5 x 4 m |
| 3 | **Crashed survey drone** (470, 190), the Fetch | A LOOKOUT came down in a storm; the recovery sledge was sent and never got further. | A drone's wreck at the end of a furrow, a sledge with a lifting frame 15 m short of it. | parts, ground | 18 x 6 m |
| 4 | **Snow pit 7** (690, 200), east Fetch | A sample pit the glaciologists dug and never filled in. | A pit 2 x 3 m, 1.5 m deep, a tarp windbreak on poles, a ladder, sample boxes. | survival cache | 6 x 5 m |
| 5 | **Threshold hut** (750, 128), the skiway's south end | The marker crew's hut. | A skid hut, flag bundles, a small generator, a spare light bar. | medical box | 8 x 6 m |
| 6 | **Skiway fuel pit** (814, 362) | Where planes were refuelled, across the strip from the gate. | One bladder in a shallow pit, a pump sledge, hoses, a fire point. | ammo box | 14 x 10 m |
| 7 | **Recovery tug** (895, 420), east plain | After the plane slewed, the hangar's tug set out with jacks and airbags to right it, and bogged halfway. | An aircraft tug sunk to its axles, a sledge of jacks and lifting bags, a tow bar pointing at the wreck. | crate | 10 x 5 m |
| 8 | **Refuge hut** (905, 165) | The emergency shelter at the far end of the skiway's marker line, for anyone caught out. | A red fibreglass hut, a bunk, a stove, a radio, a flag. | medical box, ground | 6 x 4 m |
| 9 | **Seismic hut** (75, 235), west flat | The recording hut at the end of a geophone line that listened to the ice. | A small hut, a cable drum on a sledge, a line of stakes running off to the ridge. | crate | 8 x 5 m |
| 10 | **Rescue cache** (244, 402) | Where the black-flag line meets the path from the Power Plant: the gear to get someone out of a crevasse. | A rescue sledge, a rope and ladder rack, a tripod, a warning board. | survival cache | 8 x 6 m |
| 11 | **The scout team** (150, 470), crevasse field | Three frames that dropped before you and did not read the flags (the campaign's COLD START). | One frame on the lip by a snow bridge, a rope going down, two more on a ledge below. | ground, link logs in the campaign | 10 x 10 m |
| 12 | **Valve hut** (280, 506), Ship Road | Where the fuel line has its isolating valve, halfway up from the ship. | A hut the size of a cupboard, the line on trestles through it, a spill tray, a drum. | ground | 5 x 4 m |
| 13 | **Winch head** (566, 588), Rim Road | The tripod and winch that lowered samples and people to the sea cave. | A steel tripod over the rim, a winch on a skid, a basket, a rope locker. | survival cache; the relay fuse's hint | 7 x 6 m |
| 14 | **Sounding hut** (700, 722), sea ice | A hut over a hole in the ice, sounding the ocean beside the lead. A flag route leads to it from the East Slump. | A skid hut with a hatch in its floor, a winch, a sledge, an ice auger. | crate | 8 x 6 m |
| 15 | **Lifeboat camp** (300, 744), sea ice | Someone lowered a lifeboat onto the ice on the ship's blind side and waited. | A lifeboat under a tarp, a drum stove gone cold, spent flare tubes, a bedroll. | duffel | 9 x 6 m |
| 16 | **Sledges at Lead B** (152, 654) | The ship's crew were sledging the western ice anchor's gear back when the lead opened under the front sledge; it refroze where it stopped. | Two sledges, the front one tilted nose-down in refrozen ice, a tow bar, a marker flag. | cargo sledge | 12 x 5 m |
| 17 | **Relay buoy** (862, 705), sea ice | A beam-relay buoy for the ship's approach, frozen in where it floated. | A tripod buoy with a lamp and a small array, its battery sledge. | survival cache (the relay fuse's small chance) | 5 x 5 m |
| 18 | **The Old Hatch** (505, 314) | The first hut of year 95, buried by the drift that the snow fences were then built to stop. Only its hatch and vent stand out of the bank. | A hatch tower and a vent pipe in the Drift Line's bank, a dug trench to its door, one buried room. | secure box (question 8) | 8 x 6 m above ground |
| 19 | **Skiway groomer** (782, 630) | Parked at the strip's north end when the season stopped. | A groomer drag and its tractor, flag bundles, a fuel drum. | ground | 10 x 5 m |
| 20 | **The stray drop** (545, 768), sea ice | A winter air drop that missed the skiway by 400 m and was never fetched. | Three pallets on crushed honeycomb pads, their parachutes frozen stiff across the ice, one pallet burst open. | ammo box, ground | 16 x 10 m |
| 21 | **Squatters' lee camp** (852, 322) | Unlinked frames dug into the hangar's lee drift, out of the wind and out of the turret's arc. | A tarp over a dug-out, a dead stove made from a drum, scavenged panels as a windbreak, a stash under the tarp. | duffel, ground | 8 x 6 m |

---

## 8. The connections

### 8.1 Roads

**In use** (the train still ploughs them; packed, flagged, a 0.8 m windrow on the lee side only):

| Road | From, to | Why it exists | On it |
|---|---|---|---|
| **The spine** | Air Gate, Cat Barn, Assay Gate, along the yard's south fence | People and cargo from the skiway to the drill. | the Cat Barn's fuel point, the gate, the pole line |
| **Power Road** | the spine's west end to the Power Plant | Fuel and crews to the generators. | the substation at the yard's corner |
| **Ship Road** | Power Plant north past the Stilts to the Shore Gate, down the Cut to the pier | Fuel and cargo from the ship. The fuel line runs beside it. | the Stilts' stairs, the valve hut, the Shore Gate |
| **Rim Road** | Shore Gate east along the cliff top to the skiway's north end | The short way from the ship to the skiway and the waste yard. It crosses the blowout fan, glazed and rough. | Z3's mast, the fan, the winch head, the Retro Yard |
| **Apron Road** | the skiway's north end south to the Air Gate | Along the strip, behind its windrow. | the tower |

Together they are the **haul loop** (1,355 m; 5.2 minutes for the train at 5 m/s with its two stops): the same job as
today's traverse road, but each leg now goes somewhere. The loop's old south half (round the knoll and the Met
Garden) goes.

**Drifted over** (nobody has driven them since the season; soft snow, flags and the odd marker, no windrow):

| Track | From, to | State |
|---|---|---|
| **Knoll Road** | Cat Barn south to the knoll's switchback | Blocked by the stranded snowcat (small place 1). The pole line follows it. |
| **Met track** | Power Plant, Met Garden, the saddle beacon (X1) | Flags and a hand line as far as the Met Garden, flags and fuel cache F-3 beyond. |
| **Camp track** | Power Plant round the bund to Strain Camp | Flags. |
| **Hangar track, plane track** | Air Gate across the strip to the hangar; the strip to the wreck | Flags; the plane's is its own gouge. |
| **Sounding route** | the East Slump's foot to the sounding hut | Flags on the sea ice. |

**Worn footpaths** (packed by boots, with hand lines): Stilts to the Crew Gate; Stilts to the Ship Road; Stilts to
Z3's mast; Assay Gate to the Cat Barn; Cat Barn to the Air Gate and the tower; Met Garden to the Power Plant. The six
hand lines stay six, moved onto these paths.

### 8.2 The perimeter

A polar station is not fenced all round, so RIMEWELL's perimeter is two things.

**The Glass Line** (inner, built for security): the yard's fence, 3 m high.

- Boarded on the south and west: drift boards on the windward sides, with snow banked against them. They block views.
- Mesh on the north and east: you see and shoot through it.
- Two gates (Assay, Crew) and the flattened north run (90 m, iced over, with fallen posts and a toppled light mast).
- Two towers at the north-east and south-west corners.
- A jetpack clears the fence. It is not a wall: it costs fuel, it shows you above the boards, and on FULL power the
  towers' turrets cover it. The gates are the quiet way in.

**The station limit** (outer, made by the land and the weather):

| Side | What closes it | Ways through |
|---|---|---|
| South (windward) | **The Drift Line**: three runs of snow fence 80 m upwind of the station, each with a 2.5 m drift bank on its lee side. It is there to keep the drift off the roads. | the Met track's gap, the Knoll Road's gap, the gap by the Cat Barn |
| North | the ice cliff, 12 m, with its snow lip | the Gully, the Cut (Shore Gate), Z3, the Pier Lift (FULL power), the sea cave, the serac ramp (later), the East Slump's steps, the Slump Hoist (FULL power), the Berg Steps |
| West | the crevasse field behind its black-flag line | snow bridges, ladders, the rescue cache's path |
| East | the skiway and its windrow | the Air Gate, anywhere across the strip in the open |

**Checkpoints:** the Assay Gate (cores out), the Shore Gate (cargo in from the ship), the Air Gate (people in from
the strip). **Towers:** the two yard towers, the skiway tower, and the taller things that already do the job: the
derrick, the dome, the bridge, the met mast.

### 8.3 Utilities

| Utility | Runs | You can follow it |
|---|---|---|
| **Power** | Generator hall, along Power Road on poles to the substation at the yard's south-west corner; branches to the Stilts, along the spine to the Cat Barn, the Air Gate and the tower, across the strip to the hangar, and south beside the Knoll Road to the radar. | Poles every 35 m with a lamp at each road stop. On FULL power the lamps show the station's shape at night and in a storm. The radar's line crossing the Fetch is the open ground's one landmark line. |
| **Fuel** | The ship's hose at the pier, up the cliff on a trestle beside the Cut, along Ship Road's west verge through the valve hut, to the manifold at the tank bund. | A black pipe on sleepers, 0.4 m: ankle high, never cover. The Cat Barn's point and the skiway's pit were filled by the train's fuel sledge. |
| **Heat, water, brine** | The utilidor from the Power Plant to the drill (MAP.md), underground. | Its two hatches. |
| **Comms** | Comms in the Stilts, the met and radio mast, the radar, the beam receivers. | Aerials and dishes; the mast. |

### 8.4 What lies between the places, and why

| Between | What | Why |
|---|---|---|
| the Drift Line and the ridge | **The Fetch**: wind-scoured snow, two swales, the radar's pole line, three small places | It is the station's windward approach: nobody stored anything upwind. |
| the yard and the cliff | the blowout fan | The brine went downwind. |
| the yard, the Cat Barn and the skiway | the Cargo Lines | Cargo is kept where it is used. |
| the Power Plant and the crevasses | the west flat, the black flags, Strain Camp | Kept clear as the fuel farm's safety distance, then the hazard line. |
| the skiway and the east edge | the east plain: the hangar, the plane, the refuge | Aircraft need clear ground. |
| the cliff and the leads | the sea ice: pressure ridges, the ship, three small places | Nobody builds on sea ice; they visit it. |

---

## 9. Cover and open ground

**Open on purpose** (hatched blue on the plan): the Fetch and the east Fetch, the skiway, the sea ice east of the
ship, the west flat, the east plain. Crossing one is a decision. What a player has there:

| Help | Where | Numbers |
|---|---|---|
| **Swales** (folds to walk in) | two across the Fetch, one across the east Fetch, one on the east plain, one on the west flat, each running roughly along the wind toward the station | 1.5 m deep, 12-16 m wide: a crouched frame is hidden from the side, never from a nest looking along it |
| **Drift banks** | behind the Drift Line's three runs | 2.5 m high, 12-16 m deep, 90-145 m long, with three gaps |
| **Lee drift tails** | one behind each big building, on its north-west side | length about four to five times the building's height (research, 1.1), so 46 m for the Cat Barn, the longest; 1-2 m high, tapering |
| **Windrows** | the lee side of roads in use; the skiway's west edge | 0.8 m (crouch); 1.2 m on the skiway |
| **Landmark objects** | the small places | one or two hard pieces each, 100-140 m apart |
| **Pressure ridges, crevasse lips, the rim's lip** | the sea ice, the west, the cliff | natural, as built |
| **The train** | the haul loop | moving cover, as designed |
| **The weather** | everywhere | SNOWFALL and the whiteout |

**The drift rule** (one wind, from the south-south-east): snow piles up **only** in the lee of something and behind
snow fences; the windward side of every building has a scoop down to hard snow or blue ice. No free-standing drift
exists anywhere on the shelf. This one rule replaces the twelve shelf drifts and about 300 fill drifts.

**Where cover is dense, and why:** the yard (pipe, tanks, plant), the Cargo Lines, the Retro Yard, the pier, the
gates, the Stilts' undercroft. All are places where the station kept or handled things.

---

## 10. The big shapes

| Shape today | What it is now | Why this size |
|---|---|---|
| **West Drift ramp** (54 x 40 m) | Gone. Replaced by **the Pier Lift** (a 14 x 8 m platform), **the Cut** (9 x 65 m, at x 284) and **the Gully** (9 m wide, at x 130). | The lift's platform is a snowcat and a sledge long. The Cut is as wide as a snowcat plus a walking lane, and as long as a 10.5 degree grade over 12 m needs. The Gully is where the widest crevasse breaks through the cliff face; its floor runs out onto the sea ice. |
| **East Drift ramp** (58 x 40 m) | **The Slump Hoist** (a 2.4 m cage) and **the East Slump**, 22 m wide at x 650-672: down at a run, up by three jet steps of 3-4 m. | A cornice that broke off and took the Retro Yard's edge with it: a cone of blocks and debris as wide as the piece that fell. |
| **The drill pad** (165 x 104 m) | Kept, now inside the fence. | A rig's yard: pipe laydown, mud tanks, truck turning. |
| **Four blue-ice ponds** | One natural patch stays (the west flat, where the ice stretches toward the crevasses). The other three go. **The blowout fan** is new: a brine-glazed fan from the derrick to the rim, 120 m long, 30 m wide at the well and 70 m at the rim, with hummocks of frozen brine 1-2 m high. | The fan is as long as the spray carried downwind. Blue ice elsewhere only where wind or stretching exposes it. |
| **The fuel farm's bund, the brine pits' berms** | Kept. | Fuel tanks and pits have them. |
| **Twelve shelf drifts, two skiway drifts** | Gone (the drift rule). | |
| **The Drift Line's banks** (new) | Three banks, 2.5 m high. | A snow fence piles a drift about as high as itself over ten or so fence heights downwind. |
| **The Cut's spoil berms** (new) | Two, 3 m high, 22 m long, at the Shore Gate. | The snow dug out of the Cut. |
| **The Cargo Lines' berms** (new) | Four, 78 x 6 m, 1 m high. | Raised so cargo stays above the season's drift. |
| **The knoll, the ridge, the crevasses, the cliff, the serac, the pressure ridges** | Kept, plus the knoll's shoulders (K3), the rim's lip and five swales. | Natural. |
| **The Cat Barn** (70 x 50 m, 10 m tall: roof at z 22) | Kept. | It houses the train (36 m long) and the gantry crane that lifts snowcats and mast sections (section 6.2). |

---

## 11. Gameplay

### 11.1 What stays

The six drop zones (S1-S3 Sea, S4-S6 Land), the extracts X1-X5 where they are, the whiteout, the core pull, the
breaker and X4, the radar, thin ice, the serac, the caves and the Brine Hall, KELVIN, the machines, the loot boxes
and their tiers, the three ziplines, the six hand lines (re-routed onto footpaths), 25 minutes, 10-12 players.

### 11.2 What changes

| Change | From | To | Effect |
|---|---|---|---|
| The cliff's descents | West Drift, East Drift, two ice steps | On FULL power: the Pier Lift and the Slump Hoist. Always: the Gully, the Cut, the East Slump's jet steps, the Berg Steps (the east ice steps, kept). The west ice steps go (they stood 50 m from the Cut). | Power decides how easy the cliff is. Each way has a character: a loud open platform, a hidden crack, a gated road, a debris climb. S1 to the Gully 131 m, to the Cut's foot 276 m; S3 to the slump 287 m. |
| Stilts to the ship | by the West Drift | by the Cut: 250 m, about 36 s plus the gangway; by the Pier Lift on FULL power: about 110 m and a 12 s ride, plus the wait | About the same time by the Cut, now through a chokepoint with ways round (the Gully, Z3, the lift). |
| The train's loop | 1,406 m round the station, through the south | 1,355 m: spine, Power Road, Ship Road, Rim Road, Apron Road. Stops unchanged (Cat Barn 25 s, Power Plant 15 s). | Every leg passes places. The south has no train: the Fetch is crossed on foot. |
| The drill's approach | an open pad, four doors | a fenced yard: two gates, the flattened north run, the utilidor, the lift, Z2; the fence can be jetted | The hot zone has a threshold. Defenders watch three openings, attackers have six ways in. |
| Turrets | two at the drill house's doors, one at the Cat Barn | the two yard towers and the Assay Gate's booth (the Stilts' and the hangar's stay) | Same count (5). FULL power now locks the yard's gates and corners, not its doors. |
| Nests | the monkey board (all round), the knoll (the south half of the station), the bridge, the tower | nine nests, each with a cone (section 4) | No nest sees more than two places. |
| Views | 650 m clear; the knoll to the drill pad 260 m; the skiway 480 m | 420 m clear; the knoll sees the yard's fence, not its floor; the skiway 286 m and 154 m | Long-range fights still exist, on four named lanes. |
| Route cover | a piece every 17 m along the road and hand lines (test `the_main_routes_have_cover`: 25 m) | a place every 100-140 m, windrows, swales, banks | Roads are fast and exposed, as a road is. The test changes (section 14). |
| Open-ground fill | about 1,330 pieces | 0; about 300 placed story pieces instead | |
| X6 | proposed in FRAME_UPGRADES 7.4 | placed: the Cliff Relay at (700, 600), z 6, 43 m east of the slump | Its story: the sounding route's old relay. |
| Loot | as MAP.md 11 | the same boxes, some moved (below) | |

### 11.3 Spawns and their first minute

| Spawn | First cover | First place | Main route in |
|---|---|---|---|
| S1 Sea Ice West | Lead B's ridge, the sledges (16) | the Gully and Strain Camp, or the pier | the pier, the Cut, the Stilts |
| S2 Sea Ice North | the stray drop (20) | the sea cave, the lifeboat camp | the sea cave or the fan, then the flattened fence |
| S3 Sea Ice East | the relay buoy (17), the sounding hut (14) | the East Slump, the Retro Yard | the slump, the Cargo Lines, the Assay Gate |
| S4 Ridge West | the ridge's foot, the seismic hut (9) | Met Garden | a swale to the Met track, the Power Plant |
| S5 Ridge East | the ridge, the threshold hut (5) | the knoll, snow pit 7 | the east Fetch's swale to the Cat Barn |
| S6 East Plain | the recovery tug (7), the swale | the hangar, the squatters' camp | across the strip to the Air Gate |

### 11.4 Extracts in the story

| Extract | Where it sits in the story | Contested by |
|---|---|---|
| X1 Saddle Beacon (always, Sea side) | The ridge receiver, at the end of the Met track's flag line past fuel cache F-3. | The 200 m slope. N5 and N9 are both built not to see it. |
| X2 Ship's Mast (always, Land side) | The ship's own array. Reached down Ship Road and the Cut, or by the Pier Lift on FULL power. | The Shore Gate, the Cut, the lift's open platform, N3. |
| X3 Drill Floor (after a core pull) | The crown's uplink, inside the Glass Line. | The whole map hears it. |
| X4 Radar Dome (station power) | The dome's receiver. | The breaker, 412 m away. |
| X5 Sea Cave Relay (a relay fuse) | The sample route's relay. The winch head above it hints at it. | A dead end with two ways in. |
| **X6 Cliff Relay (ICE SPIKES, Land side)** | The sounding route's relay on a ledge under the rim, by the slump. | Open sea ice below; a climber cannot shoot. Every player keeps an ordinary way out (DIRECTION_LOG 61). |

### 11.5 Loot tiers

Unchanged in total. Moves: the Cat Barn's two parked cargo sledges to the Cargo Lines (the Cat Barn keeps its crates
and gains the fuel point); the eight loose "route" points to the small places; the four road-flag survival caches to
fuel cache F-3, the rescue cache, snow pit 7 and the winch head. New low-tier spots: the Air Gate's duffels (L2), the
Retro Yard (L1), Strain Camp (L1-L2), the pier (L2). The ladder reads: edges and small places L1, the roads' stops
L2, the Stilts, ship, plane and knoll L3, inside the Glass Line L4.

### 11.6 Main routes and rotations

1. **The haul loop** by road: fast, flagged, seen. The train runs it.
2. **The spine**: the east-west street. The 140 m lane from the Air Gate to the Assay Gate is the station's main
   street fight.
3. **Through the cargo:** East Slump, Retro Yard, Cargo Lines, Assay Gate: covered all the way, slow, close.
4. **The windward approach:** from the ridge by a swale to a gap in the Drift Line. Hidden from the ground, open to
   N2 or N9 for part of it.
5. **The rim:** Shore Gate to the Retro Yard along the cliff top, behind the lip, across the fan (blue ice: long
   slides).
6. **Under:** the caves and the utilidor, as MAP.md.
7. **The storm's roads:** the hand lines on the footpaths, as MAP.md.

---

## 12. Gameplay checked inside the real place

Each row is a gameplay need, and the real thing that meets it. Nothing was added only for play.

| Need | Met by |
|---|---|
| The hot zone needs more than one way in | A fence has gates; the blowout flattened one side; a rig has a utilidor and an escape line. |
| A sprint across the station needs cover every so often | The cargo yard, the waste yard, the gates, the stops on the roads. |
| The windward approach must not be a shooting gallery | Stations build snow fences upwind; the land has swales. |
| The knoll must not own the map | Rock shoulders (K3), the Cat Barn's bulk, the boarded fence, 420 m. |
| The skiway's 480 m lane is too long | The wreck's own gouge and spilled cargo cross it. |
| Sea spawns need ways up the cliff | A cargo road had to exist, then a freight lift; a crevasse breaks through; a cornice fell beside the science crew's hoist. |
| Spawns need first cover | A stray air drop, a bogged tug, a hut, a ridge. |
| The ship should not be a free extract | The road to it passes a gate and a cut. |

Where a later playtest shows a gap, the fix is on this list's terms: move a sledge, park a snowcat, extend a cargo
berm, add a small place under section 3's rule.

---

## 13. What to remove, what to keep

**Remove from today's map:**

- The open-ground fill: about 1,330 of `rimewell.ron` `fill`'s 1,770 pieces (the 332 clusters and the second pass's
  drifts, berms, wind fences, containers, huts and drum groups between the places) and the 92 route-cover pieces.
- The twelve `SHELF_DRIFTS` and the two drifts across the skiway (`layout.rs`).
- The West and East Drift ramps (`ground.rs` `DRIFTS`) and the west ice steps.
- The traverse road's south half and its flags; the art's road ribbon follows the new roads.
- Three blue-ice ponds (the middle, the east, the south).
- The dressing's 96 m grid of "work sites" (`dressing.rs`): the small places replace it.
- The Cat Barn's north turret and the drill house's two door turrets (moved, not lost).

**Keep:**

- Every building, the derrick, the Stilts, the plane, the ship, the knoll and the dome, the Met Garden: collision,
  art and interiors as built.
- The interiors' fill (about 440 pieces: the halls, the Stilts, the hold).
- The crevasses, the leads, the pressure ridges, the ridge, the cliff line, the east ice steps (the Berg Steps).
- The tank bund, the brine pits' berms, the pipe rack.
- The ground art: sastrugi (re-aimed to the wind from the SSE), wind crust bands, flags, tracks. These are natural
  detail and stay scatter.
- All the sim: weather, power, ice, the raid plan, loot.
- All of MAP.md's systems.

---

## 14. How to build it with MAP_KIT

RIMEWELL is MAP_KIT's phase 3 pilot already, so this is built as data once the kit core lands.

**Terrain (numbers in the map's data, `ground.rs` reads them):** remove the two drift ramps; add the Pier Lift's
bay (a 14 x 8 m notch in the rim), the Cut (a 9 m trench from the rim to the sea ice), the Gully (the 9 m crevasse's floor run out through the cliff), the East Slump
(a 22 m cone), the rim's 1.5 m lip, five swales, the knoll's two shoulders, the Drift Line's three banks, the Cargo
Lines' four berms, the Cut's two spoil berms. Terrain tools are phase 7, so these are edits to the height field's
data by the map's agent.

**Explicit placed pieces (`placements.ron`, one file per zone):** every story object. About 300 pieces:

| Zone file | Pieces (kit ids) |
|---|---|
| `yard.ron` | `fence_chain_link` (Path, with gate gaps), `fence_drift_board`*, `watchtower`* x2, `gate_booth`, `boom_barrier`, `jersey_barrier`, `floodlight`, `pipes`, `tank`, `site_cabin` (assay office), `cargo_sledge` (tipped), `fence_fallen`* |
| `roads.ron` | `road_ribbon` (Paths: in use and drifted, by `windrow` and `ruts`), `flag_line`, `pole_line` + `power_line`, `pipe_run` (the fuel line), `transformer` (substation), `hut_skid` (valve hut), `lamp_post` |
| `shore.ron` | `headframe`*, `lift_platform`* (the mover's parts), `site_cabin` (winch house), `call_post`*, `gate_booth`, `boom_barrier`, `light_tower`, `snowcat`, `cargo_sledge`, `crate_stack`, `drum_group`, `cable_reel` (hose reel), `pallets` |
| `cargo.ron` | `grid` rules along each berm with `missing`: `container` (snow), `crate_stack` (tarp), `drum_group`, `pipes`, `cargo_sledge` |
| `retro.ron` | `hoist_mast`*, `lift_platform`* (`kind: cage`), `call_post`*, `fence_chain_link`, `skip`, `scrap_heap`, `drum_group` (fallen), `flatrack`, `shed` |
| `air.ron` | `hut_skid`, `boom_barrier`, `cargo_sledge` (luggage), `flag_line`, `windsock`*, `fuel_bladder`* |
| `camp.ron`, `small.ron` | `cluster` rules, one per small place: `hut_skid`, `tent`, `snowcat` (`track_thrown`*), `air_drop_pallet`*, `frame_wreck`*, `drone_wreck`*, `lifeboat`, `drum_group`, `survey_tripod`*, `snow_pit`* |
| `fences.ron` | `snow_fence` (Path, `drift`) for the Drift Line; `flag_line` (black) for the crevasse line |

A `cluster` rule suits a small place (a centre and a ring), then PIN each piece: a small place is authored, not
rolled. A `grid` rule with `missing` suits the Cargo Lines.

**Scatter rules, for natural ground detail only** (none of it collides, none is cover): sastrugi fields on the
windward ground (`yaw: Wind`), wind-crust `ground_patch`es, `stones` on the knoll and the ridge's foot, `ice_block`
rubble at the cliff's foot and along the pressure ridges (these collide, and follow the ridge paths with
`falloff: Path`), hummocks on the blowout fan (collide; `mask` so they clump). `cover_within_m` is **not** used: the
rule that tops up cover in open spots is the scatter this document removes.

**Drift tails:** one `snow_drift` per building, placed by hand on its lee side. A setting on `snow_drift` to make a
tail from a building's box and the wind would save work (request below).

**Tests to change** (in the build, not here): `the_main_routes_have_cover` (25 m) becomes "no route leg is more than
150 m from a place, outside the declared lanes"; add "no nest's cone holds more than two big places", "no nest sees
X1 or X2", "no free-standing drift" (every `snow_drift` touches a building, a fence or a berm), "every small place
keeps the spacing table", and the lifts' tests (section 6.1).

### Kit pieces the kit does not plan yet (for `design/maps/KIT_REQUESTS.md`; the user approves each)

Not added to KIT_REQUESTS.md by this design task; listed for the build agent to file.

| # | Proposed id | Kind | What | Fallback meanwhile |
|---|---|---|---|---|
| 1 | `watchtower` | piece | A braced steel tower with a small cab, a ladder inside the legs, a storm wall on one side (`h`, `wall_side`, `lamp`). | `gallery` + `site_cabin` |
| 2 | `fence_drift_board` | piece (Path) or a `boards` setting on `fence_chain_link` | A fence with solid drift boards and a snow bank on one side. Blocks views and bullets as thin wood. | `snow_fence` |
| 3 | `fence_fallen` | setting on `fence_chain_link` (`fallen`, as `pylon_lattice` has) | A run of fence laid flat, posts bent, iced. | none (low, no collision) |
| 4 | `fuel_bladder` | piece | A black pillow tank in a shallow pit with a pump and hoses. | `tank` (lying) |
| 5 | `air_drop_pallet` | piece | A pallet on a crushed pad with a frozen parachute (`burst`, `chute`). | `crate_stack` (tarp) |
| 6 | `frame_wreck` | piece | A dead robot frame, sitting or lying, with a pack. No collision. | none |
| 7 | `drone_wreck` | piece | A crashed LOOKOUT with a furrow. | `scrap_heap` |
| 8 | `snow_pit` | piece | A dug pit with a tarp windbreak and a ladder (it needs a small terrain cut or a sunken box). | `tent` |
| 9 | `survey_tripod` | piece | A steel tripod with a winch or an instrument (`kind`: winch, drill, level). | `mast_lattice` |
| 10 | `windsock` | piece | A pole and sock, turned to the map's wind. | `flag_line` |
| 11 | `track_thrown` | setting on `snowcat` | One track off and laid out behind. | plain `snowcat` |
| 12 | `lee_of` | setting on `snow_drift` | Shape a drift tail from a named piece's box and the map's wind. | hand-placed `snow_drift` |
| 13 | `turnstile_gate` | piece | A caged foot gate. | `door_set` in a fence gap |
| 14 | `brine_hummock` | piece or an `ice_block` setting (`stain`) | A rounded mound of rust-stained frozen brine. | `ice_block` |

| 15 | `headframe` | piece | Two braced legs, a cross-beam with sheaves, cables, counterweight guides down a face (`span_m`, `h`, `drop_m`, `counterweights`). | `gantry_crane` + `mast_lattice` |
| 16 | `lift_platform` | piece (a mover's part) | A lift's car: `kind` freight (open deck, side rails, end gates) or cage (mesh sides, roof), `size`. HOLLOW SUN's Cliff Lift and LANTERN REEF's Glass Lift could share it. | `gallery` |
| 17 | `hoist_mast` | piece | A lattice mast-climber mast with a rack, wall ties and a landing gantry (`h`, `landing_side`). | `mast_lattice` |
| 18 | `call_post` | piece | A post with a call box, a lamp (lit on power) and a horn or bell. | `lamp_post` |
| 19 | `aircraft_tug` | piece, or a `kind` on `terminal_tractor` | A low tow tractor with a tow bar (`bogged`). | `terminal_tractor` |

A map-wide **wind** value in the map's header (one direction that `yaw: Wind`, `lee_of`, `windsock`, the sastrugi and
the drift banks all read) is a small tool request on top.

---

## 15. The questions, answered (DIRECTION_LOG 70, 2026-12-09)

| # | Question | The user's answer | Where it is in this document |
|---|---|---|---|
| 1 | Approve the story layout? | **Yes, build it**, zone by zone on the kit, the Glass Yard and the roads first. | all |
| 2 | A security fence and two guard towers round the drill? | **Yes.** | 6, 8.2, K2 |
| 3 | Move the cliff's descents? | **Changed:** the ramps go, and the user wants "big ass lifts": a freight lift at the ice pier and a smaller man-lift by the slump, on station power. With the power off, the 9 m road cut or the gully. | 6.1, 10, 11.2 |
| 4 | The train's loop loses its south half? | **Yes.** | 8.1 |
| 5 | Clear weather 420 m, and a SNOWFALL phase? | **Yes:** 420 m now; SNOWFALL (160 m) when the weather hookup is built. | 4 |
| 6 | The wind from the south-south-east? | **Yes.** One wind sets the drifts, the smoke and the skiway. | 9 |
| 7 | Z1 as the radar's supply ropeway to a mast in the Cat Barn's yard? | **Yes.** K1 is solved. | 2, 6.2 |
| 8 | The Old Hatch with a buried room? | **Yes, built last.** Until then a hatch that does not open. | 7 (18) |
| 9 | Move the driller's cab's secure box to the assay office? | **No.** It stays in the cab; the office gets a weapon case. | 6 |
| 10 | The Cat Barn's height? | **Keep it, and give it a reason:** "maybe it has something on the second floor". The question's "22 m tall" was wrong: the roof is at z 22, so the barn is 10 m tall. The reason is the gantry hall; the second floor is the Loft. | 6.2 |
| 11 | Pod husks at spawns? | **No drop-pod husks.** The Three Sisters became the stray drop, Early Bird the recovery tug. | 7 (7, 20) |
| 12 | Sections 2-4 as the standard for the other maps? | **No: the rules are per map.** They are a reference; each map sets its own spacing and view distances. | the top, 2, 3, 4 |

**Still open, for the build agent to raise when it gets there** (none blocks the yard or the roads):

1. The lifts' numbers (60 s and 30 s cycles, 1.0 and 1.5 m/s) are first guesses for a playtest.
2. Whether a parked snowcat or sledge can be pushed onto the Pier Lift by players. *Recommended: no; only its own
   load rides.*
3. The 19 kit pieces in section 14 each need the user's approval through `KIT_REQUESTS.md`.

## 16. As built (2026-12-09)

The layout above is built in `game/crates/maps/rimewell/` and `game/assets/maps/rimewell/`. The dressing's zone files
(`dressing/*.ron`) are written by `game/assets/maps/rimewell/gen_dressing.py`: change the tables there and run it,
do not edit the zone files by hand. Tests hold the rules of sections 3, 4, 7 and 9 (`sim/src/story_tests.rs`).

**Where the build differs from the sections above, and why:**

| What | In the layout | As built | Why |
|---|---|---|---|
| The Pier Lift's bay (6.1) | x 346-360, y 592-600 | 8 m wide and 14 m long, north to south (x 349-357, y 586-600) | A snowcat drives straight through it from the apron to the ice road. The deck sits a deck's depth low so it is flush at both ends. |
| The Pier Lift's headframe | on the rim | 16 m over the shelf (28 m over the sea ice), straddling the bay | The user's pick from the kit sheet: a landmark across the map. |
| The Pier Lift's load (6.1) | a sledge rides it | an empty deck | A load that rides needs its own mover piece; a queue of sledges waits on the pier instead. |
| The Slump Hoist (6.1) | on the cliff at (680, 600) | the cage at (682.2, 601.2), a steel landing on its west side, the mast on the sea side | The shelf ends at y 598 there; the landing bridges the edge. |
| The Old Hatch (7, 18) | (505, 314) | x 500-510, y 280-286, inside the Drift Line's second bank under a mound of its own | The bank is where the drift is; at (505, 314) there is flat snow. The trench comes in from the lee (north) side. |
| The skiway groomer (7, 19) | (782, 630) | (806, 586) | (782, 630) is on the sea ice under the cliff. |
| The Retro Yard (6) | across the Rim Road | north of it (x 598-646, y 578-594) | A pen across a road in use would block the train. |
| The Cat Barn's lee drift (9) | a drift behind the barn | none | It would lie across the ploughed spine and against the yard's fence. |
| The power lines (8) | along the spine | a few metres south of it | Clear of the ploughed road and its windrows. |
| The train (8.1) | on the haul loop | as designed; its five kit pieces are placed at the first stop by the Cat Barn and posed round the loop by the movers | The kit check lets a piece a map moves stand on a route. |
| The train and players | moving cover | a player in its way is pushed aside, the train never waits; a player on a load rides | The engine's rule for every scripted mover. |
| The crevasse field's black flags (7, 8) | a kit flag line | drawn by the map's own art, along every crevasse | They follow each crevasse's lip, which the art knows and a straight kit line does not. |
| Sastrugi and wind streaks (9) | kit scatter | the map's own art | The kit has no sastrugi piece. Stones, ice rubble, brine hummocks and every lee drift are kit rules. |
| N2, N3, N8 (4) | eyes and reaches as listed | N2's eye at (583.5, 155.5, 33.6), N3's reach 200 m, N8's eye on the plane's tail at (846, 515.5, 18.6) | Moved onto what is built so each is a place to stand and holds at most two big places. |

**Built after the first pass, once their kit pieces were approved:** the Assay Gate's scanner arch (the foot lane
between the boom and the barrier at (590, 387.65); a test walks through it) and the Crew Gate's notice board (outside,
by the lamp) and boot-brush rack (inside, against the fence).

**Not built:** the Cat Barn's gantry crane with the hanging snowcat and the mast sections on trestles (the Loft, its
two rooms, its stairs and the west door are built).

**The open points of section 15:**

1. The lifts run as first guessed: the Pier Lift 12 m at 1.0 m/s, open 18 s at each end (a 60 s cycle); the Slump
   Hoist at 1.5 m/s, open 7 s (30 s). Both only on FULL power; a cut lets the leg finish. For the playtest.
2. Nothing can be pushed onto the Pier Lift.
3. Every kit piece the map uses is approved; `kit_check rimewell` is clean.

**To verify in a hosted match:** the lifts follow a mirror of the host's breaker log (`sim/src/movers.rs`). Whether a
joined client's mirror is filled when the breaker is thrown is not tested: the unit tests set the log directly.
