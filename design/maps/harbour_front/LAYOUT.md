# Harbour Front: layout (proposal)

**Status: a proposal, not decided.** Nothing here is in `art/DIRECTION_LOG.md` yet. "Harbour Front" is a placeholder
name. The mode it is made for is `design/systems/FRONTLINE.md`.

The user (2026-12-07): "maybe make an extend version of the map that would also include the boat and the yellow crane
areas and the street and the 2 other depos", "i want trucks to drive and be loaded unloaded drive off. like it should
feel like an active automatic harbour", and "trucks should be able to be loaded by the yellow crane right?".

Harbour Front is Harbour Yard plus the port you can see beyond its fence today: the street, two depots, a yard block
with its own yellow gantries, the quay cranes' apron and the container ship. Trucks drive through all of it on fixed
routes. They stop under the cranes, get loaded or unloaded, and drive off.

## Size and frame

- Design frame: x = east, y = north, z = up, in metres. The origin is Harbour Yard's south-west corner, so the yard keeps
  its coordinates (`vetf_sim::maps::harbour_yard`).
- Bounds: x -15 to 256, y -60 to 97. The play space is the six sectors below, joined by gates. Everything else stays
  behind fences, as scenery.
- Playable ground is about 23,000 m²: about three times Harbour Yard (7,350 m²). The mode only opens one to three
  sectors at a time (see "Spawns and the active area"), so the live space stays between about 6,500 and 14,000 m².
- **Everything keeps the place it has in the scenery** (`game/crates/val_etf/src/harbour/surroundings.rs`): the road,
  the apron, the crane rails, both quay cranes and the ship. Players walk into what they already saw from the yard. Two
  things move: the two depots, so that they sit as a mirrored pair on the axis, and the first columns of the east
  yards, which become the playable yard block.
- Ceiling clip: 28 m (Harbour Yard's is 25 m). The ship's stacks reach 20.5 m.

## The sectors

North is up. This is a sketch, not to scale.

```
x:  -15  0                    52.5                  105 108         165               230   256
y 97                                                     +------------------------------------------+
                                                         |  6 THE SHIP (P5)        deck 12 m        |
                                                         |  accom.  bay1  [P5]  bay5    forecastle  |  B's end
y 65                                                     +==gangway=================================+
y 62  ~~~~~~~~~~~~~~ water ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~ quay edge ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
         +--------------------------------------+   5 THE APRON   STS West (161.6)  STS East (214.4)
         |  quay lane                           |gate +-----------------------------------------------
y 44     |                                      |   +--------------+-------+
         |  A strip    1 THE YARD (P3)  B strip |   | 4 THE BLOCK  | east  |
         |  x 1-11     crane over [P3]  x 94-104|gate|  gantries    | road  |
         |             warehouse y 4-17         |   |  [P4]        |       |
y 0      +--gate--------------------------gate--+   +--------------+-------+
y -1.5  ==================== 2 THE STREET ======[P2 the gate canopy]=============================
y -10.5 ============================================================================== trucks <=>
y -18          +------------+  court  +------------+
               | Depot West |  [P1]   | Depot East |   3 THE DEPOTS
y -48          +------------+         +------------+
y -60          . . . . . . . . A's end: the verge . . . . . . . .
```

The posts run in a chain: **P1 Depots, P2 Gate, P3 Yard, P4 Block, P5 Ship.** Team A's end is the depots (south-west),
team B's end is the ship (north-east). The match starts at P3, in the middle of Harbour Yard, where A spawns west and B
east as in team deathmatch.

## Sector by sector

### 1. The Yard (P3): Harbour Yard, unchanged

- x 0-105, y 0-62. Its inside is not touched: stacks, crane, warehouse, quay, spawns, cover. Its layout doc stands.
- The fence gets four gates, 6 m wide, with swing gates left open: south at x 8-14 and x 91-97 (beside the warehouse's
  ends), east at y 22-28 (onto the block) and y 50-56 (the quay lane, onto the apron).
- **P3** is the ground north of the tower where the crane sets its box down: x 46-59, y 38-48 (radius 6 m around
  (52.5, 43)). The moving box is cover inside the zone. The crane is being changed to travel east-west on its rails as
  well; the zone stays on this patch of ground whatever its new route is.

### 2. The Street (P2): the road and the port gate

- x -15 to 165, y -18 to 0. The road keeps the scenery's place: kerbs at y -1.5 and -10.5, the east-bound lane at
  y -8.3 and the west-bound lane at y -3.7. There is a 1.5 m pavement on each side and a verge south to y -18.
- **The port gate** stands on the axis: a canopy over both lanes, x 45-60, y -12 to 0, 6 m up, flat-roofed and walkable.
  Three booth islands (1.2 m wide, 1.1 m kerbs, booths 3 m × 1.5 m × 2.6 m) sit at y -11.5, -6 and -0.5, with barrier
  arms. A jet of 3.4 m from a booth roof reaches the canopy, the sector's only high ground.
- **P2** is under the canopy: radius 7 m around (52.5, -6). Every truck stops here for 6-8 s, so the cover in the zone
  comes and goes.
- Cover: the booths, jersey barriers along the north pavement (0.9 m), a bus shelter at x 20 and x 85 (mirrored),
  and two parked trailers on the verge at x 15-31 and x 74-90 (1.2 m high, no box).
- The street's ends (x -15 and x 165) are where trucks come in and drive off. Each is a fence with an open gate and a
  clip, so a truck can pass and a player cannot.
- Danger: the road is 180 m long and straight. The canopy and the trucks break that line; see "Lines of sight".

### 3. The Depots (P1): team A's end

- x 0-105, y -60 to -18. Two of the scenery's five sawtooth sheds, moved to mirror each other about x = 52.5:
  **Depot West** x 7-45 and **Depot East** x 60-98, both y -48 to -18. Walls 9 m, sawtooth roof to 12 m, not walkable.
  The other three sheds stay where they are, as scenery outside the bounds.
- Each shed has four roller doors on the street side (as the kit draws them), three dock doors onto the court, one back
  door at the south, racks inside, and a storage deck (3.3 m) with an open stair in its south-west corner (west) or
  south-east corner (east), like the warehouse in the yard. A 17 m gallery runs along each rear wall above
  the south door. A second stair descends at the court end. The gallery leaves 3 m of clearance underneath.
  Teal headers mark the west depot and coral headers mark the east one. Each has nine suspended work lights.
- **The court** between them, x 45-60, y -48 to -18, is open to the street and closed at the south by a 3 m wall.
- **P1** is in the court: radius 7 m around (52.5, -36). Once a cycle, a truck reverses into a dock here and stands for 30 s.
- **A's end**: the verge with trees south of the sheds, y -60 to -50, behind the court wall.

### 4. The Block (P4): a yard block with two yellow gantries

- x 108-165, y 0-44. It replaces the first columns of the scenery's east yard. A 4 m fence lane (x 105-108) runs along
  Harbour Yard's fence.
- Two **rail-mounted yellow gantries** share rails at x 112 and x 142 (a 30 m span), running along y. Each has four 1.2 m
  legs and walkable beams at 13-14 m, a trolley that runs along x, a cab and a spreader. Gantry 1 works the south half
  (y 2-22), gantry 2 the north half (y 22-42). They move along their rails between jobs, like the yard crane.
- **The transfer lane** (x 113-117) runs inside the span along the west rail. Trucks stop here, and a gantry lifts a box
  off them or sets one on. Stops are at y 9, 22 and 35.
- Stacks fill x 119-140: 40 ft boxes along y, in three bays (y 3-15, 16-28, 29-41), 1 to 4 high (2.6 to 10.4 m).
  There is a 3 m alley every second row. The middle bay is kept open from x 117 to 127 as the gantries' buffer spot.
- **P4** is that buffer spot and the lane beside it: radius 6 m around (121, 22). Trucks pass through the zone's west
  edge, and gantry 2 sets boxes down in it, so its cover changes every minute or so.
- **The east road** (x 144-165) has two lanes, north and south. Trucks come back down it to the street.
- Up high: jet 3.6 m from a 4-high stack to the gantry beams. The beams overlook the block and the apron.

### 5. The Apron: under the quay cranes

- x 105-230, y 44-62 (quay edge at 62, the same clip as the yard's quay). It has no post. It is the way to the ship,
  B's spawn while P4 is live, and A's spawn while P5 is live.
- **Two blue ship-to-shore (STS) cranes** stand where the scenery has them: centres x 161.6 and x 214.4, legs ±9 m in x,
  on rails at y 47 and y 59.5. They now have collision: legs (1.6 m square), sill beams at 12-13.6 m, and a caged stair
  in each crane's south-west leg up to the sill beam. The boom (40 m) is above the ceiling: it is scenery.
- Trucks stop under each crane, in lanes at y 51 (east-bound) and y 55 (west-bound). The crane's spreader moves a box
  between the ship and the truck. The spreader and the box are scripted movers, like the yard crane's.
- Cover: hatch covers set down on the apron (13 m × 12 m slabs, 1.5 m high; they make steps), lashing cages (2 m),
  bollards on the 8 m beat, the crane legs, and the trucks.
- **The screen stack**: four high (10.4 m), x 105-111, y 48-61, at the apron's west end. It stops anyone on the ship
  from seeing down Harbour Yard's quay lane (see "Lines of sight").

### 6. The Ship (P5): team B's end

- The berth ship as the scenery has it: hull x 125-255, y 65-95 (130 m × 30 m). The deck is at 12 m and the hatch
  covers at 12.7 m. A 3 m water gap separates it from the quay.
- **Boarding** (a fall into the gap goes to the water, which kills like any fall off the map):
  1. **The gangway**: a 1.2 m steel stair along the hull in the gap, from the quay at x 135 up to the deck at x 155.
     It is the slow, exposed way.
  2. **The STS cranes**: climb a leg's caged stair to the sill beam (13.6 m), walk to the seaward beam (y 59.5), and jet
     4.8 m across, dropping 1.6 m onto the deck. Each crane is a way up, so there are three in all.
- On deck: hatch covers, lashing bridges between bays (1.5 m wide walkways, 4 m frames), and the deck stacks 1 to 3 high
  (to 20.5 m). The rows the two STS cranes work (bays 1 and 5) are left empty, and their boxes come and go.
- **The accommodation block** at the stern (x 127-139, y 70-90, 21 m tall) is solid except for a corridor through it at
  deck level and an outside stair on each side to two open decks at 14.8 m and 17.6 m. They are perches facing east down
  the deck. The bridge and the funnel are above the clip.
- **P5** is a well in bay 2's stacks (rows 4-6 left empty): radius 7 m around (175, 80), floor 12.7 m. It is 25 m from the
  gangway's top and 45 m from B's spawn.
- **B's end** is the forecastle and the bow, x 229-255, at 14.4 m.
- Falling off the deck onto the quay costs the legs 60 HP (12 m, `fall_damage` 7 m free, 12 HP a metre).

## The working harbour

The port runs itself during the match. Every truck, gantry and crane is a **scripted mover**: where it is depends only
on the match tick (`Level::pose_scripted`, `CollisionWorld::set_scripted`), as with the yard crane today. The host and
every client agree without sending anything, and the machines run in every phase, whether a sector is open or not.

**Trucks.** They use the scenery's tractor and trailer: 16.5 m long, 2.5 m wide, the cab 3.6 m tall, and a 40 ft box on
the trailer from 1.2 m to 3.8 m. They drive at 6 m/s (a sprint is 7 m/s), slow to 3 m/s through turns, and ease in
and out of every stop over 2 s. Two seconds before a truck moves off, it sounds its horn and flashes an amber beacon. A
reversing truck beeps.

| Route | Trucks | Loop | What it does |
|---|---|---|---|
| Port run | 5 | about 200 s, one every 40 s | In at the street's west end, east-bound. Stops at the gate (8 s). East to x 115, north up the block's transfer lane, stops under a gantry (20 s: a box goes on). North onto the apron, east on lane y 51. Stops under STS West (25 s: the box goes to the ship) and under STS East (25 s: a box comes off the ship). U-turns at x 228, comes west on lane y 55, then south down the east road and west along the street. Stops at the gate again (6 s), then drives off at the west end. |
| Depot run | 1 | about 100 s | In at the street's east end, west-bound. Turns into the depot court and reverses into a dock (30 s: unloaded). Pulls out, and drives off at the west end. |

So six trucks are on the map at a time, and at most three or four of them are in the open sectors at once.

**What a truck does to a player:**
- **It pushes, it never kills** (open question for the user). A truck cannot stop for players: it is a pure function of
  the tick, and stopping would need state the host must send. A player in its way is pushed ahead and to the side at the
  truck's speed, and takes no damage. A player who would be pinned against something solid is moved out on the open
  side, as when the yard crane's box comes down on someone. The routes are drawn so that every lane has 1.5 m of
  clear kerb on at least one side, with no pinch points.
- **Trucks stop bullets.** The cab and the box are steel (`Phys::MetalHeavy`, like containers and vehicles). An empty
  trailer is only 1.2 m high, so it is crouch cover, and bullets pass over it. Nothing gets under a trailer: its
  collision runs from the ground to the deck.
- **Players can stand on a truck**, as on the crane's box. They are not carried along: the truck slides out from under
  them. Riding is an idea for later (it needs moving platforms in the movement code).
- Trucks cannot be damaged.

**Cranes.** The two yellow gantries run along their rails to the truck's stop, lower their spreader, and lift or set
the box. The STS cranes do the same between a truck and the ship's worked rows. Their schedule is derived from the
truck timetable, so a crane is always over a truck when it stops. Spreaders and boxes push players aside like the yard
crane's box. A box stays 4.4 m up while it travels, clear of heads.

**The yard crane** stays as Harbour Yard has it. Trucks do not enter the yard: that would mean cutting a lane through
its stacks (see the questions).

**Data.** The routes (points, speeds, stops, number of trucks and their offsets) go in a new
`game/assets/data/harbour_traffic.ron`, and the crane cycles are worked out from them. A test checks that no two trucks
overlap at any tick of the loop, and that each stop has its crane overhead.

## Heights

| What | Height (m) |
|---|---|
| Trucks: cab, box top | 3.6, 3.8 |
| Depots: storage decks, walls (roof not walkable) | 3.3, 9 |
| The gate canopy | 6 |
| Harbour Yard's stacks; its crane's beams | 2.6 / 5.2 / 7.8; 11 |
| The block's stacks (1-4 high); the gantry beams | 2.6 to 10.4; 13-14 |
| The STS sill beams | 12-13.6 |
| The ship's deck, hatch covers, forecastle | 12, 12.7, 14.4 |
| The accommodation block's open decks | 14.8, 17.6 |
| The ship's deck stacks (to 3 high) | up to 20.5 |
| The ceiling clip | 28 |

## Lines of sight

- **The street** is the longest line: 180 m east-west. The gate canopy on the axis cuts it in two, and trucks cross it
  all the time. The street is only open while P1 or P2 is live, and the active area cuts it at x 120.
- **The ship's deck** looks down 12 m onto the whole apron. On the apron, cover comes from the hatch covers, the crane
  legs, the trucks under the cranes, and the dead ground at the foot of the hull: the deck's rail hides the 3 m by the
  quay edge from shooters on deck.
- **The ship against Harbour Yard**: from the deck's west end, a 120 m line runs down the yard's quay lane. The screen
  stack at the apron's west end closes it. The ship is also outside the active area until P4 is live.
- **The gantry beams** (14 m) see over the block, the apron's west half and the east third of Harbour Yard. While P4
  is live, that is where A comes from, so the beams are B's strongest perch. They are reached only by a jet from a
  4-high stack, and they are open on every side.
- **The STS sill beams** (13.6 m) see across the deck at about its height. They are the attackers' answer to the
  stern perches.
- Inside the yard, nothing changes.

## Spawns and the active area

Spawns move with the front (`FRONTLINE.md`). Each team spawns behind its side of the live post. The team the front has
been pushed back toward spawns about 45 m from the live post, and the other team about 60-70 m away. Both distances
are walking distances. Each spawn area has eight points, as in Harbour Yard.

Only the live post's sector and its neighbours are open. Outside that **active area** the link weakens (see
`FRONTLINE.md`), so ten players are never spread over 25,000 m².

| Live post | A spawns | B spawns | Active area |
|---|---|---|---|
| P1 Depots | the verge behind the sheds (y -58 to -51), about 45 m | the street's two ends, on the verges (x -12 to -2 and x 107-117, y -17 to -12), about 60 m | Depots, the street west of x 120 |
| P2 Gate | inside both depots, by the docks, about 45 m | Harbour Yard's east strip (x 94-104), out through the south-east gate, about 70 m | Depots, street, Harbour Yard |
| P3 Yard (start) | Harbour Yard's west strip, 47 m | Harbour Yard's east strip, 47 m | Harbour Yard only: the team deathmatch map as it is |
| P4 Block | the yard's warehouse, out through its east roller door and the east gate, about 65 m | the apron under STS West (x 140-170, y 46-60), about 45 m | Harbour Yard, the block, the apron west of x 175 |
| P5 Ship | the apron's west end, behind the screen stack (x 112-130, y 46-60), about 65 m plus the climb | the deck's bays 5-6 (x 208-230), about 45 m | The block, the apron, the ship |

Each spawn has a screen against the live post: the sheds for A at P1 and P2, the yard's screen stacks for P3, the
warehouse walls for A at P4, the screen stack for A at P5, the STS legs and the hatch covers for B at P4, and the deck
stacks for B at P5. No spawn can see the live post's zone.

## Players

- **Today's cap is 10 players** (`net.ron` `max_remote_clients: 9`, plus the host), and the team deathmatch rules stop
  at 10. Harbour Yard's card says 12, but the netcode cap still holds it to 10.
- Harbour Front plays at **5v5** because only two or three sectors are open at once.
- **6v6 to 8v8** is the target. 8v8 needs `max_remote_clients: 15` and costs the host about 7 Mbit/s of upload at 30
  snapshots a second, or 14 Mbit/s at 60 (`net.ron` `upload`: 120 bytes a player, 64 a packet; the lobby warns above 5).
  That decision belongs to the mode (`FRONTLINE.md`, open questions).

## How it would be built

- A new map, `harbour_front` (`vetf_sim::maps::harbour_front`). It calls Harbour Yard's builder unchanged, opens the four
  fence gates in the bounds, and adds the five new sectors as tagged brushes. Its art follows Harbour Yard's rule: each
  piece is drawn inside its own collision box, and a test checks it.
- It reuses the kit's parts: `container`, `sawtooth_shed`, `ship`, `sts_crane`, `truck`, `quay_wall`, `bollard`. The ship
  and the STS cranes get collision for the first time.
- `maps::scripted_at` gets a second map: the yard crane plus the gantries, the STS spreaders and the trucks.
- Its card goes in `maps.ron` with `modes: ["frontline"]`. Team deathmatch would be too spread out on it.
- Lighting: `lighting.ron` `default`, as Harbour Yard. Ink and cel only, like the yard.

## Questions for the user (map)

- **Should Harbour Yard's own yellow crane load trucks too?** It would need a truck lane through the yard's stacks,
  which changes the team deathmatch map. The proposal keeps the yard as it is, and the block's two gantries load the
  trucks instead.
- **Trucks: push only, or can they hurt?** This is the same question as in `FRONTLINE.md`. Push only is the proposal.
- **The two depots move** to mirror each other on the axis, and the block replaces part of the east yard. Should Harbour
  Yard's scenery follow, so both maps show the same port?

## What to watch in playtests

- Do trucks read as an active harbour, or as an annoyance? Is 6 too many, or too few?
- Does anyone get stuck against a truck or under a spreader?
- Is the ship too strong a last stand? The gangway and the two crane beams are the only ways up.
- Is the street's long line a problem, even with the canopy and the trucks?
- Are the spawn distances right? If a team takes a post and loses it straight back again and again, the 45 m against
  65 m catch-up is too strong.
