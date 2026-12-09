# The orbital tether base: SKYFOOT

(The user's decision, DIRECTION_LOG 58: the map is called SKYFOOT. The internal id stays `plumb_line` for now.)

**Status: a proposal.** Nothing here is decided or in `art/DIRECTION_LOG.md`. The user said "i like the space idea";
this is that idea worked out as an extraction map, with its parts of the campaign and the enemies proposed for the
agents writing `design/systems/CAMPAIGN.md` and `design/systems/ENEMIES.md` to reconcile.

| File | What it is |
|---|---|
| `MAP.md` | This document. |
| `plan.svg`, `plan.png` | The top-down plan: zones, POIs, routes, movers, switches, extracts, spawns, enemies, the boss's ground, the timetable. |
| `section.svg`, `section.png` | The side section A-A' (marked on the plan) with the vertical layers and the climber's ride. |
| `CONCEPT_PROMPTS.md` | Five Krea2 prompts for concept art (not rendered). |
| `src/make_plan.py` | Draws both figures and renders the PNGs (`python make_plan.py`). Its coordinates are this document's. |

![plan](plan.png)

## 1. The pitch

The foot of a space elevator. A pale ribbon, the **Line**, rises out of a round concrete anchor on a dry equatorial
plateau and runs straight up until it is a hairline in the deep blue overhead. Around the anchor lie the machinery that
holds it (the tension hall and its counterweights), the yards that fed it cargo, the tower that ran its timetable, the
power plant whose lamps powered its cars, and the worker town below the plateau's rim, which a fallen ribbon cut in two.

The Line still runs. Every ten minutes a climber car comes down out of the sky, docks, waits, and goes back up. **Riding
it out is the map's big extract**: a whole squad and everything they carry, lifted out under fire, in full view of
everyone on the map. Everything else on the map runs on the same clock, so the whole base breathes in ten-minute cycles
that every player learns to read.

**The five ideas that make it:**

1. **The climber ride.** A moving, timed, defended extract. Board while the car is docked; then 50 seconds of climbing
   under fire from the ground, with two freight pods on board that can only be searched on the way up.
2. **One timetable for the whole map.** The car's descent, the counterweights, the freight shuttle, the boss and the
   platform sentries all key off the next departure. Departure boards all over the map show the minutes left (a
   clock, not an ammo count). Players learn the rhythm and play around it.
3. **The fallen ribbon.** A 470 m composite ribbon, 4 m wide, lies draped across the worker town: a road over the
   rooftops, ramps into the streets, and a long downhill slide off the anchor's platform.
4. **The Lamp House switch.** Powering the plant opens a second extract and makes the next ride faster, but it also
   lights a beam that tells the whole map someone is about to ride.
5. **The Dispatcher.** A boss who keeps the timetable: he walks to the platform before every departure, so the big
   extract is also where he is.

## 2. The lore hook

The big planet sits at about 2060-level technology (`design/LORE.md`). The Line is its own megaproject, and the
reason beam stations exist on this planet at all.

- **The Ascent Authority** built the Line on the equator, on the Tamber Plateau, where the air is thin and dry. A seed
  ribbon was lowered from the counterweight station in orbit (the **Crown**), then thickened with reinforcing ribbons
  laid up beside it. Climber cars ran freight to a waystation above the weather, and on to the Crown.
- **Climbers were powered by light.** They carry no fuel. The **Lamp House** beamed power to a receiver panel under each
  car, and tracking dishes held a lock on every car all the way to orbit. That is the planet's best uplink hardware:
  it was built to put power and data onto something hundreds of kilometres up and moving.
- **Why the frames have beam stations here (the hook).** When the frames' ship came, its engineers learned planet-side
  beam extraction on the Authority's tracking gear. The first beam stations on this planet were built from Authority
  hardware, much of it taken from this site. Every extract on every map of the big planet descends from the Line. The
  tether base is where off-world receivers come from.
- **What happened: the Parting.** In a dust storm, one reinforcing ribbon (Ribbon 4) parted at a splice about 3 km up.
  Its lower length came down in a long fold across the worker town of **Spindle**, and **Car Six**, which was riding
  it, came down with it. The Authority evacuated the town, cut the rest of Ribbon 4 loose and put the Line into
  **keep-alive**: the automation runs empty cars on the timetable to keep the tension machinery working and the
  ribbon inspected, because a ribbon that sits still creeps, and a slack ribbon falls.
- **Who is still here.** The Authority's maintenance and security machines never stood down. They guard Authority
  property against everyone, frames included. Their chief is the Dispatcher, the unit that runs the timetable.
- **Why riding out works.** Near the ground, the plateau's dust layer spoils a beam lock. Above about 400 m the car is
  clear of it, and the car's own tracking transponder gives the ship a lock on everyone aboard, with all their gear:
  the biggest beam on the planet. This fits the lore's open proposal that "bigger stations could beam out more (a
  vehicle, a squad)".
- **For the campaign (a proposal).** The Line is the only place on any map that physically connects the surface to
  orbit. The Crown has been silent since the Parting, and the machines' orders may come from it. Riding the Line all
  the way up is the natural finale (section 11). `CAMPAIGN.md` chapter 7 (second pass, 2026-12-07) makes it the
  finale and keeps this doc's names (the Line, the Crown, the Dispatcher as the raid boss); `CANON.md` holds them.

## 3. Names

Original names, proposed. The folder id stays `tether_base` until the user picks one.

| Name | Why |
|---|---|
| **PLUMB LINE** (favoured) | A tether is a plumb line hung from orbit. It echoes SHARD/LINE, and the locals call the tether "the Line". |
| **SKYFOOT** | The foot of the sky. Short and visual. |
| **SPINDLE STATION** | After the worker town; a spindle winds a thread, and the anchor winds the ribbon. |

Names inside the map: the Line (the tether), the Crown (the orbital counterweight station), the Ascent Authority, the
Tamber Plateau, Spindle (the town), Ribbon 4, Car Six, the Lamp House, the Dispatcher.

## 4. Size and frame

- **Body:** the big planet (the 2060s planet of Landfall Valley and Old Haven), at its equator. A new card in `maps.ron`
  with `body: "planet"`.
- **Design frame:** x east, y north, z up, metres, origin at the south-west corner, as Landfall Valley and Harbour
  Front. Bevy = (x, z, -y).
- **Bounds:** x 0-1000, y 0-880 (0.88 km²). The playable ground inside the boundary is about 0.80 km²: the cooling
  reservoir is the north edge and a 14 m strip on the other sides is fence and scenery.
- **Against Landfall Valley** (1300 × 1100 m, 1.43 km²): about 56 % of its playable area. A medium extraction map for 8
  to 12 frames plus AI. At a 7 m/s sprint, east to west takes 2.4 minutes, north to south 2.1, corner to corner 3.2.
  Drop zones are 340-560 m from the anchor (50-80 s of sprinting).
- **Heights:** two ground levels. The **plateau** is the datum (z 0). The **lower terrace** in the south-west, where
  Spindle and the Drop are, is at z -14, below a 14 m escarpment, **the Rim**. Walkable space runs from -14 (Spindle's
  streets) to +36 (the tower's roof). The ceiling clip is at +60 everywhere except a 20 m column over the climber's
  shaft, which is open to the lock altitude, +400. Kill height -40.

| Level | z (m) |
|---|---|
| Spindle's streets, the Drop | -14 |
| The Cut (the freight cutting) | -8 |
| Tension Hall floor, the Spool Room vault | -6 |
| Plateau: yards, plant, camp, skirt | 0 |
| Weather bluff top | +10 |
| Anchor terrace / platform | +8 / +12 |
| Lamp House disc / turbine hall roof | +16 / +20 |
| Pod Works crane bridge | +22 |
| Collar gallery | +24 |
| Dispatch Tower ops deck / roof | +30 / +36 |
| Ceiling clip (not over the shaft) | +60 |
| Climber lock altitude | +400 |

## 5. The timetable: the map's heartbeat

Everything that moves on the map keys off the climber's departures. A raid is 35 minutes, and the car departs at
**10:00, 20:00 and 30:00**, so each raid has three rides. One cycle is 600 s; T is the departure:

| When | What happens |
|---|---|
| T-210 | The freight shuttle leaves the Pod Works for the anchor. |
| T-180 | The car appears, high on the Line, coming down (seen from everywhere). |
| T-150 | Ribbon crawlers (if they spawn this cycle) start down the Line from +300. The shuttle reaches the anchor's spur. |
| T-120 | The Dispatcher (if he spawned) walks to the platform. |
| T-90 | The car docks. The counterweight sledges run up (to T-60). The slack lever can be pulled (to T-10). |
| T-75 | The boarding gates open. The platform sentries wake. |
| T-60 | The shuttle leaves the spur for its loop home. |
| T-5 | The gates close. Anyone on the car stays on it. |
| **T** | **Departure.** The sledges run down (to T+40). |
| T+8 | The car's deck passes the collar gallery (+24): the last chance to leap aboard. |
| T+32 | Lock, if the Lamp House is powered (express). |
| **T+50** | **Lock** at +400: the beam fires and everyone aboard extracts. The sentries sleep again. |
| T+60 | The Dispatcher walks back to his tower. |
| T+90 | The shuttle is home; its pods can be looted during its layover. |

Departure boards stand on the platform, in the tower, the plaza, the tension hall, the yards' transfer shed and
Spindle's market square: a big flip-panel clock with the minutes and seconds to the next departure, and a lamp that
shows DOCKED or EXPRESS. Exact time is fine: the hard rule is about ammo, not clocks.

## 6. Zones and points of interest

Loot tiers run L1 (low) to L4, plus L5 for the one vault, as on Landfall Valley. Box counts are in section 10.

### 6.1 The Anchor (L4; vault L5): the heart and the climber extract

- **Where:** a round block centred at (500, 470), radius 70 m.
- **What it is, in layers:**
  - **The skirt** (0 to +8): a ring building with four tunnel portals (north to the Tension Hall, east the shuttle spur,
    south the Processional, west to the tower stair), an inner ring corridor, two freight lifts (M5), the Authority's
    dispatch office (L4) and the stair down to the Spool Room vault (I4).
  - **The terrace** (+8): an outer ring under the platform's edge with four winch drums (Ø 8 m, 6 m tall), reached by
    four spiral ramps. A jet of 4 m from the terrace puts anyone, Heavy included, on the platform.
  - **The platform** (+12): a 104 m disc. The cradle (Ø 20 m) in the middle is where the car docks, behind four
    boarding gates. Low cover: cable trays (0.9 m), pod cradles, two control kiosks, bollards. The four sentries
    stand on the winch drums.
  - **The collar** (+12 to +60): an open lattice tower round the climber's shaft (shaft Ø 20 m, lattice 30 m across).
    A ring gallery at **+24**, inside the lattice, is reached by two stairs from the platform. Above +60 it is scenery.
  - **The Spool Room** (-6): a vault under the cradle with the spare ribbon spool, a drum 14 m across.
- **Sightlines:** the platform is seen from the tower's ops deck (150 m), the Visitor Centre roof down the Processional
  (140 m), the yard gantry (180 m), the Lamp House (420 m) and the collar gallery above it. Nobody holds it unseen.
- **Cover:** waist-high on the platform; hard cover only at the kiosks, the drums and the collar's legs. The skirt is
  close quarters.
- **Verticality:** five levels in one place: vault, skirt, terrace, platform, gallery, plus the car itself.
- **Routes in and out:** the four tunnels, the four spiral ramps, the two lifts (M5), the skybridge from the tower
  (+12), ziplines Z1 (in, from the tower) and Z3 (out, to the yards), and the fallen ribbon (out, the ribbon run).

### 6.2 The Tension Hall (L3): the counterweights

- **Where:** a sunken hall north of the anchor, x 472-528, y 545-702, floor at -6, flat roof at +4, and the Tension
  Bay at its north end (two giant concrete deadmen the cables run round).
- **What it is:** four **counterweight sledges** (12 × 8 m, 5 m tall) on rails along the hall, joined to the anchor by
  bundles of cable. They run 18 m north and back twice a cycle (M2), so the cover in the hall changes. Steel side
  galleries at -2 run the length of both walls. The control booth in the Tension Bay holds the **slack lever** (I2).
- **Sightlines:** 155 m down the hall's length, broken by the sledges; short across it.
- **Cover:** the sledges (hard, 5 m), cable bundles (crouch), the galleries' rails.
- **Verticality:** floor, galleries, sledge tops (-1), the roof (+4) with skylight strips that can be shot out and
  dropped through.
- **Routes:** the anchor's north tunnel, ramps down at the Tension Bay, six roof hatches with stairs, side doors on the
  galleries. It is the covered way from the north (D3, the power plant) to the anchor.

### 6.3 The Dispatch Tower (L4): the boss's home and the overwatch

- **Where:** (330, 540), 30 × 30 m, west of the anchor.
- **What it is:** floors at 0, 6, 12 (the skybridge door), 18 (the ropeway's top station), 24 (offices), the **ops
  deck at +30** (a glass ring with the dispatch console, I3, and the master departure board) and a roof at +36 with
  the mast. A central stair core plus an open steel fire stair outside (the harbour kit's kind).
- **Sightlines:** the ops deck sees the platform (150 m), the crew camp and the Processional. It is seen from the
  weather mast (300 m) and the collar gallery (190 m): strong, but not safe.
- **Cover:** solid core, glass all round the ops deck (it breaks).
- **Verticality:** seven levels; the skybridge (+12, 100 m long, glass sides) and the ropeway land on it.
- **Routes:** ground doors, the skybridge, the ropeway (M4), zipline Z1 down to the platform.

### 6.4 The Marshalling Yards (L2; transfer shed L3)

- **Where:** x 655-965, y 320-605, east of the anchor.
- **What it is:** six tracks east-west with flat wagons, stacks of hexagonal cargo pods one to three high (2.6 m a
  pod), a walkable signal gantry over the tracks (+10), and the transfer shed (50 × 35 m, two floors, open sides)
  where the shuttle stops on its way home. The shuttle's loop runs round the yards.
- **Sightlines:** long east-west lines along the tracks (up to 260 m) and the north-south lead (260 m), broken by pod
  stacks and the shuttle.
- **Cover:** pods (hard), wagons (hard: their collision runs down to the rails, so nobody shoots or crawls under
  them), the shed.
- **Verticality:** pod stacks, the gantry (J4: three-high stack at 7.8 to the gantry at +10, 4 m across, everyone).
- **Routes:** open on all sides; Z3 from the platform lands on the gantry.

### 6.5 The Pod Works (L3): the assembly hangar

- **Where:** hangar x 690-870, y 150-270 (180 × 120 m), roof at +28 (not walkable).
- **What it is:** where cars and pods were built. A **half-built climber car on stands** fills the middle: a two-storey
  cage to climb through. Side galleries at +10, offices in the north-east corner, and a **bridge crane** (M6) on
  rails at +22 that carries a car section between three bays. Its bridge is walkable, by the stair tower in the
  north-east corner. The shuttle's dock is inside the west end, where the rail comes in from the Cut.
- **Sightlines:** a big indoor volume: 180 m long, but the car on its stands and the hanging section break it.
- **Cover:** pod jigs, crates, the car's cage, the hanging section (which moves).
- **Verticality:** floor, galleries (+10), crane bridge (+22). From the bridge, a long view down onto the floor.
- **Routes:** three hangar doors (north, west to the rail dock, south), office doors, and the shuttle out through the
  Cut.

### 6.6 The Power Plant and the Lamp House (L3)

- **Where:** x 660-925, y 618-805, north-east, on the reservoir's shore.
- **What it is:** the turbine hall (100 × 60 m, roof +20, walkable by an outside stair), the switch house with the
  **lamp power switch** (I1), a fenced transformer yard (the kit's substation kiosks), two cooling stacks (scenery,
  45 m) and the **Lamp House**: a raised disc at +16 (Ø 44 m) with the emitter, a great lens dome facing the sky. When
  powered, it opens extract X2 on the disc, and during each ascent it throws a slanting teal beam to the car's belly.
- **Sightlines:** the disc and the turbine roof see the yards' north end and, at 420 m, the platform.
- **Cover:** machinery, pipe racks, transformers.
- **Routes:** gates on the south road, the shore path from D3/D4, zipline Z4 from the turbine roof to the disc.

### 6.7 Spindle, the worker town (L1-L2; clinic L3)

- **Where:** the lower terrace, x 170-445, y 110-370, at z -14.
- **What it is:** the Authority's town of 2060s prefab blocks, two to four storeys, with outside gallery walkways and
  solar awnings: a market square with the ropeway's bottom station, a school, the **clinic** (three floors, its roof
  dish is extract X5), a hostel, a bus depot, small shops. The fallen ribbon crosses it diagonally: it lies across
  rooftops (a bridge from roof to roof), sags into streets (ramps), and has crushed a row of houses open.
- **Sightlines:** short: 8-12 m streets, 3 m alleys. The rim above looks down into its north edge.
- **Cover:** buildings with interiors, parked 2060s vans, market stalls, bus shelters.
- **Verticality:** roofs from -7 to -1.5 m, galleries, the ribbon over them.
- **Routes up to the plateau:** three rim stairs, the switchback road to the Visitor Centre, the ropeway (M4), zipline
  Z5 (uphill), jet hops J1 and J3 from the tallest blocks to the rim, and the ribbon's chute.

### 6.8 The Drop (L3): Car Six

- **Where:** a crater at (95, 108) in the south-west corner of the lower terrace.
- **What it is:** Car Six on its side, a crushed two-storey cage that can be entered, with the end of Ribbon 4 coiled
  round it in folds 4 m tall (walls of ribbon: good cover) and burst cargo pods. Inside is the **CAR RECORDER** (one
  a raid).
- **Routes:** along the ribbon from Spindle, the lower terrace's west edge, D8.

### 6.9 The Visitor Centre (L2) and the Processional (L1)

- **Visitor Centre:** x 482-590, y 222-298, on the rim. Two floors and a roof at +12; an atrium with a scale model of
  the Line (a tall rod through the floors), a mock-up climber cabin, a gift shop, and a viewing terrace (+6) that
  looks down on Spindle and up the Processional. Z2 runs from its roof down into Spindle.
- **The Processional:** a 100 m avenue (x 482-530) from the Visitor Centre to the anchor's south portal: banner masts,
  planters, benches, and the **First Splice**, a sculpture of a ribbon knot, as the one big piece of cover halfway.
  Crossing it is the most exposed walk on the map.

### 6.10 The Crew Camp (L1)

- **Where:** x 150-290, y 560-700, west of the tower.
- **What it is:** rows of site cabins (the kit's `site_cabin`) and dormitory blocks, a canteen, wash-houses and a
  water tower (+12). Low and flat, lots of lockers: the place to find rigs and backpacks.

### 6.11 The Weather Station (L2) and the balloon uplink

- **Where:** a bluff in the north-west, top at +10, centre (130, 780).
- **What it is:** the launch-weather station: a 50 m lattice mast with a deck at +20 (a caged stair inside the
  lattice), a radar dome, wind socks, and the **balloon shed**: a tethered balloon with a relay dish (extract X4).
- **Sightlines:** the mast deck is the map's long perch: the tower at 300 m, the crew camp, the Tension Bay. It is
  open on all sides, and gusts hit it (section 7.5).
- **Routes:** a road up the bluff's east side, a footpath from D2, Z6 down to the crew camp.

### 6.12 The Cut and the Freight Gate

- **The Cut:** the freight line's cutting, x 615-645, at -8, from the south edge up to the yards. It is the shuttle's
  road and a covered way north-south; anyone in it when the shuttle comes is pushed along (section 8, M3).
- **The Freight Gate:** the south-east corner, where the freight road leaves through the perimeter fence: a gate booth,
  boom barriers and a signalling relay mast with a dish (extract X3).

## 7. Movement routes

### 7.1 The limits, from `movement.ron`

A small simulation of jump plus jet from a sprint (gravity 19, jump 6.16 m/s, kick 3 m/s, thrust 32, climb cap 6, the
fade bands, fuel 1.6 s, with `armor.ron`'s move and fuel factors) reproduces `max_rise_m` exactly (5.64 / 5.23 / 4.63)
and gives these reaches:

| Landing height vs take-off | Light | Medium | Heavy |
|---|---|---|---|
| +3 m | 11.4 m | 9.9 m | 8.1 m |
| +2 m | 12.2 m | 10.6 m | 8.7 m |
| 0 | 13.3 m | 11.6 m | 9.8 m |
| -4 m | 15.1 m | 13.2 m | 11.4 m |
| -8 m | 16.5 m | 14.5 m | 12.6 m |

**This map's rules:** a hop meant for everyone rises at most 4 m and spans at most 7 m (6 m when it rises over 2 m);
anything bigger is marked as a Light or Medium route. A sprint slide covers about 11.6 m on the flat and keeps its
speed on any slope over 8° (`slide.downhill_min_deg`), up to 13 m/s. Ziplines ride at 8-13 m/s (11 flat). Mantles
reach 2.2 m. Falls are free to 7 m, then 12 leg HP a metre.

### 7.2 Ziplines

| Line | From → to | Length, drop | Ride | Why |
|---|---|---|---|---|
| Z1 | Tower ops deck (+30) → platform's west edge (+12) | 106 m, 18 m down | about 9 s | The fast way from the tower onto the platform before a departure. Seen from everywhere. |
| Z2 | Visitor Centre roof (+12) → a Spindle hostel roof (-4) | 97 m, 16 m down | about 8 s | Off the rim into town. |
| Z3 | Platform's east edge (+12) → yard signal gantry (+10) | 113 m, nearly flat | about 10 s | Out of the anchor to the east. |
| Z4 | Turbine hall roof (+20) → Lamp House disc (+16) | 62 m | about 6 s | Onto the X2 disc without the stairs. |
| Z5 | Spindle's east street (-14) → the Departure Plaza (0) | 68 m, 14 m **up** | about 9 s at 8 m/s | The fast way up the rim. Uphill, slow and exposed. |
| Z6 | Weather mast deck (+20) → crew camp water tower (+12) | 118 m | about 11 s | Off the long perch. |

### 7.3 Jet hops and slides

| Route | What | Numbers | Who |
|---|---|---|---|
| J1 | A four-storey Spindle block's roof (-1.5) → the rim (0) below the Visitor Centre | 7 m across, 1.5 m up | everyone (Heavy reaches 9.0 m) |
| J2 | **The collar leap**: from the gallery (+24) down onto the departing car's deck | 2 m across; the deck passes the gallery at T+8, about 4 m below it at T+5 | everyone, a 6 s window |
| J3 | A Spindle block's roof (-1.5) → the rim by the ropeway's middle pylon | 6 m across, 1.5 m up | everyone |
| J4 | A three-high pod stack (7.8) → the yard signal gantry (+10) | 4 m across, 2.2 m up | everyone |
| — | Anchor terrace (+8) → platform (+12) | 2 m across, 4 m up | everyone (Heavy peaks at 4.6) |
| — | Platform (+12) → the car's deck just after departure | the deck rises 12 m in the first 8 s, slowly at first (+3.8 m at T+3) | at T+0-3 a jet still lands on it (5.6 m rise, Light; Heavy to T+2) |
| SL1 | **The ribbon run**: down the fallen ribbon from the platform's rim (+12) to the plateau's rim (0, 45 m at about 15°), then the chute over the rim (14 m in 30 m, about 25°) onto Spindle's roofs | about 90 m of slide | everyone; up to 13 m/s |
| — | The Processional's steps from the Visitor Centre terrace (+6) to the plaza | 30 m at about 11° | everyone |

### 7.4 Things that carry players

Riding a moving brush already works: Harbour Yard's crane carries players (`CollisionWorld::carry`). This map uses it
for the climber (up to about 14 m/s vertically, 25 m/s on an express ride), the freight shuttle (8 m/s), the ropeway cabins (5.3 m/s), the two
freight lifts and the counterweight sledges. Every mover pushes and never kills, as Harbour Front's trucks: a player
in its way is moved out to the open side.

### 7.5 New: gusts (the launch weather)

The plateau is windy, and its weather is why the Line had a weather station. **Gusts** are new, small and
deterministic: a wind field from the match tick and the raid seed. Every 40-70 s a gust blows for 2 s from the east;
any frame standing **above +20** (the mast deck, the tower roof, the ops deck's balcony, the crane bridge, the collar
gallery, the car above +20) is pushed 1.5 m/s downwind, and a frame in the air jetting anywhere drifts 3 m/s. Wind
socks, streamers and dust devils show it coming one second ahead. It is a nudge, never a throw off a ledge: every
high walkway has a rail. It needs a new term in the movement code (an external velocity from a data-driven field).

**Optional:** updraft grilles on the turbine hall's roof: jetting over one adds lift, so a jet reaches the stacks'
service ring at +30. Skip it if it complicates movement.

## 8. Moving and interactable objectives

All of these run like Harbour Yard's crane: the pose is a pure function of the match tick, computed on the host and on
every client, with nothing sent. The switches are the one addition: a switch's state is host-authoritative and
replicated as a tiny event (which switch, the new state, the tick it changed). The movers are then a pure function of
**the tick and the switch log**, and a late joiner gets the log in its welcome message. All collision is axis-aligned
boxes, as today: nothing here rotates.

### Movers

| | Mover | Trigger, timing, cycle | What it changes for play | How it runs |
|---|---|---|---|---|
| **M1** | **The climber car** | The timetable: descends T-180 to T-90, docked T-90 to T, ascends T to T+50 (lock), climbs out of sight, then returns empty. Period 600 s. | The big extract (section 9). A 16 × 16 m two-deck cage: open sides with 1.1 m panels, a 4 × 4 m drive block in the middle (hard cover), roof at +4.5 reached by an inside stair. Its floor is solid: nobody shoots riders from straight below. | About 20 AABB brushes moved in z only. Keyframed height with a monotone ease from RON. The ceiling clip has a hole over the shaft. Carry tested at the peak vertical speed. |
| **M2** | **Counterweight sledges** | Run 18 m north over T-90 to T-60 (the car docks), and back south over T to T+40 (it leaves). | The Tension Hall's cover moves twice a cycle; the lanes between sledges open and close. Players on a sledge ride it. | Four AABB blocks moved in y. |
| **M3** | **The freight shuttle** | Leaves the Pod Works at T-210, runs up the Cut to the anchor's spur (T-150 to T-60), reverses out, loops round the yards with a 20 s stop at the transfer shed, home at T+90, lies over until the next T-210. 8 m/s, 4 m/s through curves, 2 s eases, horn and beacon 2 s before it moves. | A moving wall across the Cut and the yards; a fast, exposed ride across the map on its roof; and four **CARGO PODs** on its wagons that can only be opened while it is stopped. One of them may be the **priority pod** (I3). | A locomotive and four wagons (each 16 m, cab 4.2 m, pods to 4.2 m) as AABB boxes along a polyline route; arc-length from the tick. A test checks that no tick puts it inside anything solid. |
| **M4** | **The Skyline ropeway** | Two cabins on a jig-back loop between Spindle's market square (-10, the station floor) and the tower's +18 deck, 319 m. Period 150 s: 15 s dwell at each end, 60 s each way. The cabins pass at mid-span. | A vertical shortcut across the rim, and a moving perch: riders see the whole west side and are seen by it. Cabin glass breaks. | Each cabin (4 × 2.6 × 2.6 m: a floor, waist panels, a roof) moves along a sagging cable (a parabola, 9 m of sag). |
| **M5** | **Freight lifts** | Two 8 × 6 m platforms in the anchor's skirt, 0 to +12: 8 s up, 12 s at the top, 8 s down, 12 s at the bottom. Period 40 s; the two lifts half a cycle apart. | The quick, predictable way onto the platform: an ambush spot at both ends. | One AABB each, moved in z. |
| **M6** | **The Pod Works crane** | Its bridge (on rails at +22) carries a 12 m car section between three bays: 90 s at each, 10 s to travel. Period 300 s. | The hangar's middle cover moves; anyone on the bridge rides it east-west. | The bridge and the hung section as AABBs, as Harbour Yard's gantry. |
| **M7** | **The weather** | Dust fronts from the east every 7-9 minutes (seeded), 75 s each; gusts every 40-70 s (section 7.5). | During a front, the fog's end drops from about 1,100 m to 140 m: long sightlines close, and runners cross open ground. The car's lamps and the Lamp House beam still show through. | A function of tick and seed: fog parameters and the wind field. Nothing sent. |

### Switches (interactables)

| | Switch | Where | Use | Effect |
|---|---|---|---|---|
| **I1** | **Lamp power** | Power Plant switch house (705, 660) | Hold F for 4 s. Once on, it can be switched off again (hold 4 s) after a 60 s cooldown. | Opens extract **X2**. Makes every later ascent run **express** (lock at T+32 instead of T+50) while it is on at departure. Wakes the Lamp House sentries. During each powered ascent a teal beam slants from the Lamp House to the car: the whole map knows. |
| **I2** | **The slack lever** | Tension Bay control booth (485, 690) | Hold F for 3 s, once a cycle, only while the car is docked (T-90 to T-10). | **Delays the departure by 45 s.** A klaxon sounds round the anchor and the departure boards turn amber. The Dispatcher heads for the hall. Use it to keep riders on the platform longer, or to buy your own squad time to reach it. |
| **I3** | **Dispatch console** | Tower ops deck (300, 530) | Hold F for 6 s, once a cycle; pick one of two. | **MANIFEST**: marks on every user's map which shuttle wagon carries this cycle's priority pod. **STAND DOWN**: the platform sentries stay asleep for the next boarding window. In a raid without the Dispatcher, a third option, **RELEASE STORES** (hold 20 s, wakes the tower's drones), opens the Spool Room once. |
| **I4** | **Spool Room door** | The vault stair under the cradle (520, 455) | F, once unlocked. | Unlocks when the Dispatcher dies (his DISPATCH KEY), or by I3's RELEASE STORES when he did not spawn. Two vault sentries wake when it opens. |

### Data (a sketch for `game/assets/data/tether_base.ron`, not written)

```ron
(
    raid_s: 2100,
    timetable: (period_s: 600.0, first_departure_s: 600.0, departures: 3),
    climber: (
        dock_z: 12.0, lock_z: 400.0,
        // (seconds from departure, deck height); a monotone cubic through them.
        descent: [(-180.0, 1500.0), (-120.0, 400.0), (-100.0, 90.0), (-90.0, 12.0)],
        ascent: [(0.0, 12.0), (8.0, 24.0), (20.0, 70.0), (35.0, 200.0), (50.0, 400.0)],
        ascent_express: [(0.0, 12.0), (6.0, 24.0), (14.0, 70.0), (24.0, 200.0), (32.0, 400.0)],
        gates: (open_s: -75.0, close_s: -5.0),
        cargo_pods: 2, pods_open_from_s: 0.0,
    ),
    sledges: (count: 4, travel_m: 18.0, up: (-90.0, -60.0), down: (0.0, 40.0)),
    shuttle: (
        speed: 8.0, curve_speed: 4.0, ease_s: 2.0, warn_s: 2.0, wagons: 4,
        out: [(770, 200), (700, 200), (645, 205), (630, 225), (630, 330), (640, 380), (645, 430), (630, 458), (572, 470)],
        home: [(640, 455), (680, 488), (760, 528), (860, 560), (918, 540), (932, 470), (912, 380), (860, 345), (760, 334), (645, 330)],
        stops: [(at: "anchor", from_s: -150.0, to_s: -60.0), (at: "transfer_shed", dwell_s: 20.0)],
        leave_home_s: -210.0,
    ),
    ropeway: (a: (250, 228, -10.0), b: (318, 540, 18.0), sag_m: 9.0, period_s: 150.0, dwell_s: 15.0),
    lifts: [(at: (452, 520), period_s: 40.0, phase_s: 0.0), (at: (548, 420), period_s: 40.0, phase_s: 20.0)],
    hangar_crane: (stops_x: [720.0, 780.0, 840.0], dwell_s: 90.0, travel_s: 10.0),
    weather: (dust_every_s: (420.0, 540.0), dust_len_s: 75.0, dust_fog_end_m: 140.0,
              gust_every_s: (40.0, 70.0), gust_len_s: 2.0, gust_mps: 1.5, air_drift_mps: 3.0, gust_min_z: 20.0),
    switches: {
        "lamp_power": (hold_s: 4.0, cooldown_s: 60.0),
        "slack_lever": (hold_s: 3.0, window: (-90.0, -10.0), delay_s: 45.0, per_cycle: 1),
        "dispatch_console": (hold_s: 6.0, per_cycle: 1, release_stores_hold_s: 20.0),
        "spool_vault": (open_on: [BossDead, ReleaseStores]),
    },
)
```

## 9. Extracts

Every extract is a beam station, as the lore says. Each shows on the minimap with `extract` (open) or
`extract_closed` (not yet) colours from `minimap.ron`.

| | Extract | Where | Condition | Countdown | Who | What makes it contested |
|---|---|---|---|---|---|---|
| **X1** | **The climber** | The anchor's cradle (500, 470) | Board while docked (gates T-75 to T-5), or leap aboard to T+8. | The ride: lock at T+50 (T+32 express) | Everyone aboard, squads and all | Section 9.1. |
| **X2** | **Lamp House** | The Lamp House disc (830, 730), +16 | The plant is powered (I1). Then open for the rest of the raid while it stays on. | 15 s in the emitter ring | Two at a time | The beam column during a countdown is seen across the map; the disc is overlooked by the turbine roof; the Lamp House sentries. The power can be switched off under someone. |
| **X3** | **Freight Gate relay** | The south-east corner (962, 88) | Always open. | 20 s on the pad | One at a time | Far from everything: the safe, slow way out. Its approach crosses the open freight road. |
| **X4** | **Balloon uplink** | The balloon shed on the weather bluff (92, 822) | Feed it one **LINE CELL** (a key item from CELL RACKs). It then stays open for 2 minutes, for anyone. | 12 s while the balloon rises | Anyone, while open | The perch next to it (the mast); someone else can use the balloon you paid for. Build-now fallback: it takes one HALO CORE instead (no new item type needed). |
| **X5** | **Clinic roof dish** | Spindle's clinic roof (330, 160) | Open in about half of all raids (seeded); the minimap says which. | 25 s | One at a time | In the middle of town, with roofs all round it. |

Drop zones are placed so that every spawn has one open or conditional extract within about 210-330 m, plus the climber
340-560 m away (section 10).

### 9.1 The climber ride

**Boarding.** The car comes down where everyone can see it from T-180. It docks at T-90. At T-75 the four gates open,
the sentries wake (unless I3 stood them down), and two ribbon crawlers may already be on the collar. The Dispatcher
has held the platform since T-120. The gates close at T-5.

**The late ways on.** For about three seconds after departure, a jet from the platform still lands on the deck. Up to T+8 a
frame on the collar gallery (+24) can leap down onto it (J2). After that, the car is gone.

**The ride.** For the first 8 s the car crawls up inside the collar's lattice: shooters on the platform and the gallery
are at point-blank range, through the lattice. From +60 it is in open sky, and every high point on the map has an
angle on it:

| Car at | Time (normal / express) | Who can hit the riders |
|---|---|---|
| +24 | T+8 / T+6 | The gallery, the platform (through the lattice) |
| +70 | T+20 / T+14 | The tower's ops deck, the Processional, the yards' gantry, the Tension Hall's roof |
| +200 | T+35 / T+24 | Scoped guns from anywhere within about 300 m |
| +400 | T+50 / T+32 | Lock: the beam fires and everyone aboard extracts |

Riders have the drive block and the waist panels, they shoot down at everyone, and nothing gets at them from straight
below. Smoke works on the car. A frame that steps off above +20 dies of the fall.

**The cargo deck.** The car carries two **CARGO PODs** that open only after departure. Riders can search them on the
way up, under fire, with the inventory's search sweep (`INVENTORY.md` section 9). Their rolls are fresh each
departure. A rider who extracts keeps what they took; whatever is left goes up with the car.

**Wrecks go up too.** A frame killed on the car leaves its wreck on the deck, and at the lock it rides away with the
car: anything not taken from it is gone.

**Why players do it:** no item needed, everyone at once, the cargo pods, and the drama. **Why they might not:** they
have to cross the platform under the Dispatcher's eye and the sentries, then sit in a box rising in front of the whole
server for 50 seconds.

## 10. Spawns

### 10.1 Players: drop pods

Eight zones on the edges, each taking two or three frames (a squad lands together). The ship assigns them so that
squads land far apart.

| Zone | Where | To the anchor | Nearest other extracts |
|---|---|---|---|
| D1 | West plateau (30, 560) | 479 m | X4 269 m |
| D2 | North-west shore (300, 805) | 390 m | X4 209 m |
| D3 | North shore (590, 795) | 337 m | X2 249 m (needs power) |
| D4 | North-east (965, 782) | 560 m | X2 145 m (needs power) |
| D5 | East edge (972, 300) | 502 m | X3 212 m |
| D6 | South plateau (720, 34) | 488 m | X3 248 m |
| D7 | South, lower terrace (470, 36) | 435 m | X5 187 m (half the raids), X3 495 m |
| D8 | West, lower terrace (28, 300) | 502 m | X5 333 m, X4 526 m |

### 10.2 AI players

4 to 8 AI frames a raid, in three waves (2:00, 8:00, 16:00), at drop zones with no live player within 150 m. They loot
the nearest POIs and head for an extract; about a third make for the climber, so a ride is never a sure thing even
with no humans near it. Who they are in the lore (other crews, scrap robots run by copies) is the campaign's call.

### 10.3 Robot enemies

The types are placeholders until `design/systems/ENEMIES.md` names them. Two are proposed as native to this map: the
**ribbon crawler** and the **lineman**.

| | Group | Members | Spawn point(s) | Chance | Patrol and behaviour |
|---|---|---|---|---|---|
| E1 | Yard pack west | 3 hounds | The yards' west lead (720, 470) | 100 % | Walk the shuttle's route through the yards; chase noise to 80 m. |
| E2 | Yard pack east | 2 hounds + 1 spotter drone | The east tracks (880, 400) | 70 % | The drone marks frames within 60 m for the pack; the pack flanks. |
| E3 | Spindle pack | 3 hounds | Market square or the bus depot (260, 180) | 80 % | Roam the streets in a loop; come to gunfire within 80 m. |
| E4 | Camp pack | 2 hounds | Crew camp (220, 630) | 60 % | Sleep in the canteen until something is heard. |
| E5 | Collar drones | 2 gun drones | Orbit the collar at +30 | 100 % | Passive until shot or until T-75; then attack anything on the platform or the car, to T+50. |
| E6 | The hauler | 1 heavy walker | Pod Works floor (820, 230) | 50 % | Paces the hangar and the south road; slow, very hard, a heavy gun. Leaves the hangar only to chase. |
| E7 | Lamp guard | 2 sentries on the disc + 2 drones | The Lamp House (900, 680) | Sentries always; drones 70 % | The sentries wake when I1 is thrown; the drones patrol the plant. |
| E8 | Hall linemen | 2 linemen | Tension Hall galleries (470, 620) | 100 % (the Dispatcher's guards instead when he spawns) | Walk the galleries; go to the slack lever when it is pulled. |
| — | Platform sentries | 4 sentries on the winch drums | The anchor's terrace | Always | Awake T-75 to T+50 unless I3 stood them down: they fire at any frame on the platform or the car within 60 m. An EMP stuns one for 20 s. |
| — | **Ribbon crawlers** | 2 crawlers | On the Line at +300, at T-150 | 70 % a cycle | Climb down the Line (5 m/s), through the collar, and drop onto the platform as the car docks. Six-legged, they cling to any surface, and they ride the car up if nobody clears them. |
| — | Vault sentries | 2 sentries | The Spool Room | Always | Wake when I4 opens. |

About 20-25 robots are alive at the busiest moment. That is the host's AI budget to check (section 14).

### 10.4 The boss: THE DISPATCHER

- **What he is:** the Line's dispatch and safety unit, about 2.8 m tall, built like a railway signal mast: a narrow
  body under long armour plates that hang like a coat, and a head of **three stacked lamps** that show his state from
  far away: green (keeping the timetable), amber (alerted), red (hunting). A heavy rail carbine on one arm; on the
  other, a long hydraulic arm ending in a **ribbon shear** (a melee sweep about 3 m wide). On his back, the **cable
  reel** that powers him: his weak point, open from behind and never shielded.
- **Guards:** two linemen (Authority maintenance robots in hi-vis orange: one with a rifle, one with a shotgun and a
  **tension plate**, a riot shield cut from a sledge's armour), and one spotter drone that marks players within 60 m
  for the group.
- **Chance:** about a third of PvP extraction raids (0.33, a data value); always in the campaign. A **boss lure** (an
  economy item) used at the raid's start guarantees him: he then arrives later in the raid, from a hidden late-spawn
  point players never see (the line maintenance bay north of the tower, behind a baffle wall), and walks to his
  ground.
- **Spawn points:** the tower's ops deck (60 %) or the Tension Bay control booth (40 %).
- **His ground (hatched on the plan):** the tower, the skybridge, the platform and the Tension Hall. He chases up to
  60 m beyond it, then returns.
- **Behaviour: he keeps the timetable.**
  - Between departures he patrols tower → skybridge → platform → Tension Hall and back, lamps green.
  - At **T-120** he walks to the platform and stands at the cradle gates. Anyone who boards fights him.
  - At **T**, if riders are aboard, he fires on the car until T+20, and his drone follows the car up to +100.
  - **He never boards the climber in PvP raids:** a PvP ride is player against player only. He boards the car only
    in the campaign finale (the user's decision).
  - At **T+60** he walks back to the tower.
  - When the **slack lever** is pulled, his lamps go red and he goes straight to the hall.
  - When someone uses the **dispatch console**, he comes back to the tower.
- **Drops:** the **DISPATCH KEY** (opens the Spool Room), his rail carbine (an Epic-tier roll until a boss gun exists),
  two SECURE-ticket pulls, and his lamp head (a trophy for later).

## 11. Loot

Box types are `loot_boxes.ron`'s, plus four new ones below. Counts are first placements, for the in-game build mode to
refine. The climber's two pods are rolled fresh every departure.

| Zone | Tier | crate | duffel | ammo_box | medical_box | weapon_case | secure_box | ground | New containers |
|---|---|---|---|---|---|---|---|---|---|
| The Anchor (skirt, dispatch office) | L4 | 4 | 1 | 3 | 2 | 2 | 0 | 6 | 2 CARGO POD on the car (each departure) |
| The Spool Room (vault) | L5 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 2 CELL RACK |
| Dispatch Tower | L4 | 3 | 3 | 2 | 2 | 1 | 1 | 6 | 4 CREW LOCKER |
| Tension Hall | L3 | 4 | 0 | 3 | 1 | 0 | 0 | 4 | 2 CELL RACK, 3 CREW LOCKER |
| Power Plant | L3 | 3 | 0 | 2 | 2 | 1 | 0 | 4 | 4 CELL RACK |
| Pod Works | L3 | 5 | 1 | 3 | 1 | 2 | 0 | 6 | 2 CARGO POD (static), 4 CREW LOCKER |
| The freight shuttle | L3 | — | — | — | — | — | — | — | 4 CARGO POD (one may be the priority pod) |
| Marshalling Yards | L2 | 6 | 3 | 4 | 1 | 1 | 0 | 10 | 6 CARGO POD, 1 CELL RACK |
| The Drop | L3 | 2 | 2 | 1 | 1 | 0 | 0 | 6 | 1 CAR RECORDER, 2 CARGO POD |
| Visitor Centre | L2 | 2 | 2 | 1 | 2 | 0 | 0 | 6 | — |
| Weather Station | L2 | 2 | 0 | 2 | 1 | 0 | 0 | 3 | 1 CELL RACK |
| Spindle (with the clinic) | L1-L2 (L3) | 6 | 8 | 4 | 3 (+4 clinic) | 0 | 0 | 20 | 6 CREW LOCKER |
| Crew Camp | L1 | 2 | 4 | 1 | 1 | 0 | 0 | 8 | 8 CREW LOCKER |

About 260 spots. The best loot sits on the clock: the car's pods, the shuttle's pods, the vault behind the boss.

### 11.1 Four containers for this map

| Container | Look and size | Grid | What it holds |
|---|---|---|---|
| **CARGO POD** | A hexagonal climber freight pod, 2.4 m across the flats and 2.6 m tall: a white composite shell with a Line-blue band and an orange hatch slid half up (lootable means slightly open, DIRECTION_LOG 18). | 8 × 4 | Freight: gear, guns, attachments, a few cores. 3-6 pulls. On the car and the priority pod: better tickets. |
| **CELL RACK** | A waist-high steel cabinet (1.4 × 0.6 × 1.3 m) with eight chunky power cells glowing teal, two half pulled out. | 4 × 4 | Halo cores and shield heals; the LINE CELL key item (later). 2-4 pulls. |
| **CREW LOCKER** | A tall two-door locker (0.6 × 0.5 × 1.9 m) in Authority orange, a hi-vis vest hanging out of the ajar door and a helmet on top. | 4 × 5 | Rigs, backpacks, heals, ammo, throwables. 1-4 pulls. |
| **CAR RECORDER** | Car Six's armoured recorder: a bright orange box (0.7 × 0.5 × 0.5 m) with a cracked lamp, chained inside the wreck. One a raid. | 3 × 3 | All secure tickets; later a chance of a SPOOL KEYCARD. 2-3 pulls. |

A sketch of the new box types for `loot_boxes.ron` (not written; the props would be built in the ink-and-cel kit):

```ron
// tickets
"freight": (types: {Gear: 3, Weapon: 2, Attachment: 2, Core: 1}, raise: (epic: 0.05, rare: 0.10)),
"freight_priority": (types: {Weapon: 3, Gear: 2, Core: 2, Attachment: 2}, raise: (legendary: 0.04, epic: 0.20, rare: 0.20, uncommon: 0.15)),
"cells": (types: {Core: 3, Meds: 2}, set: {Meds: (legendary: 0.06, epic: 0.15, rare: 0.45, uncommon: 1.0)}),
"crew": (types: {Gear: 3, Meds: 2, Ammo: 2, Magazine: 1, Throwable: 1}),
// boxes
"cargo_pod": (name: "CARGO POD", prop: "cargo_pod", grid: (8, 4), pulls: (3, 6), bag: [("plain", 3), ("good", 1), ("freight", 2)]),
"cargo_pod_car": (name: "CARGO POD", prop: "cargo_pod", grid: (8, 4), pulls: (4, 6), bag: [("good", 2), ("freight", 2), ("freight_priority", 2)]),
"cell_rack": (name: "CELL RACK", prop: "cell_rack", grid: (4, 4), pulls: (2, 4), bag: [("cells", 4)]),
"crew_locker": (name: "CREW LOCKER", prop: "crew_locker", grid: (4, 5), pulls: (1, 4), bag: [("crew", 4), ("good", 1)]),
"car_recorder": (name: "CAR RECORDER", prop: "car_recorder", grid: (3, 3), pulls: (2, 3), bag: [("secure", 3)]),
```

Two things need code: a container that sits on a mover (the shuttle's and the car's pods: their positions follow the
mover, and they open only at the right time), and, later, a **key** item type (LINE CELL, DISPATCH KEY, SPOOL KEYCARD).
Until keys exist, X4 takes a HALO CORE and the vault opens on the boss's death or by RELEASE STORES.

## 12. PvE campaign hooks

Proposals for `CAMPAIGN.md`. The campaign agent decides the story; these are built from the map's own parts.

1. **Dead Timetable** (the map's first mission). Reach the Dispatch Tower and boot the departure board, then hold the
   ops deck while it reads the Crown's last message. Waves of hounds and drones come up the stairs and across the
   skybridge; the linemen come last. The message tells the frames the Line still answers to the Crown.
2. **Slack** (the middle mission). The counterweights have jammed and the ribbon is going slack. Work the four sledge
   levers in the Tension Hall in order (each a hold-to-use under fire) while ribbon crawlers come down the Line and
   through the roof. The Dispatcher arrives in the last phase, lamps red. Failing puts a map-wide alarm on and the Line
   starts to sway.
3. **Ascent** (the finale, proposed). Power both lamps at the Lamp House, hold the platform through a boarding window
   against the Dispatcher and a crawler swarm, then **ride the car all the way up**. The ride is its own small arena:
   the car, the ribbon, and a sky that falls away beneath, with drones and crawlers coming down the Line at the riders.
   The plateau shrinks to a map, the horizon curves, and the Crown comes into view. What waits there is the campaign's.

**Why the tether as the finale:** it is the only way on any map from the ground to orbit. The Line can be seen as a
hairline in the sky of the other big-planet maps (a small sky-shader addition), so players see the finale's goal long
before they reach it.

## 13. How it plays in PvP extraction

- **The arc of a raid.** 0-7 min: the edges are looted, the first fights are in the yards and Spindle. At 7:00 the
  first car appears in the sky. The first ride (10:00) is cheap: light kit, few players near it. The middle of the raid
  is about the tower and the Dispatcher, the vault, and whether to power the Lamp House. The last ride (30:00) is the
  climax: geared squads, the slack lever, scoped guns on every high point. The last five minutes empty the map through
  the other extracts.
- **Roles it creates.** The rider (crosses the platform and survives the ascent); overwatch (the tower, the Lamp House,
  the Visitor Centre roof, the weather mast); the denier (the slack lever, the stand-down console, shooting at the
  car); the freight raider (follows the shuttle and its pods); the vault crew (kill the Dispatcher, open the Spool
  Room).
- **Counterplay against the ride.** Ground fire from above +60, the slack lever, waking or not standing down the
  sentries, crawlers on the car. **For it:** smoke, the drive block, the express lamp, standing the sentries down,
  holding the high points for your riders, the collar leap.
- **Against camping the platform.** It is seen from four sides and from above. The timetable forces everyone to move:
  between departures the platform has nothing to hold, and the best loot is elsewhere on the clock.
- **Dust fronts** break the long lines for 75 s at a time: the moment to cross the Processional or the yards.
- **Balance knobs (all data):** departures and the raid length, lock height and the ascent curves, the slack delay,
  the panel height on the car, sentry and crawler chances, the boss chance, pod tickets.

## 14. Art direction (ink and cel)

**Time of day:** mid-afternoon on the equator in the dry season, bright daylight. The sun is in the south-west at
about 40° (DIRECTION_LOG 74: the Rim faces south and west, so the morning sun in the east left its face in shade all
day), so faces read in cel bands, the **Rim stands in full light over Spindle**, and the **Line casts one long, thin
shadow north-east across the anchor and the Yards**, like a sundial's pointer.
The sky is a clean cel gradient from a deep zenith blue to a pale, dusty horizon, with a few flat high clouds.

**Palette** (sRGB; calm and saturated, the players stay the loudest thing on screen):

| Use | Colour |
|---|---|
| Plateau earth | ochre `#C99A5B`, shade `#A9785A` |
| Dry grass, scrub | sage `#A3B07A`, olive `#6F7F4A` |
| The Rim's rock strata | bands of terracotta `#B8643E`, sand `#D9B27A`, cream `#EADCC0` |
| Authority concrete | warm white `#E8E2D4`, its shadow lilac grey `#B9B3C8` |
| Authority accents | signal orange `#F08A24`, Line blue `#2F6FB5` |
| The ribbon | silver white `#DDE6EE` with Line-blue edges; orange and white bands near the ground |
| Spindle's walls | coral `#E58C73`, mint `#8CCFB4`, butter `#F0D27A`, sky `#8DB8E0` (soft, not candy) |
| Power plant | teal pipes `#2FA39A`; the Lamp House glow `#7FE3FF` |
| Reservoir | turquoise `#3FB6C0` |
| Ink | the game's navy (`ink.ron`), never black |

**Landmarks (each readable as a silhouette):** the Line; the collar's lattice at the anchor; the tower's ops-deck ring
under its red and white mast; the Lamp House dome and its beam; the two cooling stacks; the fallen ribbon over
Spindle's roofs; Car Six in its crater; the ropeway's two cabins; the weather mast and its balloon.

**The Line in the skyline.** Near the ground it is a bundle of three ribbons, 6 m wide where the collar spreads them,
with orange and white aviation bands every 8 m up to +300 and slow red warning lamps every 50 m. Above that it narrows
to a hairline running straight up into the zenith. High up, a tiny glint marks the waystation. The car is a bright
orange block with white lamps that blink while it moves. From the map's far corner (600 m) the lower Line is still
about 9 px wide at 1080p, plus its ink line.

**Props reused from `harbour/props.rs`** (35 of the 55): terminal tractor, service van, light tower, scissor lift,
pallet jack, fuel bowser, flat rack, lashing cage, tyre stack, hydrant, hose cabinet, water barrier, jersey barrier,
cones, gate booth, boom barrier, bus shelter, street lamp, traffic light, bench, litter bin, vending machine, charging
post, planter, pallets, crates, drums, IBC, cable reel, gas cage, skip, wheelie bins, substation, genset, site cabin,
compressor, pipes, air handler, portable toilet, plus the agave, rock, grass, round bush and young tree (a few palms in
Spindle's square). The sea-port pieces (reefer, twistlock bin, life ring) are left out.

**New props needed (about 24):**

| Group | Props |
|---|---|
| The Line | the ribbon (a long band with marker bands), the collar lattice (modular sections), guide rollers, winch drum, sentry mount |
| Machines | the climber car (also its half-built version and Car Six's wreck), counterweight sledge, cable bundle, shuttle locomotive, pod wagon, flat wagon, track buffer, signal gantry, signal mast |
| Freight | cargo pod (the container too), pod cradle, pod jig |
| Power | Lamp House emitter dome, cooling stack, transformer |
| Weather | lattice mast, radar dome, balloon and its shed, wind sock |
| Ropeway | cabin, pylon, station wheel |
| Town and Authority | departure board (flip panels), pictogram signs (no text), a flat-topped savanna tree, market stall, CELL RACK, CREW LOCKER, CAR RECORDER |

Follow the props library's standard: chunky, bevelled, one flat paint per part, small parts modelled. Interior faces
that point different ways get different shades (DIRECTION_LOG 47).

## 15. Performance

- **Draw distance.** The far plane goes to 2,500 m for this map, as the fjord range already does (`camera_far_m`).
  Fog (BRIGHT): from 300 m to about 1,100 m, so the map's far side is softened but there.
- **The Line must read from everywhere, at low cost:**
  1. Up to +600: a real mesh (a band of a few hundred triangles plus the collar), with ink, and a material that
     ignores most of the fog so it never fades into the horizon.
  2. Above +600: drawn by the sky dome itself. The harbour's sky shader (`harbour_sky.wgsl`) gets a line term: a band
     from the anchor's direction up to the zenith, narrowing with height. The car above +600 is a moving dot on that
     band (one uniform: its height). Free: no extra geometry, and it is there from any point, at any distance.
- **Budgets (to check against Landfall Valley's merged numbers):**

| Item | Budget |
|---|---|
| Triangles on screen (High) | at most 1.2 M; Medium 0.8 M |
| Map kit in the world | about 2.7 M triangles (Spindle 450k, Anchor 350k, Yards 250k, Pod Works 200k, Power 200k, Tension Hall 120k, Tower 120k, Visitor Centre 80k, Crew Camp 80k, Weather 60k, the Drop 60k, terrain and rim 150k, placed props about 600k) |
| Draw calls | at most 900 visible after the per-cell merge (`map_perf.ron`, 64 m cells) |
| Shadows | the sun only, three cascades to 250 m; props under 2.5 m cast none beyond 60 m (`view_distance.ron` bands) |
| Lights | sun plus two fills; at most 16 point lights visible, none with shadows; lamps are emissive |
| Movers | about 120 moving boxes posed each tick: trivial |
| Network | switch events only; nothing for the movers |
| AI | up to 25 robots and 8 AI frames: the host's CPU budget to measure once robots exist |

- **Occlusion.** The Rim hides Spindle from most of the plateau: when the camera is on the plateau and more than 40 m
  from the rim, Spindle's interiors and small props are hidden (a zone table, cheap). The big blocks (tower, hangar,
  turbine hall, the anchor's skirt) hide what is behind them; Bevy's occlusion culling is worth measuring here. Spindle
  is built from a few repeated blocks so instancing does most of the work.
- **The movers are kept out of the static merge**, like doors.

## 16. Build plan

### Order

1. **Decisions** (section 17).
2. **Blockout, code-built** (`vetf_sim::maps::tether_base`, as Harbour Yard): the two terraces and the Rim, the anchor's
   layers, the Tension Hall, the tower and skybridge, the yards, the Pod Works, the plant and the Lamp House disc,
   Spindle's blocks and streets, the fallen ribbon's walkable band, ziplines and spawns. Tests: every jet hop and
   zipline in section 7 against `movement.ron` (as Harbour Yard's "the beams are a short jet from the tower"), the
   ribbon run's slopes, and no fall that should not kill does.
3. **The timetable and the movers** (`tether_base.ron`; `maps::scripted_at` gets the map): the car first, then the
   sledges, lifts, ropeway, shuttle and crane. Tests: a pure function of tick; nothing ever overlaps anything solid;
   carry at the car's peak speed; the lock moment.
4. **Switches**: a switch kind for `interact` (like doors, but its state feeds the movers), its replication and the
   switch log for late joiners.
5. **Extracts**: needs the extraction raid itself (Landfall's card still says "the raid is not in yet"). Until then,
   the map can be hosted for battle royale (its final circle always on the anchor, with the car as a set piece) or
   free-for-all, to test movement and the movers.
6. **Art**: the ink-and-cel kit for the terrain and the Rim's strata, the Line (mesh and sky line), the anchor, the
   car, the new props, Spindle, then lighting (`lighting.ron` entry with BRIGHT), the minimap, the card art and the
   `maps.ron` card.
7. **Loot**: the new box types, the placements file, containers on movers.
8. **Enemies and the boss**: after `ENEMIES.md` and the robots' AI and navigation exist.
9. **Weather**: dust fronts (fog), then gusts (movement).
10. **Performance pass**: `map_perf.ron` and `view_distance.ron` entries, measure, tune.

### Code and data needed

| Area | What |
|---|---|
| Map | `vetf_sim::maps::tether_base` (brushes, terrain heights, ziplines, spawns, doors); a `maps.ron` card on the big planet |
| Movers | Data-driven keyframed movers (z-only, polyline, cable) in `scripted_at`; the ceiling hole over the shaft |
| Switches | A switch interactable, host-authoritative state, a replicated log; effects: express, open X2, delay, stand-down, vault |
| Extracts | The extraction raid's extracts with conditions (power, item, random) and a moving extract volume (the car) |
| Loot | Box types and tickets in `loot_boxes.ron`; containers attached to movers and gated by time; later, a key item type |
| Movement | Gusts: an external velocity from a data-driven wind field |
| Render | The Line's mesh and fog exception; the sky shader's line and car dot; the Lamp House beam; departure boards (a clock texture) |
| Weather | Dust fronts driving the fog by tick |
| AI | Robot types, patrols, the timetable hooks for the Dispatcher, sentries and crawlers |
| Data | `tether_base.ron`, `tether_base_loot.ron`, entries in `lighting.ron`, `map_perf.ron`, `view_distance.ron`, `minimap.ron` |

### Risks

- **The extraction raid is not built yet**, and neither are robot enemies and their AI. The map's best parts need both.
  The blockout, the movers and movement can be built and tested before them.
- **Riding at speed.** `carry` has only been used at crane speeds. The car tops out at about 14 m/s (0.23 m a tick at
  60 Hz), and an express ride at about 25 m/s (0.42 m a tick). It needs a test; if riders slip, the curves are capped
  or the lock height is lowered.
- **Movers that depend on switches** are no longer a pure function of the tick. The switch log must be reliable and
  reach late joiners, or clients will disagree about where the car is.
- **Box-only collision.** The car looks octagonal but collides as boxes; the sledges run on flat rails for the same
  reason.
- **Reading the Line from everywhere** depends on the fog exception and the sky line working at every quality setting.
- **The ride's balance**: too safe and everyone rides, too deadly and nobody does. The lock height, the curves and the
  panels are data for that reason.
- **Big-map lag** (DIRECTION_LOG 46): this map is smaller than Landfall Valley, but it has movers, robots and a 2.5 km
  far plane. Budget from the start, merge from the start.
- **Originality.** Space elevators are a common idea in fiction; this design, its names and its look are our own, and
  no other game's map or assets are copied.

## 17. Questions for the user

1. **The name:** PLUMB LINE (favoured), SKYFOOT, or SPINDLE STATION? *Answered:* SKYFOOT (DIRECTION_LOG 58).
2. **The place:** the big planet's equator (2060s, the same world as Landfall Valley), as proposed?
3. **The ride:** lock at +400 after 50 s (32 s express), everyone aboard extracts, two cargo pods searchable on the way
   up. Too long, too short? Can wrecks ride away with their loot, as proposed?
4. **The slack lever:** a fun way to deny a ride, or griefing? (It is once a cycle and loud.)
5. **The Dispatcher:** 40 % of raids? Should he board the car in PvP too, or only in the campaign finale?
   *Answered:* about a third of raids, guaranteed (late) by a boss lure; he boards the car only in the campaign.
6. **Raid length and departures:** 35 minutes with rides at 10, 20 and 30 minutes?
7. **Weather:** dust fronts and gusts, both, one, or neither?
8. **Key items:** add a key item type (LINE CELL, DISPATCH KEY, SPOOL KEYCARD), or use the fallbacks (a HALO CORE for
   the balloon, the vault opens on the boss's death)?
9. **The campaign:** should the tether be the finale, with the ride to the Crown? (The campaign agent's call, with the
   user's.)
10. **Is a 0.88 km² map right** for 8-12 frames plus AI, or should it be smaller still?
