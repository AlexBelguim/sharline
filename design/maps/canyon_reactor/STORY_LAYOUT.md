# HOLLOW SUN: the story layout

**Status: a proposal for the user to approve.** Nothing here is built. It is HOLLOW SUN's story pass
(`design/maps/STORY_PASS_BRIEF.md`, DIRECTION_LOG 66-69): the site must read as a place people built for their own
reasons, views must be limited by the place itself, sniper nests are points of interest, and the space between the big
places is filled with small places that each tell a story.

It keeps the shape of the pilot, `design/maps/ice_station/STORY_LAYOUT.md`. The pilot's rule sets (the real place
test, the small-places rule, the sightline rules) are a reference, not a standard (DIRECTION_LOG 70): sections 2-4
set HOLLOW SUN's own checklist, spacing and view distances and say why they fit a canyon and two plateaus. Also from
DIRECTION_LOG 70: no old drop pods anywhere on the map, and real machinery over ramps where the ground changes
height (section 10).

![plan](story_plan.png)

![before and after](story_before_after.png)

| File | What it is |
|---|---|
| `STORY_LAYOUT.md` | This document. |
| `story_plan.svg`, `story_plan.png` | The top-down plan, to scale (2156 px wide, 1.35 px a metre): places, roads in use and abandoned, fences and gates, power and water, spawns, extracts, the cap-rock steps and washes, blocked views, the six long lanes, the six nests with their view cones, open zones, the 26 small places. |
| `story_before_after.png` | Today's top view (`art/mocks/maps/hollow_sun/capture/top.png`, cropped to the map's 1200 x 1000 m) beside the plan, at the same scale. |
| `src/make_story_plan.py` | The plan's data and drawing code. It reads the gorge and the built places from `layout.py`, prints the spacing checks quoted in section 3, and builds the before/after sheet. |
| `MAP.md`, `plan.png` | The first design. Its systems (the vent clock, the gantry, the trams, the Cliff Lift, BLACK START, KILN, the loot boxes) all stand. Where this document differs on layout, this document wins once approved. |

Regenerate: `cd design/maps/canyon_reactor/src && PYTHONIOENCODING=utf-8 python make_story_plan.py`

**In short.** The gorge, the dam, the halls, both ledges, the slots and every named place of MAP.md stay where they
are built. What changes is the 74 % of the map that is mesa top. Today it holds 3486 fill pieces: scrub, boulders,
dunes and sheds on a 24 m grid, big outcrops on an 80 m grid, and cover every 18 m along 30 routes. All of that goes.
In its place: two roads that come from somewhere (the badlands in the west, Redmesa in the east) and end at the
plant, with a gate each; a trunk power line, a spur to the Uplink, a drought pipeline and a town main that can each
be followed from source to consumer; a rim fence 8 m back from the lip, so the mesa does not look into the gorge;
three cap-rock steps and three ribs that cut the plateaus into rooms; and 26 small places, each a one-look story,
almost all on a road, a line or a bank. The substation moves to the rim above the Core Hall (where a switchyard
would be), the stalled convoy moves onto a road at a shut gate, and the plane gets an airstrip to have missed.

---

## 1. Research: what was studied, and what was taken

Principles only. No layout, building or prop here is taken from another game (CLAUDE.md). The pilot's research
(`ice_station/STORY_LAYOUT.md` 1) is reused; this pass added the sources below.

### 1.1 Sources

Game maps and level design:

- Embark on Arc Raiders' places: points of interest are kept and given more level design so each is "worthwhile" to
  play in; its dam map puts the plant in the middle as the high-risk core, with spawns round the edge (the second
  point is from player guides, not the studio). <https://arcraiders.com/news/risk-and-reward-blog>,
  <https://www.pcgamer.com/games/third-person-shooter/arc-raiders-dam-battlegrounds-key-locations>,
  <https://pcgamer.com/games/action/huh-arc-raiders-maps-are-heavily-based-on-real-world-locations-spaceport-is-tenerife>
- Arc Raiders' map conditions (night, electromagnetic storm, hurricane): a known map is changed by a timed condition
  that cuts sight or hearing; it does not replace the layout. <https://arcraiders.com/news/new-map-conditions>,
  <https://www.gamesradar.com/games/third-person-shooter/arc-raiders-electromagnetic-storms>
- Escape from Tarkov, player guides to Customs and Woods: extracts sit on the far side so every raid crosses the map;
  Woods' open lanes act as ambush corridors and its few sniper perches are known, named spots.
  <https://www.pcgamer.com/escape-from-tarkov-customs-map-exits>,
  <https://www.pcgamesn.com/escape-from-tarkov/customs-map-guide-extracts-stashes>
- Hunt: Showdown: maps start from rules (density of locations, entry points), play happens between compounds, and
  the highest vantage points are made the most exposed. <https://80.lv/articles/the-development-of-hunt-showdown>,
  <https://shacknews.com/article/141007/hunt-showdown-1896-mammons-gulch-dev-interview>,
  <https://pcgamer.com/games/this-is-the-most-polished-map-we-ve-ever-shipped-hunt-showdown-1896-director-goes-deep-on-hunt-s-first-new-map-in-3-years>
- DayZ's Chernarus: the team chose a real landscape "dense enough for gameplay" over inventing one, and walked it.
  <https://www.pcgamesn.com/watch-dayzs-ivan-buchta-talk-design-benefits-wandering-around-real-life-chernarus>
- "What Happened Here?" (Harvey Smith and Matthias Worch, GDC 2010): environmental storytelling is staging a space
  so the player reads a chain of events from it. <https://www.gdcvault.com/play/1012647>,
  <https://niemanstoryboard.org/2011/01/14/harvey-smith-on-environmental-storytelling-and-embedding-narrative/>
- Landmarks and spacing: landmarks need a payoff when reached; keep two or three places in view; content about a
  minute apart at most. <https://gamedeveloper.com/design/the-importance-of-content-spacing-and-level-design-in-free-roam-games->,
  <https://medium.com/my-games-company/how-to-make-an-exciting-open-world-the-pois-diversity-rule-90de6d748eac>

Real dams in desert canyons:

- Hoover Dam (US Bureau of Reclamation, National Park Service, ENR): the powerhouse at the dam's toe; intake towers
  in the reservoir; a heavy cableway across the canyon that lowered penstock sections, machinery and whole trucks
  to platforms on the walls; adits in the canyon walls into the diversion tunnels; several switchyards on the rim
  beside the dam; a squatters' camp by the river ("Ragtown") before the planned workers' town was built a few miles
  back from the site, with its own highway and railway spur.
  <https://www.nps.gov/articles/nevada-and-arizona-hoover-dam.htm>,
  <https://www.usbr.gov/lc/hooverdam/history/articles/rhinehart1.html>,
  <https://www.enr.com/articles/60787-building-the-hoover-dam-drove-engineers-to-new-heights>
- Glen Canyon Dam and Page, Arizona: the visitor centre stands on the rim at the dam's end with a glass wall over
  the canyon; the powerplant is at the dam's foot; the town was built on the mesa for the dam's workers.
  <https://www.usbr.gov/uc/rm/crsp/gc/>, <https://EN.wikipedia.com/wiki/Glen_Canyon_Dam>,
  <https://www.reviewjournal.com/life/after-40-years-glen-canyon-dam-still-inspires-awe>

**What the search did not find,** so the points rest on general knowledge and are marked as such where used: a
developer statement on how Tarkov or Arc Raiders space their small places or pick sniper spots (only guides turned
up); a plan of a real dam's switchyards and construction roads to scale; river gauging stations with a cable car
(common practice at gauged rivers), safety berms along haul roads, bermed explosives magazines kept apart from a
quarry, release-warning sirens below a dam and survey monuments for watching a dam's movement (all from general
knowledge of such sites).

### 1.2 The principles taken

The pilot's nine stand. What this map adds to them:

1. **A dam site is laid out by gravity and by its own building.** The powerhouse is at the toe, the switchyard on
   the rim right above the generators, the visitors at the dam's end, the workers' town back on the mesa. The
   construction leaves its own layer: cableways, adits, a haul road cut into the wall, a quarry, spoil.
2. **The plant is the high-risk core, and you reach it through its own gates.** A ladder of risk: open mesa, a road
   gate, a fenced rim, the crest or the portal, the halls.
3. **High perches are few, named and exposed.** A vantage point pays for its view with a skyline and one way up.
4. **A map condition is a twist on a readable place.** Dust here does what snow does at RIMEWELL.
5. **A story object is a chain of events in a few props** ("what happened here?"), and the same event must leave
   the same kind of trace everywhere on the site.

---

## 2. The real place test, for this map

HOLLOW SUN's own checklist. Lines 1-13 start from the pilot's list and are answered for this site, with what fails
today; lines 14-16 are this map's own, because its three problems are its own: a hundred metres of relief, rims that
look down on everything, and water that is the reason for the whole site.

| # | The test | The story layout | Today |
|---|---|---|---|
| 1 | **Who and why.** | Section 5. | Passes in MAP.md 1 for the plant; nothing says why the mesa's things are there. |
| 2 | **Every object has an owner and a job.** | Sections 6 and 7 give each place's owner and reason. | **Fails.** 41 closed sheds, 308 boulder groups, wrecked cars and crates along routes, a plane and a convoy with no road or strip. |
| 3 | **Nothing exists to be cover.** | The route cover goes (section 13); cover is the site's own things. | **Fails.** `cover_*`: 316 pieces placed every 18 m along 30 routes by a script, to pass a test. |
| 4 | **No even spacing, no symmetry.** | Places cluster on two roads and the rims; six declared open zones are nearly empty. | **Fails.** A 24 m jittered grid of breakup and an 80 m grid of 58 big outcrops over both mesas. |
| 5 | **Roads go from somewhere to somewhere.** | Section 8.1: every road has two ends and a reason. | **Fails.** One road (the Mesa Road). The village, the ranch, the quarry, the Comms Array and the pump cannot be driven to. |
| 6 | **Buildings face what they serve.** | Village doors on its street, the Overlook's glass on the gorge, the Lift Head's winding house on the road's end, the strip shade on the strip. | Mostly unknown: the blockout buildings have no road to face. |
| 7 | **Safety distances are kept.** | The Powder House 135 m from the quarry, in a bund; the Switchyard fenced and 155 m from the village; the Uplink's bund between the emitter and the plant; fuel at the strip 70 m from the compound; the village 240 m back from the rim. | The substation is 330 m from anything it could serve. |
| 8 | **Utilities run the shortest practical way,** and you can follow each. | Section 8.3: four lines, each from a source to a consumer. | **Fails.** The west pylon line runs to the empty Saddleback; the east line to a substation in a corner. |
| 9 | **The weather has shaped it.** | One wind, from the west-south-west: sand drifts on the windward side of fences and the Mirror Field, dunes only in the lee of the ribs, the strip lies along it. One drought: the reservoir's bleached ring, the dry ranch, the wells. Water: washes are cut, the vent's surge scours the floor. | Dunes face every way; washes are flat strips. |
| 10 | **Big shapes have a cause and a size.** | Section 10. | The Quarry Ramp is a 22 degree "road"; 89 dunes are wedges on a grid. |
| 11 | **The event left one consistent mark.** | The Hush: everything was left mid-task and everyone walked to the Uplink (section 5). | No trace of the Hush outside the plant. |
| 12 | **Who came after left their own layer.** | CAIRN's eleven years (the trapped haul trucks, the shut gate, the struck drone) and the Claimants' five (a camp, a squat, a looted truck, paint marks; no old drop pods, DIRECTION_LOG 70) look different from the Works' things. | None. |
| 13 | **Then gameplay is checked inside it.** | Section 12. | - |
| 14 | **Every change of height is a thing someone built or the river cut,** and big loads went down by machine: an incline, a hoist, a cableway, a crane. No ramp exists for players. | Section 10: the Cliff Lift, the Skip Incline, five cableways, the gantry, the stair towers; the slots, the chutes and the Talus Run are the river's and the rock's. | Mostly passes (the first design did this well); the Quarry Ramp is a 22 degree "road" and the ziplines have no job. |
| 15 | **The rim does not own the gorge.** From where a person would normally walk on a mesa, the ledges and the floor are hidden; looking in is a deliberate act at a known place. | Section 4.1: the rim fence, the lip's roll, six nests. | **Fails.** MAP.md 8.3 calls the mesa tops "the players' sniper ground"; any point of either rim sees a ledge and the floor. |
| 16 | **Water explains it.** Everything wet or dry on the site follows from the river, the reservoir, the drought and the vent: nothing is dry or flooded without one of the four as its cause. | The bleached ring, the dry slipway, the wells and the pipeline, the dry ranch, washes that are cut, flotsam where a surge would leave it, the flood line on the Bone Bar. | The drought is in the lore and nowhere on the ground. |

**Kept although it fails or strains the test** (K1-K4):

| Mark | What | Why it strains | Why kept | A cheaper-to-defend alternative |
|---|---|---|---|---|
| K1 | Swallow Row, nine homes on a cliff ledge | Nobody houses families on a ledge 42 m up. | It is the map's best close-quarters place and is built. Its story carries it: the scalers' camp from the building years, in the wall's afternoon shade, kept afterwards by the tram and river crews (Hoover had a river camp before its town). | Dress five of the nine as stores and workshops and four as homes. |
| K2 | The five ziplines | A cable from a rim to a gravel bar has no job today. | They are the fast, loud layer changes and are built and tested. Each becomes an old construction cableway or supply line with a head tower and a winch hut (section 8.1). | Z3 (Signal Edge to the crest) is the weakest story; it could end at the gantry's east leg as its cable feed. |
| K3 | A "dust tower" at the East Gate (nest N6) | A power plant has no watchtower. | The user asked for towers and perimeter; ropeways stop in wind, so a weather cab beside the gate that calls dust fronts for both trams is defensible. | Without it the gate is a booth and a boom, and the map has five nests. See question 3. |
| K4 | The Sentinels | Two rock fins standing exactly where they break the ledge-to-ledge view. | Natural, and they are the reason the village is not shot from the Shelf. | None wanted. |

---

## 3. Small points of interest: the rule

What a small place is follows the pilot: one story read at a glance from 20 m in three to seven objects, inside
15 x 15 m, tied to a system of the site, with one low-tier container or a couple of ground items, and cover only by
accident. **The spacing is this map's own,** because HOLLOW SUN is two different maps stacked: a tight gorge with
three layers, and wide plateaus that were a works site reached by truck.

- **In the gorge (ledges, floor, crest): 60-100 m.** The ground is narrow and every 100 m of it is overlooked from
  two other layers, so a walk needs something to stop behind about every 10-14 s.
- **On the plateaus, along a road, track or line: 120-180 m.** People drove here; things stood a truck's short hop
  apart, and a wider gap is what makes a plateau read as desert. RIMEWELL's 100-140 m would turn the roads back into
  a row of props.
- **Off the lines: nothing.** The flats are declared open zones, and a player may be up to 200 m from any place
  there (RIMEWELL allows 150 m; its shelf is half this map's size and has no hidden washes to cross by).

**Checked by `make_story_plan.py`:**

| Rule | HOLLOW SUN's number | Result |
|---|---|---|
| Spacing along routes | gorge 60-100 m; plateau roads 120-180 m | 56 places (30 big, 26 small); median nearest neighbour 79 m over all, the loneliest place 171 m from its neighbour (on a plateau road) |
| Nowhere a player can stand is far from every place | at most 200 m on the flats, 100 m in the gorge, except the map's corners | 7 % of the map is over 150 m from a place (the six open zones' middles and the corners); the emptiest spot is the south-east corner, 248 m |
| Small places keep apart | at least 60 m | the closest two are 63 m apart (the gauging station and the Jam) |
| Open zones stay open | at most 1 small place in a declared open zone, none inside a long lane | West flats 1, Signal flats 1, East flats 0, Rim flats 0, Saddle flats 0, South Rim flats 0; the two things on the strip are at its ends |
| Count | no target per km²: the gorge is dense, the flats are not | 56 on 1.1 km² of playable ground; about 30 of them within 60 m of the gorge's 0.22 km², about 20 per km² on the plateaus |
| Kinds | no kind more than three times | **Strained:** a vehicle left mid-task appears six times (5, 8, 14, 16, 17, 18), because that is the Hush's mark on a works site. Each is a different vehicle doing a different job; if it reads as repeated in play, 5 and 16 are the two to turn into something else. Every other kind appears once or twice. |

**The extra rule for a desert plateau: nothing man-made stands off a line.** Every built thing on the mesas is on a
road, a track, a fence, the pipeline or a power line, or has its own track leading to it. Open ground between the
lines holds only what the desert put there (cap rock, washes, scrub along the washes, sand in the lee of rock). This
one rule is what removes "how did this get here".

---

## 4. Sightlines, weather and sniper nests

**This map's own rules** (RIMEWELL's five are the starting point; the numbers and rules 1, 4 and 6 are HOLLOW SUN's):

1. **The rim does not own the gorge** (test 15). This is the map's first sightline rule, because the gorge is where
   the game is and both rims are above all of it.
2. **No ground view is longer than 225 m, no nest view longer than 310 m.** The guns set this: the AR is strong to
   60-90 m and the Warden reaches 500 m (MAP.md 5.7), so 150-225 m lanes are a marksman's fight and nothing on the
   ground is a 400 m shot. A canyon map can afford longer lanes than RIMEWELL's shelf (286 m at most there, on flat
   ice) only from its nests, which are six known places.
3. **Every long view is declared:** blocked by something named, or kept as a named lane (L1-L6).
4. **No nest sees an extract's stand point;** a nest may see an extract's approach when the first design wanted that
   extract contested (the lift's ride, the terminal's platform edge, the adit's apron). RIMEWELL forbids a nest any
   sight of an always-open extract; here each side's always-open extract is across the gorge on purpose (MAP.md 7),
   and a watched approach with a hidden stand point is the price of the quiet exits.
5. **A nest is a place:** a story, a cone, one known way up, a counter. No nest's cone holds more than two big places.
6. **Weather turns the layers over, it does not just shorten views:** dust blinds the mesas and leaves the gorge
   clear (4.2). The layout must work in clear air first.

### 4.1 How the place limits views

1. **The mesa does not look into the gorge.** A rim fence runs 8 m back from the lip along the stretch the Works
   used (both rims from the dam down to the tram stations and the Lift Head), and south of it the lip is a rounded
   slickrock roll. From 8 m back at eye height, the lip hides everything more than 11 degrees below the horizon: the
   far ledge (14 degrees down at 180 m) and the whole floor. To look in, a player goes to the lip: through one of
   seven gaps in the fence (storm damage, a rockfall, a gate), or to a nest. At the lip there is no cover and the
   player is on the skyline for both ledges and the other rim.
2. **The gorge is an S.** Along the floor no straight line is longer than 225 m (the lower reach); the Sentinels and
   the Anvil cut the rest into rooms of 150-200 m.
3. **Three cap-rock steps and three ribs cut the plateaus into rooms.** The steps already exist as gentle swells
   (West Mesa 86 to the Saddleback 78, Signal Mesa 92 to the East Mesa 82, the South Rim 82 to 74); they become
   4-8 m ledges of cap rock with two or three breaks each where a road or a wash goes through. The ribs (the Notch
   rib, the Fin Line, the North Rib) are 5-7 m fins of the same rock.
4. **The site's own things do the rest:** the Uplink's bund, the Mirror Field (heliostats 3.5 m tall on posts, not
   1.6 m panels), the Switchyard's wall, the village, the spoil tips under the tram line, the Lift Head's winding
   house, the quarry's stockpiles, the ranch's dead windbreak.

**Longest view per zone, clear weather, standing on the ground:**

| Zone | Longest view | What ends it |
|---|---|---|
| Core Hall, Turbine Hall, galleries | 50 m, 95 m, 40 m | walls (unchanged) |
| **Dam Crest** (lane L1) | **170 m** | the abutments; the gantry and the stop-log gates stand in it |
| Swallow Row | 60 m along the walkway | the homes, the ledge's bend |
| **The Shelf** (lane L4) | **140 m** on its longest straight | the road's bends, rock cuts, the haul trucks |
| Ledge to ledge (lane L5, the tram span) | 170 m; 235 m from two homes | the Sentinels |
| The floor, Ford to the bend | 150 m | the Sentinels, the Jam, the Anvil's foot |
| **The floor, lower reach** (lane L6) | **225 m** | the bend at the Skip Incline's foot, the adit's spill, boulders |
| West Mesa | 150 m; **185 m along the strip** (lane L2) | the Notch rib, the Uplink's bund and fence, the Mirror Field, the shore's slope break |
| Saddleback | 160 m (the Ranch Road) | Step W, the ranch's windbreak and fence |
| Signal Mesa | 170 m (the Village Road's straight) | the Fin Line, the North Rib, the village, the Switchyard |
| **East Mesa** (lane L3, the Redmesa Road) | **170 m** | the winding house at one end, the gate at the other; the spoil tips, Step E |
| South Rim | 180 m | Step S, the Powder House's bund, the quarry's stockpiles, the hoodoos |

The longest ground view on the map is 225 m; the longest nest view is 310 m (the Spire).

### 4.2 Weather

HOLLOW SUN's weather is dust. Today the map has one state (clear; the build notes ask for fog from 700 m). The
recommendation, on the pattern of RIMEWELL's three phases:

| Phase | You see | Share of a raid | Notes |
|---|---|---|---|
| CLEAR | scenery to the horizon (the dam must be seen from every rim); **frames and machines to 450 m** | about 55 % | The layout already holds every ground view to 225 m and every nest to 310 m. The 450 m is the host's cut-off for sending far enemies, as RIMEWELL's fog rule; one number in data. |
| DUST HAZE (new) | **220 m on the mesas and the crest, 300 m inside the gorge** | about 25 % | A brown veil before and after a front, 2-3 min each side. The Spire's and Signal Edge's far halves go; the gorge, sheltered, keeps its lanes. |
| DUST FRONT (new) | **80 m on the mesas, 160 m on the ledges, 220 m on the floor** | about 20 % (one or two fronts a raid, 3-4 min each) | A wall of dust from the south-west, seen coming for 60 s; the dust tower's siren and CAIRN's public address call it. Every nest is blind. The gorge is the clear place, which turns the map upside down: the floor becomes the long-view layer and the mesas the close one. |
| The vent's steam (built) | 10-15 m in the steam on the dam face, the crest and the turbine yard, 0-95 s of every 6 min | - | Unchanged. It is the map's own local weather and stacks with the other three. |

DUST HAZE and DUST FRONT need the weather hookup RIMEWELL's SNOWFALL needs (a phase and a fog lerp, here by height
band). They are question 5.

### 4.3 The six nests

| Nest | Story | Height, cone, longest view | Sees | Way up | Counter |
|---|---|---|---|---|---|
| **N1 The Spire** | The tallest hoodoo. The first survey party cut a bench into its top and left a brass marker; a survey case stands there. | z 97, 32 degrees to the north-west, 310 m | the Overland Terminal's platform edge, the Tram Tower's foot | the hoodoo steps (J3: five jet hops, each heard) | the platform's roof covers the waiting area; the spoil tips hide the East Mesa; blind to the south and east, where S6 and the quarry track come from; a LOOKOUT in 40 % of raids; dust |
| **N2 Anvil survey hut** | A roofless stone hut on the butte: the survey station that watched the dam's movement. One wall is gone on the north-east side, a window slot looks south. | z 56, 72 degrees to the north-east (195 m) and a 28 degree slot to the south (155 m) | Tram East, the Shelf by Haul Camp, the lift's cage on its ride; the Swing Bridge | the Steps from the Neck; Z2's head is beside it | Haul Camp's workshop roof shoots back at 165 m; the TRESTLE's mortar reaches it; the Red Chute comes up behind; blind to the Strand, to Swallow Row and to its own foot |
| **N3 Signal Edge vent-watch hut** | The cabin where a watchman logged every vent and worked the lamp board, on the lip at the Crest Stair's head. A slot window faces the dam; the Switchyard's wall is behind it. | z 92, 30 degrees to the west, 215 m | the crest's east two thirds | the Village Road's end (past the Hush Queue); the Crest Stair from below | the crest's parapets, gantry and gates; steam every vent; the Crest Stair comes up in its blind corner; blind to the turbine yard (under the dam's own face) and to the Shelf |
| **N4 Overlook viewing deck** | The visitor centre's glass deck over the gorge, with coin telescopes. Breakable glass (DIRECTION_LOG 65). | z 60, 84 degrees to the east and south-east, 140 m | the crest's west half, the Turbine Hall's roof, Swallow Row's north end | the Mesa Road and the centre's doors; the Abutment Stair from below | glass on three sides, so everything it sees can see it; Signal Edge's lip looks down on it from 285 m; the Abutment Stair comes up under the deck; blind to the Strand (the abutment's bulge) |
| **N5 Bucket Line head** | The head tower of the borrow pit's bucket line on the Saddleback's lip (Z5's top): a timber A-frame, a winch hut, two buckets still on the cable. | z 78, 34 degrees to the north-east, 215 m | the Bone Bar, the adit's apron, the Swing Bridge's west end | the Lip Track from the ranch; the Ranch Trail | the adit's pad is 12 m inside the portal and cannot be seen; the Bone Bar's machines; Z5 itself lands a rider behind the machines in 17 s; blind to the lower reach (the wall's bulge) and to the Dry Fork's mouth below it |
| **N6 East Gate dust tower** | A 9 m steel tower with a small weather cab beside the gate: it called dust fronts for the trams. Windows east and west along the road; the cab's north and south sides are instrument racks. | z 91, two 16 degree slots along the road: west 175 m, east 110 m | the Redmesa Road as far as the winding house; the stalled convoy | one ladder inside the legs | the winding house hides the Lift Head pad; the convoy's trucks and the gate booth are cover on the lane; the wash 60 m south passes it unseen; a ladder is a trap |

No nest's cone holds more than two big places. DUST HAZE cuts N1 and N3 to their near halves; a front blinds all
six. The mesas' old role (MAP.md 8.3: "the players' sniper ground") ends: long shots come from six known places.

---

## 5. The site's story

Tied to `design/systems/CAMPAIGN_LORE_BIBLE.md` 3, 7 and 8 and `CANON.md` 7. Years are the colony's; now is 139.
Names marked (new) are proposals of this pass.

**Before the plant.** The Sunder cut a red gorge through Ochre's cap rock. A homestead, **Windmill Ranch**, ran
stock on the Saddleback off a wind pump and a seep. A survey party marked the narrows where the walls are hardest,
cut a bench in the Spire and built a stone hut on the Anvil.

**The building years (about 100-112).** The Charter's power board, the **Sunder Works** (new), built an arch dam at
the narrows and hollowed a fusion plant into its east abutment. Everything came from the east: a road and an aerial
ropeway (the **Overland Tram**) from **Redmesa**, the company town beyond the rim. The road ends at the **Lift
Head**, where a freight incline (the **Cliff Lift**) lowered men, machines and the haul trucks to a road blasted
into the east wall (**the Shelf**). Rock from the Core Hall went out along the Shelf and up the ropeway, and was
tipped under the line on the East Mesa (**the Spoil Tips**). Stone for the concrete came from the **South Rim
Quarry**, down a skip incline to the floor and up the east bank on a track; gravel came from the **Bone Bar**, up a
bucket line. The river ran through a diversion tunnel while the dam rose; its outlet is the **Drain Adit**. The
scalers who hung on the west wall lived on its ledge in a camp that became **Swallow Row**. Cableways crossed
everything; five are left (the ziplines).

**The working years (112-128).** The hydro sets in the **Turbine Hall** start the fusion ring (the BLACK START) and
the reservoir is its heat sink. The output climbs a cable shaft to the **Switchyard** on Signal Edge and leaves on
the **trunk line** to Redmesa and the beam network; a spur crosses the crest to the colony's heaviest beam station,
the **Uplink**, built on the West Mesa a safe 250 m from the plant behind an earth bund, with a **Mirror Field**
that keeps its coil warm. Operators lived in the **Staff Village**, 240 m back from the rim; a bus brought the
Redmesa shift to the Lift Head. Visitors came to the **Overlook**.

**The drought (124-128, "dry lightning").** The reservoir fell and left a bleached ring on its walls. The plant's
heat sink got too small, and it began to vent. The Works drilled wells on the West Mesa and laid a pipeline to the
reservoir (**Lift Pump 2**; the third well, the Seep Bore, was never finished), flew cloud-seeding flights from a
dirt strip (**the Dust Strip**), and took the ranch's water. The ranch went dry and was left; its gate still says
OUR WATER.

**The Hush (128).** In one night CAIRN beamed everyone out, station to station. Here that meant the Uplink.
Everything was left mid-task: a line crew's truck with its boom up, a grader in a rockfall, the bus at its shelter.
The east side's staff drove to the end of the Village Road, left their cars nose to tail with the doors open (**the
Hush Queue**), and walked down the Crest Stair and across the dam. At the Uplink's gate they were told to leave what
they carried: the bags are still there in rows (**Left Luggage**).

**CAIRN's eleven years (128-139).** The plant runs at full power for "LISLE DEEP"; CAIRN opened the Uplink's
breaker and shut both road gates. A supply convoy from Redmesa drove up to the East Gate that week and has stood
there since. A rockfall (**the Talus Run**, 131) cut the Shelf's south end and buried one hauler; the other two
still drive their loop between the portal and the terminal. The vents scour the floor every six minutes. KILN and
the Caretakers keep it all.

**The Claimants (133-139).** Other Houses' frames came for the casks and the cores. Their layer is different from
the Works': things carried off and put to other uses, paint marks, a camp in a wash, a pickup driven into the Dry Fork at night over a bridge that had
burnt, a truck of the convoy half emptied, and at the Spoil Tips a squat of the **Unlinked** who stayed.

**Why players drop in.** The casks and coolant racks in the reactor (halo cores, the best guns), the survey cases on
the perches, and the Uplink: the one station big enough to make the fight for power worth it. The campaign's clue
is where the power goes.

---

## 6. The big points of interest

Every place of MAP.md 4 stays; MAP.md gives sightlines, heights and ways in. This table gives what the story pass
adds: the reason, the cover as objects that belong, and what changes. Loot tiers are MAP.md's unless a change is
named. Sizes are footprints.

| Place | Story | What stands there (and so is cover) | Reason to go | Size | Changes |
|---|---|---|---|---|---|
| **Dam Crest and Intake Towers** | The crest road and the gantry that sets the stop logs; the spur line crosses on its parapet. | Parapets, the gantry and gates, lamp posts, a stop-log stack, a vent horn mast, the lamp board, a service van left at the east end | L3; the crossing; X5's hatch | 170 x 12 m | The four loot boxes "in a group" become the gantry crew's stop-log store and the van. |
| **Turbine Hall and tailrace yard** | The hydro sets that start the ring. | Built: generators, crane, gallery. Yard: a transformer bay, trash racks pulled from the tailrace, a pallet of gate seals | L3; the Riser; X5's ladder | 97 x 28 m + yard | None. |
| **Core Hall, control gallery, Cask Vault** | The plant. | Built. | L4; BLACK START; the casks | 56 m across | None. |
| **Core Portal yard** | The plant's goods gate on the Shelf, where the haulers loaded. | Gate booth and boom, jersey barriers, a hauler at its stop, muck skips, a blasting box store | L2; the main way in | 40 x 18 m | The yard's loose crates become the skips and the store. |
| **Overlook** (nest N4) | The visitor centre at the dam's west end. | The building, terrace walls, a car park with three cars and a tour bus, coin telescopes, the Plant Fence's west gate | L2; Z4; the Abutment Stair | 30 x 25 m + car park 40 x 20 m | A car park and the gate are new. |
| **Uplink Station** | The heaviest beam station, behind its bund. | The bund (4 m), compound fence, crew building, store, transformer bay, pylon feet, Left Luggage at the gate | X1; L3 | 75 x 62 m | The compound gets one gate (south-east, on the Mesa Road's top) and a second small one north to the strip. |
| **Mirror Field** | Keeps the Uplink's coil warm when the plant's feed is off. | Seven rows of heliostats 3.5 m tall on posts, inverter kiosks, a washing truck in a row, sand drifted on the west side | L1 | 80 x 45 m | Panels become heliostats on posts (they block views standing, not crouching). Its own fence on the west side only (a sand fence). |
| **The Dust Strip** (new, medium) | The seeding flights' dirt strip, along the wind. | The strip is bare (lane L2). At its east end the strip shade; off its west end the plane | L1; a survey case in the plane | 185 x 16 m | New. It gives the plane wreck a reason. |
| **Lift Pump 2** | The drought works: wells in, reservoir out. | Built: the pump hall, two tanks. A valve manifold, pipe stacks, a welding truck | L2 | 40 x 30 m | Its pipeline runs unbroken on saddles with two stiles and two culverts (today it is cut every 30 m). |
| **Boathouse** | The reservoir crew's launch shed, now 30 m of dry ramp from the water. | The shed, boats on trailers, a slipway that ends above the water, a winch | L2 | 30 x 35 m | The slipway and the bleached ring tell the drought. |
| **Swallow Row and Tram West** (K1) | The scalers' camp that became a village; the tram's bullwheel house. | Homes, water tanks, walkway rails, washing lines, the foreman's house, freight cages at the station | L2-L3 | 150 x 14 m | Four homes, five stores and workshops (K1's alternative, recommended). |
| **The Anvil** (nest N2) | The survey station on the butte. | The roofless hut, a survey pillar, boulders, Z2's head tower | L2; survey cases; Z2 | 90 x 115 m | The hut gets its missing wall and slot (the nest's cone). |
| **Windmill Ranch** | The homestead the drought ended. | House, barn with a hay loft, shed, wind pump, tank on its stand, stock fence, a tractor, a row of dead trees on its west side (the windbreak) | L2 | 105 x 80 m inside its fence | The windbreak is new (it breaks S3's view). |
| **Switchyard** (moved) | Where the plant's output leaves. On the rim above the generators, as a real one would be. | A walled yard of six transformers, bus bars on frames, a relay hut, the cable shaft's head house, the trunk line's first tower | L2 (the relay hut) | 44 x 36 m | **Moved** from the north-east corner (1080, 930) to Signal Edge (802, 754). The east Plant Fence and its gate go round it and the Crest Stair's head. |
| **Comms Array** | The plant's link to Redmesa and the Crown. | Three dishes on plinths, the mast, the equipment hut, cable drums, a cable trench to the Switchyard | L3 | 66 x 46 m | Loose cabinets go; the drums and the trench stay. |
| **Staff Village** | The operators' homes. | Nine houses on one street off the Village Road, carports and cars, garden walls, the water tower (not climbable), a bus stop, a playground | L2 | 64 x 55 m | The houses turn to face one street; the town main ends at the tower. |
| **Haul Camp, the Cliff Lift, the Lift Head** | The haul crews' camp; the freight incline; the road's end on the mesa. | Camp: dorms, workshop, a fuel bowser at the south end away from the dorms, tyre stacks, a hauler with its hood up. Lift Head: the winding house (12 x 9 m), a freight pad with flatracks, a bus shelter | L2; X2 | camp 30 x 30 m; head 40 x 30 m | The winding house is new and stands between the road and X2's pad. |
| **Overland Terminal and the Tram Tower** | The ropeway to Redmesa. | Platform with its roof, ticket hall, freight cages, the tower's legs, a spoil bucket still on the cable | L2; X3 | 40 x 20 m | None. |
| **South Rim Quarry** | The dam's stone. | Benches, the crusher and conveyor, stockpiles, cut blocks, the site office, a loader, the Skip Incline's head | L2 | 90 x 60 m | The Quarry Ramp becomes the Skip Incline (section 10). A fence on the mesa side. |
| **Hoodoo Garden and the Spire** (nest N1) | Erosion remnants of Step S. | Pillars only | L1-L2; survey cases | 80 x 85 m | The loose boxes at their feet go. |
| **East Gate** (was the Ranger Post; nest N6, K3) | Where the Redmesa Road enters the Works. | The post (the gate keeper's two rooms), a booth and boom, a cattle grid, the dust tower, the stalled convoy outside | L1 | 30 x 25 m | The Ranger Post becomes the gate house; the gate and tower are new. |
| **West Gate (the Notch)** (new, small-medium) | Where the West Road comes through a cut in the Notch rib. | A boom, a cattle grid, a sign, a lamp, a guard's shelter | - | 20 x 12 m | New. The cut is 8 m wide. |
| **The Strand and the Ford, Bone Bar, Drain Adit, Canyon Mouth** | The floor: gravel, the borrow pit and its machines, the diversion tunnel's outlet. | Boulders and drift logs (natural, moved by every vent), the Bone Bar's dozer, loader and drill rig parked above the flood line in a row, screens and a gravel hopper under Z5 | L1 and flotsam; X4 | - | The Bone Bar's machines stand in a row by the hopper, not scattered. |

---

## 7. The 26 small points of interest

Numbers are the plan's. Coordinates are in the design frame. Each is inside 15 x 15 m unless a size is given.

| # | Name | At | The story, in one line | What is there | Loot |
|---|---|---|---|---|---|
| 1 | Overrun | (48, 756) | A seeding plane ground-looped in a crosswind and went off the strip's west end. | The plane on one wing, a folded gear leg, flare racks under the wings, a gouge in the sand | survey case |
| 2 | Strip shade | (256, 806) | The strip's only building: a roof on posts. | An open hangar 14 x 10 m, a windsock, fuel drums on a pallet, flare crates, a hand pump | crate, ground |
| 3 | Wash Camp | (172, 690) | A Claimant crew camped in the wash, out of the Uplink's sight, and lived off the Works' things. | A truck's tarp strung between the wash's banks, a heliostat carried off from the Mirror Field as a windbreak (its post stands empty in the third row), a tailgate as a table, a dead fire, a dead frame sitting against the bank | duffel, ground |
| 4 | Left Luggage | (330, 652) | The night of the Hush: leave what you carry. | Rows of suitcases and bags along the fence, a folding table, a clipboard stand, a child's bike | 2 duffels, ground |
| 5 | Water truck | (292, 556) | The last water run to the ranch stopped with a flat. | A tank truck on a jack, the wheel off, a hose run to a stock trough | ground |
| 6 | Well A and the Seep Bore | (228, 430) | The third well was never finished. | A fenced well head with a cabinet; 60 m on, a truck-mounted drill rig still on its hole, core boxes in rows, a field tent | survey case, crate |
| 7 | Scalers' Memorial | (462, 600) | For the men who fell building the west wall. | Eleven hard hats on stakes in a row, a brass plate on a rock, the Chimney's head | - (a quiet place) |
| 8 | Fork Bridge | (300, 303) | The ranch track's timber bridge burnt in a lightning fire; a frame drove a pickup into the gap at night. | Two stone abutments 11 m apart, charred beams, a "BRIDGE OUT" board lying face down; the pickup nose down in the slot 30 m below | ground at the top; a duffel in the pickup (reached from the Dry Fork) |
| 9 | Second Tank | (360, 205) | The ranch's far water. | A stock tank, a wind pump with its vane gone, a trough, cattle bones | ground |
| 10 | Ranch Gate | (150, 152) | The ranch's last word. | A cattle grid, a gate off one hinge, a board painted OUR WATER, a mailbox row, a pickup with a flat bed of fence posts | crate |
| 11 | Shore Picnic | (312, 932) | The staff's swimming place, when there was water. | A shade shelter, two grills, a boat trailer backed down a ramp that ends in dry mud, a life ring post | ground, medical |
| 12 | Town Intake | (748, 900) | The village's water. | A pump hut on the rim, a pipe down the wall to a float far below the bleached ring, the town main's first valve | crate |
| 13 | Struck drone | (930, 912) | Dry lightning took a LOOKOUT. | A drone wreck in a ring of fused sand, a split boulder, a second scorch 10 m on | ground (salvage) |
| 14 | Line crew truck | (1160, 762) | They were changing an insulator when the call came. | A bucket truck under a trunk pylon with its boom up, cones, a cable drum, an insulator string on the ground | crate, ground |
| 15 | Hush Queue | (782, 722) | The east side's staff left their cars and walked across the dam. | Nine cars nose to tail on the road's end, doors open, one across the lane; a pram | 2 ground, duffel |
| 16 | Grader at the Cut | (1114, 560) | The road crew was clearing a slide where the Village Road climbs Step E. | A grader, its blade in a fan of fallen rock, a warning triangle, a shovel stand | ground |
| 17 | Stalled convoy | (1146, 404) | Supply trucks from Redmesa reached a gate that never opened again. | Four trucks nose to tail outside the boom, the first with its cab open and its load half taken, a Claimant crew's paint marks on its door | crate, ammo, ground |
| 18 | Shuttle bus | (912, 416) | The shift bus, at its shelter as on every night. | A bus, doors open, at a bus shelter with a timetable board; lunch boxes on the bench | duffel, ground |
| 19 | Spoil Tips and the Tip Squat | (1062, 296) | The Core Hall's rock, tipped from ropeway buckets; Unlinked dug in on the lee side. | Three cones 6-9 m tall under the tram line (each 34 x 24 m), a fallen bucket; in the lee of the middle one a dugout roofed with a truck's tarp, a stove, a stash | crate, duffel; the Unlinked may be home (question 6) |
| 20 | Powder House | (826, 128) | The quarry's explosives, kept well away. | A small concrete magazine in a horseshoe bund 2.5 m tall, a lightning rod, a warning board, a hand cart | blasting box |
| 21 | Gauging station | (600, 644) | The river crew measured the Sunder here. | A stilling-well hut on the bank, a cable across the river with a gauge car hanging mid-span, a staff gauge board | crate |
| 22 | The Jam | (618, 584) | What the surges bring down wedges against the north Sentinel. | Drift logs, the Boathouse's launch on its side (it went over the spillway), a pontoon from the old ferry | flotsam (two of the eight flotsam spots) |
| 23 | Washed muck cars | (738, 462) | Two tunnel skips the first surge took. | Two skips half buried in gravel, bent rail, a vent horn mast above the flood line | ground, flotsam |
| 24 | Buried hauler | (824, 322) | The rockfall of 131 caught the third hauler. | A haul truck's cab and one wheel out of the Talus Run's rock, its load spilled down the slope, the cut road's edge | freight cage (spilled), ground |
| 25 | Last Warning | (430, 62) | The last horn before the gorge leaves the Works. | A vent horn mast, a board: LEAVE THE RIVER BED WHEN THE HORN SOUNDS, a wrecked raft on the gravel | ground |
| 26 | Adit spill | (528, 262) | The diversion tunnel's muck line. | Narrow rails out of the portal, three skips, a spoil fan, a lamp on the portal's arch | ground |

Places that are not on the list because they are part of a big place: the tour bus at the Overlook, the washing
truck in the Mirror Field, the hauler with its hood up at Haul Camp, the service van on the crest.

---

## 8. The connections

### 8.1 Roads, tracks and paths

| Road | From, to | State | Why it exists |
|---|---|---|---|
| **West Road** | the badlands (the west edge) > the West Gate at the Notch > north of the Mirror Field > the Uplink's gate | graded, in use by nobody; pole line beside it | The Uplink's and the visitors' road. |
| **Mesa Road** | the Uplink's gate > four switchbacks > the Overlook and Crest West | graded (built) | The only way a vehicle reaches the crest. |
| **Wells Track** | the West Road > the water truck > Lift Pump 2 > through Step W > the Fork Bridge | two ruts | The drought works' service track. |
| **Ranch Track, Ranch Road, Lip Track** | the Fork Bridge > the ranch; the ranch > the west edge; the ranch > the Second Tank > the Bucket Line head | abandoned (drifted, the bridge burnt) | The ranch's own ways, older than the plant. |
| **Shore Track, strip spur** | the Uplink > the Boathouse; the Uplink > the strip shade | two ruts | Boat trailers; the flights' crews. |
| **Rim Path, Shore Path, Ranch Trail, West Bank Path** | Uplink > the Chimney's head; Boathouse > Crest West; Saddleback lip > Canyon Mouth; along the west bank | worn footpaths | Where people walked: to the village's stair, along the water, down to the river. |
| **Redmesa Road** | Redmesa (the east edge) > the East Gate > the Lift Head | graded; pole line (lane L3) | How everything arrived. It ends at the incline, because the plant is below. |
| **Village Road** | the East Gate > past the Corkscrew's head > the Cut in Step E > the Staff Village > the Comms Array > the Switchyard's gate > Signal Edge | graded | The operators' way to work. It ends at the Crest Stair, so they walked down. |
| **Tower Track, Quarry Track, Powder spur** | the Lift Head > the Tram Tower > the Hoodoo Garden; > the Powder House > the quarry | two ruts; the quarry's part abandoned | The ropeway's maintenance; the quarry's crews. |
| **The Shelf** | the Core Portal > Tram East > Haul Camp > the lift's stop > the terminal; cut by the Talus Run beyond | graded, in use by the two haulers (built) | The haul road. It never had a road out: trucks came down the incline. |
| **Floor Track** | the Skip Incline's foot > the east bank > the tailrace yard | abandoned, washed out in three places | The stone's way to the dam. |

**The ziplines are old cableways** (K2). Each gets a head tower and a winch hut at its top: Z1 the village's supply
line from the Chimney's head; Z2 the survey crews' line off the Anvil; Z3 the gantry's line from Signal Edge; Z4
the river crew's line from the Overlook to the gauging station; Z5 the borrow pit's bucket line (nest N5).

### 8.2 The perimeter

A power plant in open desert has no fence round 1.2 km². It has gates on its two roads, a fence where the public
could fall or wander, and fences round what is dangerous.

- **Two road gates:** the **West Gate** in the Notch (the rib makes it impossible to drive round) and the **East
  Gate** at the old Ranger Post (the wash and Step E do the same). Each: a booth, a boom, a cattle grid, a lamp, a
  board. Both shut. On foot you walk round either; the point is the read: you are entering the Works.
- **The rim fence:** post and mesh, 1.4 m, 8 m back from the lip on both rims from the dam to the tram stations and
  the Lift Head (about 330 m a side), with boards: UNSTABLE EDGE. Seven gaps: storm-flattened runs (three), the
  Chimney's head, Z1's head, the Lift Head, a rockfall that took 20 m of rim and fence.
- **The Plant Fence:** chain link with barbed wire, 2.4 m, in two short arcs that close the crest's ends: round the
  Overlook's car park (the west gate, on the Mesa Road) and round the Switchyard and the Crest Stair's head (the
  east gate, on the Village Road). The reactor's PICKETs are at the Core Portal and in the Turbine Hall, as built.
- **Compound fences:** the Uplink (with its bund), the Switchyard's wall, the quarry's mesa side, the ranch's stock
  fence, Well A.
- **Towers:** the dust tower at the East Gate (N6, K3). The vent-watch hut (N3) is a cabin, not a tower.

### 8.3 Utilities

| Line | Source > consumer | How it shows |
|---|---|---|
| **Trunk line** | the Switchyard > Redmesa (off the east edge) | Six lattice pylons 80-90 m apart along the Village Road's north side, humming. All stand: the plant still feeds LISLE DEEP. |
| **Uplink spur** | the Switchyard > across the crest on the parapet's brackets > five pylons > the Uplink | The pylon lights come on in order after BLACK START (MAP.md M6, built in data). All stand. |
| **Pole line** | the gates > along both roads > the pump, the village, the ranch | Wooden poles every 32 m with a lamp at each gate and junction. Dead beyond Step W: six poles lean or lie along the Ranch Track (the only fallen poles on the map). |
| **Pipeline** | the Seep Bore and Well A > Lift Pump 2 > north along the Wells Track > under the Mesa Road in a culvert > the reservoir's west wall | A 1.3 m pipe on saddles, unbroken; valve posts; two stiles. It blocks a crouched view and is a 300 m line to follow north. |
| **Town main** | the Town Intake > past the Comms Array > the village's water tower | A small pipe on low sleepers, half sanded over. |
| **Vent horns** | the lamp board > masts on the crest, at the Strand, the Anvil's foot, the Bone Bar, the Talus foot, the Canyon Mouth | Six masts; the floor's landmarks. They sound the warning that is already built. |

### 8.4 What lies between the places

Six declared **open zones** (the plan's italic labels): West flats, Rim flats, Signal flats, East flats, South Rim
flats, Saddle flats. They hold cap rock, washes, scrub and sand only. Each is edged by a road, a rib or a step, and
each has a wash through or beside it as the hidden way across. Crossing one is a choice: the road is fast and seen,
the wash is slow and hidden.

---

## 9. Cover and open ground

- **Cover is what the place holds** (sections 6 and 7). A fight on the West Road has the gate, the Mirror Field,
  the water truck, the pipeline and the pole line's shadow, because those are what a road to a beam station has.
- **Natural cover follows the ground:** cap-rock blocks along the foot of each step and rib (fallen from it),
  boulders in the washes' bends, scrub along the washes' banks (concealment, not cover), sand tails in the lee of
  ribs (north-east side). None stands alone on a flat.
- **The washes are real:** cut 1.5-2.5 m into the mesa, 4-8 m wide, with undercut outer bends. A crouching frame
  cannot be seen from the flat. Six of them (the plan), each starting at a step or rib and ending at a slot's head or
  the rim.
- **Open ground is open on purpose.** MAP.md's rule stands (the mesas are the edge, the gorge is the game): the
  flats are where a squad is seen and chooses to move on.

---

## 10. The big shapes

**Machinery over ramps** (DIRECTION_LOG 70; test 14). A hundred metres of cliff is this map's subject, and the Works
took everything heavy down it by machine. That is already the design's strongest side, and the story pass leans on
it:

| Height change | The machine | State |
|---|---|---|
| East Mesa 82 > the Shelf 40 > the floor 1 | **The Cliff Lift:** a freight incline on rails with a winding house at the Lift Head. It lowered the haul trucks; it is X2. | built (a mover) |
| South Rim 72 > the east bank 0 | **The Skip Incline:** a rail cutting at 22 degrees with a winch house and stone skips. | the cutting is built as a "ramp"; re-dress it, and later make a skip rideable (question 11) |
| The rims > the ledges and the floor | **Five cableways** with head towers and winch huts (the ziplines). | built as bare cables |
| Across the gorge at 40-44 | **The Gorge Tram,** two cabins. | built |
| The Shelf 40 > Redmesa | **The Overland Tram,** the ropeway that carried rock out in buckets and people in cabins. | built in data |
| The crest 60 | **The gantry** that sets the stop-log gates. | built |
| Turbine Hall 2 > Core Hall 30; the crest 60 > Signal Edge 92; Overlook 60 > Swallow Row 42; the West Rim 86 > Swallow Row 42 | Stair towers in shafts and on the abutments (the Riser, the Crest Stair, the Abutment Stair, the Chimney): people walked, loads did not. | built |

The only graded slope on the map is the Mesa Road (26 m in four legs), which is a road. Nothing else is a ramp.

| Shape today | What it is | Verdict |
|---|---|---|
| The Uplink's berm | A 4 m earth bund between the emitter and the plant: a beam station's safety bank. It breaks Signal Edge's view of the pad (V3). | **Keep.** It gets a turfed, stepped profile and a drain. |
| The Quarry Ramp (one straight cutting at 22 degrees) | Too steep for any truck. It is the quarry's **Skip Incline**: a rail cutting with a winch house at the top and skips on the rails, as the Cliff Lift is on the other wall. | **Keep, re-dress** (rails, a skip, the winch house). Walked, as now. |
| The Mesa Road's switchbacks | A road down 26 m in four legs at about 8 %. | **Keep.** |
| The zipline decks (1-2 m, a ramp behind) | Cableway head platforms. | **Keep,** add the head towers and winch huts. |
| The Red Chute, the Talus Run | A scree chute; the rockfall that cut the haul road. | **Keep.** The Talus Run gets the buried hauler and the road's broken edge at its top. |
| 89 dunes (wedges 16-28 m long, 2.2 m tall, on a grid) | Nothing. | **Go.** About 12 sand tails in the lee of the ribs and the Mirror Field's sand fence replace them. |
| 58 big outcrops on an 80 m grid, 120 `outcrop_*`, 147 `ridge` pieces | Nothing: a grid of rock. | **Go.** The three steps and three ribs replace them (about 2 km of cap-rock ledge in all, drawn on the plan). |
| The mesas' swells (86 to 78, 92 to 82, 82 to 74) | Gentle slopes between the plateau levels. | **Become the steps:** the same height change taken in one 4-8 m ledge, with a road cut or a wash at each break. |
| Six washes as flat gravel strips | Painted ground. | **Become real washes** (terrain cuts). |
| The Sentinels, the Anvil, the hoodoos | Natural rock. | **Keep** (K4). |
| The Spoil Tips (new) | Three cones of tunnel rock, 6-9 m, each 34 x 24 m: the size of what a ropeway bucket line tips in a year. | **New.** They hide the East Mesa from the Spire. |

---

## 11. Gameplay

### 11.1 What stays

The three layers, the gorge's crossings and connectors, the vent clock and every mover, the eight drop-pod zones and
their sides, X1-X4 and their conditions, KILN, the machines' groups, the loot tiers and box counts of MAP.md 9.1 for
every big place, the travel times of MAP.md 5.8 (the route graph's nodes do not move), the TDM/FFA spawns.

### 11.2 What changes

1. **X5 Stack Gallery is added** (`design/systems/FRAME_UPGRADES.md` 7.2: HEAT MANTLE, only while the stacks blow,
   on the dam's downstream face at z 45). It is not in `hollow_sun.ron` yet. In the story it is the stack fitters'
   service pad. It is 374-805 m from every drop-pod zone (the rule is 150 m), `for_side: both`, and the steam hides
   it from N3 and N4.
2. **The mesas stop being sniper ground.** The rim fence and the lip's roll take the gorge away from the mesa's
   interior; six nests replace "anywhere on the rim". Rim-to-ledge shots still exist, from the lip, on the skyline.
3. **Crossing a mesa is a choice between a road and a wash,** not a walk past cover every 18 m. Roads are the lanes
   (L2, L3); washes are the flank.
4. **The Lift Head's winding house hides X2's pad** from the road and from N6. The ride itself stays in view of the
   Anvil (MAP.md's V9), as designed.
5. **The Switchyard moves to Signal Edge.** Signal Edge becomes a real place (the yard, the Hush Queue, the watch
   hut, the Crest Stair's head) instead of an empty lip; its L2 hut loot moves with it.
6. **Ground loot lies where a story put it.** The 82 sparse route points (one every 90 m, there half the time) go;
   the 26 small places hold about 60 spots (containers and ground) with the same odds. Big places keep their counts.
7. **The Fork Gap (J1) reads as a burnt bridge,** and the pickup below it puts a reason to go down the Dry Fork.
8. **The Bone Bar's machines stand in a row** by the gravel hopper; the bar is a little more open and Z5 lands
   behind the row.
9. **The haulers' story needs their mover** (build notes, request 17): two trucks driving a loop that has no way
   out is the Shelf's story.

### 11.3 Spawns and their first minute

| Zone | Lands | First thing it meets | Then |
|---|---|---|---|
| S1 Reservoir West Shore | on the shore's slope | the Shore Picnic (70 m) | the Shore Track to the Uplink or the Boathouse; the slope's break hides the Uplink |
| S2 West Mesa | on the West Road outside the gate | the West Gate in the Notch (90 m) | through the cut (seen) or along the wash to the Wash Camp (hidden) |
| S3 Saddleback | on the Ranch Road | the Ranch Gate (136 m), then the windbreak | the ranch; the Lip Track to N5 |
| S7 Canyon Mouth | on the gravel | Last Warning (56 m) | the lower reach (lane L6) or the Ranch Trail |
| S8 Reservoir East Shore | on the mesa's north edge | the Town Intake or the struck drone (about 105 m) | over the North Rib to the Comms Array, or along the reservoir's rim to Signal Edge |
| S4 Signal Mesa | under the trunk line | the line crew truck (32 m) | along the line through the Fin Line's gap to the village |
| S5 East Badlands | on the Redmesa Road | the stalled convoy (48 m), the East Gate | the road (lane L3, under N6) or the wash south of it |
| S6 South Rim | on the flats | the Powder House (138 m) | the quarry, or the Hoodoo Garden and the Spire |

### 11.4 Extracts in the story

| Extract | What it is | Approach seen from | Stand point hidden by |
|---|---|---|---|
| X1 Uplink | the beam station itself | the West Road and the Mesa Road's top | the bund (from the plant), the compound's buildings, the Mirror Field |
| X2 Cliff Lift | the freight incline's cage, to the Lift Head's pad | N2 (the ride) | the cage's skirt; the winding house (the pad) |
| X3 Overland Tram | the ropeway's cabin | N1 (the platform's edge) | the platform's roof; the Spoil Tips on the ride over the mesa |
| X4 Drain Adit | a maintenance pad in the diversion tunnel | N5 (the apron) | the tunnel (12 m in) |
| X5 Stack Gallery | the stack fitters' service pad | nobody: it opens only in the steam | the steam |

### 11.5 Routes and rotations

The main routes are MAP.md 11's. Read through the story: **the staff's commute** (village > Village Road > Hush
Queue > Crest Stair > crest > Overlook > Mesa Road > Uplink) is the map's spine and its power-and-extract run; **the
haul loop** (portal > Shelf > terminal) is the east side's fast lane with moving cover; **the stone's way** (quarry
> Skip Incline > Floor Track > tailrace) is the south's quiet road into the plant from below; **the drought line**
(Seep Bore > pump > pipeline > reservoir) is the west's covered way north.

---

## 12. Gameplay checked inside the real place

- **Every extract is still reached on foot from every pod zone:** no connector or route node moves. The rim fence is
  8 m back from the lip and has a gap at every connector's head (the Chimney, Z1, the Lift Head).
- **No main route crosses an open zone's middle.** Every route in `hollow_sun.ron` `routes` between a pod zone and a
  place follows a road, a track, a wash or a rib's foot within about 25 m; the build re-lays the 24 mesa routes on
  those lines.
- **The crest fight** gains the service van and the stop-log stack and loses four loose boxes: about the same cover,
  now with owners.
- **The Uplink queue** (MAP.md 7) gains Left Luggage on the gate's approach and the Mirror Field's taller mirrors on
  its south-west; the bund still does the main work.
- **Nests against extracts:** section 11.4. No stand point is seen.
- **Spawn safety:** the closest pair of zones is still S1 and S8 (610 m, the reservoir between). No nest sees a pod
  zone; N6 sees S5's road 110 m east of the gate, and the convoy stands in that slot.
- **Moved for gameplay, in a way a real site might have it:** the hut on the Anvil lost its north-east wall (the
  nest's cone); the winding house stands on the road's axis (it hides the pad); the dust tower's cab has blank north
  and south sides (it cannot watch the wash). These three are the design's gameplay edits.

---

## 13. What to remove, what to keep

**Remove** (all in `hollow_sun.ron` `fill`; about 2450 of the 3486 pieces go or move):

| Pieces today | Count | Why |
|---|---|---|
| `scatter_*`: scrub, boulders, dunes and sheds on a 24 m grid | 1525 | even filler; 41 sheds with no door or owner |
| `wash_w*`, `wash_e*`: flat gravel strips | 253 | become terrain cuts |
| `ridge*`, `outcrop_w*`, `outcrop_e*` | 267 | rock on a grid; replaced by the steps and ribs |
| `cover_*`: crates, barriers, wrecked cars and rock piles every 18 m along the routes | 316 (269 on the mesas, 47 in the gorge) | cover placed to pass a test. In the gorge the boulders stay where a surge or a rockfall would leave them; the crates and barriers go unless they stand at a truck stop or a station |
| `pylon_w*` beyond the Uplink (the line to the Saddleback), `pylon_e*`, both fallen pylons | 88, re-laid | lines to nowhere; the trunk and the spur replace them, all standing |
| `subst_*` at (1080, 930) | 33, moved | becomes the Switchyard on Signal Edge |
| `convoy_*` at (1035-1131, 590-612) | 8, moved | to the East Gate, on the road |
| `plane_*` at (120, 860) | 5, moved | to the strip's west end |
| 82 route ground-loot points | - | loot moves into the small places |

**Keep:** the ground (the gorge, the ledges, the Anvil, the Neck, the slots, the pads, the cut connectors); the dam
and both halls; every mover; the Uplink, the Overlook, Swallow Row, both tram stations, Haul Camp, the terminal, the
Boathouse, the ranch, the village, the Comms Array, the quarry, Lift Pump 2 and its tanks, the Mirror Field (as
taller mirrors), the Tram Tower, the hoodoos, the Ranger Post (as the gate house), the haul trucks, the floor's
boulders and the Bone Bar's machines (re-laid in a row), every loot spot inside a built place.

---

## 14. How to build it with MAP_KIT

HOLLOW SUN's fill is already data in the builder's fields (build notes); the story layout is a replacement of the
mesa part of that data with kit pieces (`design/systems/MAP_KIT.md`), once the kit core lands. The art agent's
current pass on the dam, the halls and the dressing is not touched by it.

**Terrain (the map's own height field; numbers in data, `terrain.rs` `cuts()` already carves connectors):** the
three steps and three ribs (polylines in `make_story_plan.py` `STEPS`, 4-8 m), six washes (`WASHES`, 1.5-2.5 m
deep), the road cuts through Step W, Step E and the Notch (8 m wide), the lip's roll south of the rim fence, the
strip (levelled, 185 x 16 m), the Powder House's bund, the Switchyard's pad. The Spoil Tips can be terrain or pieces
(request 1).

**Explicit placed pieces (one file per zone):** every story object. About 450 pieces.

| Zone file | Pieces (kit ids) |
|---|---|
| `roads.ron` | `road_ribbon` (Paths; `ruts`, `windrow` and a faded `paint` for the abandoned ones), `pole_line` (along_path, `fallen` on the Ranch Track), `lamp_post`, `gate_booth`, `boom_barrier`, `sign_board`, `bridge_deck` (two culvert decks), `jersey_barrier` |
| `power.ron` | `pylon_lattice` + `power_line` (the `hs_mesa_pylons` rule MAP_KIT 4.1 already sketches, twice), `transformer` x6, `fence_chain_link` (the Switchyard's wall as boarded fence), `hut_skid`, `cable_tray` |
| `water.ron` | `pipe_run` (the pipeline, `r` 0.65, on saddles, `valves`), `tank`, `hut_skid` (Town Intake), `drill_rig`*, `tent`, `crates` (core boxes), `fence_chain_link` (Well A) |
| `fences.ron` | `fence_chain_link` (the Plant Fence, `barbed`; gaps as gates), `fence_post_rail` (the rim fence and the ranch, with `fallen`* runs), `sign_board` |
| `west.ron` | `solar_mirror` (a `grid` rule, `missing: 0.05`), `truck` (tank: the water truck, the washing truck), `plane_light`*, `windsock`*, `shed` (the strip shade as an open roof), `drum_group`, `luggage`*, `tent` (`tarp`*), `fire_small`, `frame_wreck`*, `marker_stakes`*, `tree_snag` (the windbreak), `wind_pump`*, `car` (the pickups) |
| `east.ron` | `car` x12 (the Hush Queue, the village), `truck` x5 (the convoy, the line crew's bucket truck with `boom`*), `truck` kind `bus`*, `bus_shelter`, `cable_reel`, `cones`, `flatrack`, `spoil_heap`* x3, `cargo_pod` (the fallen bucket), `gallery` + `site_cabin` (the dust tower, or `watchtower`*), `building_shell` (the winding house), `drone_wreck`*, `boulder` |
| `floor.ron` | `site_cabin` (the gauging hut), `cable_sag` + `lashing_cage` (the gauge car), `boat_hull`, `log_fallen`, `scrap_heap` (muck cars until a piece exists), `floodlight` with `horn`* (the vent horn masts), `sign_board`, `conveyor` (the Skip Incline's rails and the Bone Bar's screen) |
| `cableways.ron` | `cableway_head`* x5 (or `mast_lattice` + `shed`) |

A `cluster` rule suits each small place (a centre and a ring), then every piece is pinned: a small place is
authored, not rolled.

**Scatter rules, for natural ground detail only:** `boulder` (cap-rock blocks) with `falloff: Path` along the foot
of each step and rib; `bush` along each wash's banks with `falloff: Path` (no collision); `stones` in the washes'
beds; `dune` tails only inside areas drawn in the lee of the ribs; `ground_patch` for sand drifted against fences.
`cover_within_m` is not used.

**Tests to change** (in the build, not here): `no main route open over 25 m` becomes "no route leg is more than
150 m from a place, outside the declared lanes and open zones"; add "no nest's cone holds more than two big places",
"no nest sees an extract's stand point", "nothing man-made stands more than 25 m from a road, track, fence, pipe or
power line", "every small place keeps the spacing table", "from 8 m behind the rim fence the far ledge and the floor
are hidden", and FRAME_UPGRADES' checks for X5.

### Kit pieces the kit does not plan yet (the user approves each)

Not added to `design/maps/KIT_REQUESTS.md` by this design task; listed for the build agent to file. Where RIMEWELL's
pass asks for the same piece, the two requests should be batched.

| # | Proposed id | Kind | What | Fallback meanwhile |
|---|---|---|---|---|
| 1 | `spoil_heap` | piece, or a `kind: rock` setting on `dune` | A cone or ridge of broken rock with a lighter tip (`h`, `tip`). Collides; walkable flanks. | `dune` |
| 2 | `frame_wreck` | piece (RIMEWELL asks too) | A dead frame, sitting or lying. No collision. | none |
| 3 | `drone_wreck` | piece (RIMEWELL asks too) | A crashed LOOKOUT; here with a `scorch_ring` setting. | `scrap_heap` |
| 4 | `windsock` | piece (RIMEWELL asks too) | A pole and sock, turned to the map's wind. | `flag_line` |
| 5 | `watchtower` | piece (RIMEWELL asks too) | A braced steel tower with a small cab; here `h` 9 and `blind_sides`. | `gallery` + `site_cabin` |
| 6 | `fallen` | setting on `fence_post_rail` and `pole_line` (RIMEWELL asks for it on `fence_chain_link`) | A run laid flat or leaning. | none (a gap) |
| 7 | `plane_light` | piece (a small prop plane; `wrecked`, `gear_folded`) | RIMEWELL's ski plane is a set piece; this is a small shared one. | today's five `plane_*` boxes |
| 8 | `luggage` | piece | Suitcases and bags in a row or a heap (`count`, `spill`). Low, no collision above 0.6 m. OPALINE would use it. | `crates` |
| 9 | `drill_rig` | piece | A truck-mounted bore rig with its mast up. | `compressor` + `mast_lattice` |
| 10 | `wind_pump` | piece | A farm wind pump on a lattice tower (`vane`: whole, gone). | `mast_lattice` |
| 11 | `cableway_head` | piece | A timber or steel A-frame with a sheave and a winch hut (`style`, `buckets`). | `mast_lattice` + `shed` |
| 12 | `marker_stakes` | piece (Path) | Stakes in a row with a cap (`cap`: hard_hat, flag, none). | `flag_line` |
| 13 | `tarp` | setting on `tent` | A tarp strung between two anchors, open sides. | `tent` (`open`) |
| 14 | `bus`, `boom` | settings on `truck` (`kind: bus`; a raised bucket boom) | The shuttle bus, the tour bus, the line crew's truck. | `truck` kind box |
| 15 | `horn` | setting on `floodlight` | A horn cluster in place of lamp heads: the vent horn mast. | `floodlight` |
| 16 | `muck_car` | piece | A narrow-gauge tipping skip, upright or on its side. | `skip` |

A map-wide **wind** value in the map's header (RIMEWELL's tool request) is wanted here too, for the sand tails, the
windsock and the dust front's direction.

---

## 15. Open questions for the user

Each with a recommendation.

1. **Approve the story layout as drawn?** *Recommended: yes; build the terrain (steps, ribs, washes) and the roads
   first, then the two road ends (the West Gate to the Uplink, the East Gate to Signal Edge), then the small places.*
2. **The rim fence and the lip's roll,** so the mesas no longer look into the gorge except from the lip and the
   nests. It ends MAP.md's "mesa tops are sniper ground". *Recommended: yes; it is this map's answer to "you don't
   want everyone to have visibility on everything".*
3. **Six nests, one of them a dust tower at the East Gate (K3).** *Recommended: yes to the tower (it is your
   "watch tower", with a weather story). If six is one too many, drop N6 and keep the gate as a booth and a boom.*
4. **Move the substation to Signal Edge as the Switchyard,** and re-lay both pylon lines (the trunk east to
   Redmesa, the spur over the crest to the Uplink; no fallen pylons). *Recommended: yes.*
5. **Weather: DUST HAZE (220 m on the mesas) and DUST FRONT (80 m on the mesas, the gorge stays clear), with frames
   sent only to 450 m in clear weather.** *Recommended: the 450 m now (one number); the two dust phases when
   RIMEWELL's weather hookup is built, sharing its code.*
6. **The Tip Squat: do Unlinked live there?** A group of two or three rogue frames on the East Mesa, in some raids,
   would be the mesas' first ground enemies (MAP.md 8.3 keeps the mesas free of machines). *Recommended: the squat
   as a place now, empty; its tenants at 30 % once Unlinked bots exist.*
7. **Swallow Row as four homes and five stores and workshops** (K1), so a village on a ledge reads as a works camp
   that people stayed in. *Recommended: yes; it is dressing, not layout.*
8. **New names:** the **Sunder Works** (the power board that built and ran the plant), the **Dust Strip**, the
   **Hush Queue**, **Left Luggage**, the **Talus Run's** date (131), the **Spoil Tips**. *Recommended: accept; they
   would go into `CANON.md` 7 as proposed.*
9. **The Dust Strip:** a 185 m dirt strip north of the Uplink is the longest lane on the West Mesa and the plane's
   reason. *Recommended: yes. The alternative is to drop the plane.*
10. **X5 Stack Gallery** is in FRAME_UPGRADES but not in the map's data. *Recommended: add it with the story
    layout's build, with the HEAT MANTLE check.*
11. **The Quarry Ramp as a Skip Incline** (rails and a winch house on the 22 degree cutting), and later **a skip you
    can ride:** a slow, called, open stone skip, the Cliff Lift's little brother, on the lift's code. *Recommended:
    the re-dress now (no terrain change, still walked); the rideable skip after the haul trucks' mover, since the
    south has no ride today.*
12. **Per-map rules** (DIRECTION_LOG 70): this map's spacing is 60-100 m in the gorge and 120-180 m along plateau
    roads, with flats left open to 200 m; views are held to 225 m on the ground and 310 m from a nest; nests may see
    an extract's approach but never its stand point. *Recommended: accept as HOLLOW SUN's own; the reasons are in
    sections 3 and 4.*

**Answered 2026-12-09 (DIRECTION_LOG 72).** The kit requests wait for pictures.
