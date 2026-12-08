# The fleet: the folded ship, linked bases, mission worlds and the copy bay (design proposal)

DIRECTION_LOG 61 ("the fleet": the user's ideas, not decided), plus the user's base-builder answers sent through the
coordinator on 2026-12-08 (below, "the user's base rules"). The user's ideas, condensed: the ship folds space around
and inside itself (the lore's FTL; the inside is bigger than the outside, so upgrades never make it look derelict:
"like the vault in Foundation", a clean monolith); several linked ships as a small base builder; a base lands on a
planet while the player is away (or stays in space with a later upgrade) and can be raided by humanoids or robots, later
by players; unlimited bases, each steeper to get; bases mine certain minerals on certain planets after a site is
cleaned; procedurally generated clean-up missions; alien-looking mission worlds with simple biomes, whose enemies are
native creatures or robots; a building that runs several mind copies at once to bring back random parts.

**The user's base rules (decided, 2026-12-08):**
1. Like Galaxy Life, with turrets and other defences.
2. No build timers: building is gated by resources only. No hard limit per kind of building.
3. Some buildings interact and must be within a range of each other.
4. The main building sets how big the base's area is; upgrading it grows the area.
5. Logistics by drones between buildings, or by roads the player lays (open: question 6).
6. Camps train troops. Troops defend the base, and later raid other bases (PvE first, PvP later).

**Status: a proposal.** Only DIRECTION_LOG and the six base rules above are fixed. Every number is a placeholder and
names the RON file it would live in (all under `game/assets/data/fleet/` unless said otherwise). Nothing here is
built. The questions are in section 16. Names follow `CANON.md`; new names are marked *new* in section 15.

Builds on: `LORE.md` and `CAMPAIGN_LORE_BIBLE.md` (the link, the last burst, beam stations, rime glass, House Aumbry,
the _Small Hours_, PELL, splinters and the Unlinked); `ECONOMY.md` (marks, the workshop on the ship, the 44 raid items,
`economy_flow`); `INVENTORY.md` (the stash, link levels, free runs); `CAMPAIGN.md` 6 (the objective catalogue);
`ENEMIES.md` and `machines.ron` (the machine framework); `BUILDER_MODE.md` (the blockout format); the five new maps'
BUILD_NOTES (how code-built maps prove reachability); `FRAME_UPGRADES.md` (DL 61; being written at the same time:
this file only uses "frame parts" and "frame upgrades" as that doc's words).

Original only. Galaxy Life, Satisfactory, Factorio, Helldivers and Foundation are mood words the user used, never
sources: no names, layouts, units or numbers are taken from them.

## 0. In short

- **The fold** is how the Housefleets travel and live: space creased like a page so two far places touch. Turned
  inward it tucks rooms into a hull's seams. The _Small Hours_' outside never changes; each upgrade adds a **fold**, a
  room behind a seam in the same hall (section 2-3).
- **The ship is the hub again**, but optional: the 2D menus stay the way in (DL 27); WALK THE SHIP puts you in the
  **Seam Hall**, and every fold room's station opens the same 2D screen. Each new room is a visible reward.
- **A base is a hull folded out of the _Small Hours_.** It lands on a claimed site, unfolds its buildings onto the
  ground, and folds them back in when it lifts. Every new hull thins the mother's fold, which is why each one costs
  more (the lore reason for the cost curve).
- **The base builder is a top-down grid, Galaxy Life-style** (rule 1): a main building (the **hull**) whose level sets
  the area (rule 4), producers, storage, power, defences, troop camps. Building costs resources only, no timers and no
  per-kind limits (rule 2). Range synergies between buildings make the layout matter (rule 3). Drones carry goods
  between buildings, inside drone hubs' range (rule 5; recommended over roads).
- **Every base is also a real 3D place**, generated from the grid with the builder kit, so you can walk it, and a raid
  on it can be an FPS mission on your own layout.
- **Troops** are drone frames trained at camps from resources and frame parts (rule 6). They defend, and they raid PvE
  targets as a top-down battle on the target's grid. An FPS raid is the other way in, with troops as AI squadmates.
- **Landing sites** set the threat, the attackers and the minerals. **Offline raids** are resolved on your PC from the
  site, your layout and your garrison, with a report and wrecks to salvage. Losses are capped; nothing in the stash is
  ever at risk. **PvP raids come last and are opt-in.**
- **Mission worlds** are procedurally stitched from hand-made chunks of six alien biomes, with world modifiers, the
  campaign's objective engine and the maps' reachability tests. Clearing a site claims it for a base.
- **The copy bay** sends mind copies on free runs while you are away; each run brings back a random frame part. The
  link's bandwidth caps how many run at once, so link levels matter twice.
- **Raids stay the source of strength.** Bases make bulk resources and commons, never guns, halo cores, ammo above
  STD or anything Epic and up. Higher building levels need raid-only items (section 11).

## 1. Principles

1. **A second layer, not a second game.** The base builder is a screen and a set of rules, not a 3D factory sim. It
   feeds the extraction loop and is fed by it.
2. **No waiting for its own sake** (rule 2). Progress is paced by production, storage caps, costs and upkeep, never by a
   build timer. What runs in real time is what is really happening somewhere: production, a copy's run, an attack.
3. **One engine both ways.** The same grid battle resolves an offline attack on your base and a troop raid you send.
   The same objective engine (`vetf_sim::objectives`, ECONOMY 8.2) runs campaign missions, contracts and mission worlds.
   The same builder format describes maps, bases and chunks.
4. **Losing is never ruin.** Offline raids take a capped share of stored resources and disable buildings until a cheap
   repair. They never destroy a building, a hull, or anything in the stash or on the ship.
5. **Readable at a glance.** A base reads from the grid: ranges show as rings, synergies as lines, drones as dots.
6. **Serverless** (INVENTORY 15, ACCOUNTS): the fleet lives in each player's save. Offline time is simulated on the
   owner's PC from seeds and the PC clock, like ECONOMY's ship-time crafts. PvP needs only a layout snapshot.
7. **Every number is data**, checked by tests, tuned by a `fleet_flow` simulation (section 12).
8. **Flat and procedural art only.** No image-to-3D. Buildings, creatures and terrain are built in code or with the
   builder kit, in ink and cel.

## 2. The lore: folding

Plain terms, original to this game. To be added to `CAMPAIGN_LORE_BIBLE.md` 6 if the user accepts it.

- **What a fold is.** Space can be creased. Fold a sheet of paper so two far dots touch, and a pin through both joins
  them. A House ship does that with space: it creases the way ahead so where it is and where it is going lie against
  each other, and it steps across the crease. That is the Housefleets' only way between stars. There is no engine
  glow and no streak of light: the ship is here, the crease closes, it is there.
- **What holds a crease.** A crease wants to spring flat. It is held by a **lock**, the same kind of lock that holds a
  frame on the link. Rime glass holds a lock (lore bible 3), which is why the House seeded it and why every beam coil is
  made of it. A House ship's hull is lined with grown, refined rime glass: **fold glass** *(new)*.
- **Folding inward.** The same crease, turned inward and kept small, tucks a room into the seam of a wall. From outside
  the hull is the size it always was. Inside, every seam opens onto a room that is bigger than the wall it sits in.
  Each **fold** is one room held by its own share of the hull's fold glass. A House ship grows by folding, so its
  outside stays a clean, quiet shape for its whole life (the user's "clean monolith").
- **What a fold costs.** A fold holds while the hull's lattice has glass to spare. More rooms, more glass. A new hull
  folded *out* of a ship (a base) takes a large share at once, and every hull folded out leaves the mother's lattice
  thinner, so the next one needs more (the base-count curve, 5.9).
- **Why a base lands.** A fold drifting with no mind aboard slowly unfolds. A hull without a mind holds its folds by
  setting down and pinning its lattice to a planet's mass. On the ground it can open its folds outward: its rooms
  unfold onto the surface around it as buildings. That is a base. Lifting off folds them all back in.
- **Staying in space** takes a **HOLDFAST** *(new)*: a ring of fold glass that holds the folds with no planet under
  them. It is expensive glass, which is why it comes mid to late (7.2).
- **Why copies and not the player.** A mind can only be on one line at a time. A copy (a splinter) can run a second
  frame at the same time. The copy bay is the House's old, uneasy habit of sending splinters to do the dull work
  (section 10). It also feeds the Unlinked: some splinters never come home.
- **Where the mission worlds are** (proposal; question 4): the **Reach** *(new)*, the Pair's outer worlds and the
  nearest stars, one or two creases away. The colony never lived there, but its uncrewed claims did reach some of the
  Pair's worlds (slow freighters, beam relays), and CAIRN's machines still guard them. Beyond the Pair, worlds have
  only their own life. All of them are alien: the hand-made maps are the 2060 colony; the generated worlds are not.

## 3. The ship and its folds

**The look** (question 2): the outside is a **monolith**: one smooth slab, bone-white with a faint lilac sheen, one
thin seam line round its waist that glows when it folds or launches a pod. No greebles, no guns (DL 23: a home, not a
gunship). It shows in cutscenes and on the star map only (DL 25: the outside need not match the inside). The tug's
old concept (DL 23) can be what sits inside the fold: the drop deck still looks like a lived-in tug's belly.

**The inside** is the **Seam Hall** *(new)*: one calm, round hall about 18 m across, with a skylight showing the planet
the ship is over (the painted sky DL 27 asked for). Sixteen **seam slots** line its wall. A slot with no fold is a
faint line in the panelling. A new fold opens its seam: the line splits, light comes through, and the room is there.
The hall never grows. Walking the ship is optional (DL 27): WALK THE SHIP from the main menu, ESC from anywhere opens
the console, every station opens its 2D screen (DL 23's "one console UI with two ways in").

**The folds** (`fleet/ship.ron` `folds`; costs are proposals, paid at once, no build time):

| # | Fold | What it does | Opens with | Cost to open |
|---|---|---|---|---|
| 1 | **CRADLE** | Where the mind lies on the line: the link level, the link pocket, the respawn after a death (the last burst lands here). | at the start | – |
| 2 | **LOCKER** | INVENTORY and PRESETS (INVENTORY.md). | at the start | – |
| 3 | **CHART ROOM** | The star map: PLAY (maps by body), the Reach's mission worlds, the FLEET map of your bases and sites. | at the start | – |
| 4 | **DROP DECK** | The pod bay; launches play the 3-4 s pod film (DL 23). Friends in your lobby stand here. | at the start | – |
| 5 | **COMMS** | Friends, traders (ECONOMY 4: TRADERS is a call, not a room), contracts board. | at the start | – |
| 6-12 | **The workshop folds**: REPAIR BAY, BENCH, PRESS, GROW TANK, FABRICATOR, RACKS, UPLINK | ECONOMY 5.2's modules, one room each. Building a module opens its fold; its levels add machines to the room. | ECONOMY's costs | ECONOMY's costs |
| 13 | **FRAME WORKS** | The frame constructor (LORE, DL 61): frames, frame upgrades from frame parts (FRAME_UPGRADES.md). Troop upgrades too (6.4). | first free run home | 2 000 mk + 6 SCRAP PLATE |
| 14 | **COPY BAY** | Copies on free runs while you are away (section 10). | FRAME WORKS | 4 000 mk + 2 LINK CAPACITOR + 2 CONTROL BOARD |
| 15 | **HULL FOLD** | Where new base hulls are grown and folded out (5.9). Its room shows your fleet as small models. | phase 4 | 1 COIL FRAGMENT + 3 000 mk |
| 16 | **GALLERY** | Trophies: boss wrecks' plates, claim flags, a pressed specimen from each biome. Cosmetic. | first boss kill | free |
| – | **LOG** | Match history (DL 23's ship's log) is a console in the hall, not a fold. | | |

- **Fold costs are paid at once** (the user's rule 2, applied to the ship too). ECONOMY 5.2 gives workshop modules a
  build time ("takes ship time"); this proposal drops that build time for the modules but keeps crafts on ship time,
  as decided (question 3).
- **A fold room is built like a base building** (5.10): a small builder-kit interior with a few code-built props,
  so one kit serves both.
- **Ship rooms cost glass in lore but not in play.** The ship's own folds have no fold-glass cost; fold glass is spent
  on hulls, HOLDFASTs and the hull level (5.2). One rare gate is enough.

## 4. The fleet: linked hulls

- **A base is a hull**: a small ship folded out of the _Small Hours_, linked to it, run by a simple hull mind (no
  copy, no player: a tool like a drone's brain). It lands on a **claimed site** (section 7) and unfolds.
- **The fleet** is the _Small Hours_ plus every hull. The **FLEET** tab (in the CHART ROOM, or from the main menu)
  shows them on a map of the bodies and the Reach, each with its site, level, stock, garrison and last report.
- **One shared ledger for bulk resources** (8.1): what any base makes goes into one fleet total, like marks. Storage
  is the sum of every base's silos plus the ship's hold. This keeps the screen simple (no hauling between planets).
- **Per account** (question 15): the fleet belongs to the account's career, in `stash.ron` (ECONOMY 8.4's one atomic
  file), and moves with the account (ACCOUNTS.md). Frames are bodies, not characters, so there is nothing else to tie
  it to.
- **Moving a base:** LIFT folds it up (free); LAND on another claimed site (a small ORE cost). The layout is kept
  relative to the hull; buildings that no longer fit the new site's deposits or edges sit in **storage** until placed.
- **Unlimited bases** with a steep curve (5.9). The first base is the HULL FOLD's first hull.

## 5. The base builder

### 5.1 The grid

- **Top-down grid, from the menu** (FLEET → a base → BUILD), quick and readable. Mouse first, controller later.
- **Cells are 4 × 4 m** in the 3D base (5.10). The site's area is a square of cells centred on the hull.
- **Footprints** are whole cells (1×1 to 4×4). Buildings can't overlap. Drones fly, so nothing needs a path between
  buildings (5.5), but **troops and attackers walk**: walls and buildings block them, and that is the defence puzzle.
- **Deposits** are fixed cells on each site (3-8 per site, by its richness), drawn as coloured patches. Drills go on
  deposits. This is the site's own layout puzzle.
- **Placing, moving, storing:** place and move are free and instant. STORE puts a building back into the hull (free).
  SELL does not exist (nothing to farm); DISMANTLE refunds 50 % (`fleet/bases.ron` `dismantle_refund`).
- **Range rings** show while placing: synergies (5.4), drone hubs (5.5), turret reach, camp rally. Lines link a
  building to every partner in range, green if the synergy is on.

### 5.2 The main building: the hull

The hull is the base's main building (rule 4). It holds the hull mind, a small store, a little power, and the
garrison's spawn. Its level sets the **area** and the highest level any other building can reach (a level cap, not a
count cap: there is no per-kind limit, rule 2).

| Hull level | Area (cells) | Area (m) | Max building level | Hold | Power | Upgrade cost (`fleet/bases.ron` `hull_levels`) |
|---|---|---|---|---|---|---|
| 1 | 14 × 14 | 56 m | 1 | 1 000 | 10 | (the hull) |
| 2 | 18 × 18 | 72 m | 2 | 1 500 | 14 | 1 500 ORE |
| 3 | 22 × 22 | 88 m | 3 | 2 200 | 18 | 4 000 ORE + 600 CRYSTAL |
| 4 | 26 × 26 | 104 m | 4 | 3 000 | 22 | 9 000 ORE + 1 500 CRYSTAL + 1 FOLD GLASS |
| 5 | 30 × 30 | 120 m | 5 | 4 000 | 26 | 18 000 ORE + 3 000 CRYSTAL + 2 FOLD GLASS + 1 COIL FRAGMENT |
| 6 | 34 × 34 | 136 m | 6 | 5 500 | 30 | 34 000 ORE + 6 000 CRYSTAL + 3 FOLD GLASS + 2 SENSOR HEAD |
| 7 | 38 × 38 | 152 m | 7 | 7 500 | 34 | 60 000 ORE + 11 000 CRYSTAL + 4 FOLD GLASS + 1 RIME SEED |
| 8 | 42 × 42 | 168 m | 8 | 10 000 | 40 | 100 000 ORE + 20 000 CRYSTAL + 6 FOLD GLASS + 2 COIL FRAGMENT |

The hull is 4 × 6 cells at every level. Its upgrades from level 4 need raid-only items: that is the raid tie (11).

### 5.3 Buildings

Costs are level 1. Each level costs `cost × 1.6^(level-1)` (`fleet/bases.ron` `level_mult: 1.6`), and from level 4
adds one raid item named in the data (SALVAGE or RECORDS). Paid at once; the building works at once. **No count limit
per kind:** the limits are area, power, deposits and cost (question 7 asks about a soft limit).

**Production and storage**

| Building | Size | Power | Cost (L1) | Does | Output (L1, per hour; ×1.4 a level) |
|---|---|---|---|---|---|
| **DRILL** | 2 × 2 | -2 | 300 ORE | Mines the deposit under it: ORE, CRYSTAL or the site's specialty (8.2). Must stand on a deposit. | 40 × site richness |
| **GREENHOUSE** | 3 × 3 | -2 | 250 ORE | Grows RESIN on any site (slower than a resin deposit). | 20 |
| **REFINERY** | 3 × 3 | -3 | 600 ORE + 100 CRYSTAL | Makes FOLD GLASS from RIME SHARDS (raid items) + CRYSTAL; and raises nearby drills' yield (5.4). | 1 FOLD GLASS per 4 RIME SHARD + 400 CRYSTAL |
| **FOUNDRY** | 3 × 3 | -3 | 800 ORE + 200 RESIN | Makes common MATERIALS into the stash: FASTENER TIN, SPRING SET, POLYMER PELLETS, SOLDER REEL (ECONOMY 2.3). Commons only, capped per day. | 1 item per 150 bulk; cap 12 a day per base (`foundry.daily_cap`) |
| **SILO** | 2 × 2 | 0 | 200 ORE | Storage for ORE, RESIN and CRYSTAL. | +1 500 cap (×1.6 a level) |
| **GENERATOR** | 2 × 2 | +8 | 400 ORE | Power. On ash and glass worlds +25 % (heat and sun). | – |
| **RELAY MAST** | 2 × 2 | -2 | 500 ORE + 150 CRYSTAL | +1 link bandwidth for the fleet (10.2); copy annexes need one in range. | – |
| **COPY ANNEX** | 3 × 3 | -4 | 1 200 ORE + 300 CRYSTAL + 1 LINK CAPACITOR | +1 copy slot, within bandwidth (10.2). | – |
| **SALVAGE YARD** | 3 × 3 | -1 | 400 ORE | Collects attackers' wrecks after a defence into SCRAP PLATE and, from clean wrecks, SALVAGE items (ECONOMY 2.3). Without it you must walk the base to pick them up. | – |
| **REPAIR DOCK** | 2 × 2 | -2 | 500 ORE + 100 RESIN | Repairs disabled buildings and walls in its range for free after a raid. | – |

**Defences** (rule 1; a site's attackers decide which matter, 7.3)

| Defence | Size | Power | Cost (L1) | Does | Good against |
|---|---|---|---|---|---|
| **WALL** | 1 × 1 | 0 | 20 ORE | Blocks walkers; HP 400 (×1.5 a level). | everything that walks |
| **GATE** | 1 × 2 | 0 | 60 ORE | A wall your troops pass. | |
| **WARD POST** *(new)* | 1 × 1 | -1 | 300 ORE | A gun turret, reach 7 cells (28 m), fast single shots. From L3 it needs a PICKET BARREL. | creatures, frames |
| **MORTAR NEST** | 2 × 2 | -2 | 700 ORE + 200 CRYSTAL | Splash, reach 4-11 cells, can't hit inside 4. | swarms, packs |
| **FLAK MAST** | 1 × 1 | -1 | 400 ORE + 100 CRYSTAL | Hits flyers only (LOOKOUTs, drones, gliding natives), reach 9. | flyers |
| **BEAM POST** | 1 × 1 | -3 | 900 ORE + 300 CRYSTAL + 1 LENS BLANK | A long, slow, heavy beam, reach 10. | heavies, plated machines |
| **EMP TRAP** | 1 × 1 | 0 | 150 ORE | Hidden; stuns machines that step on it (ENEMIES B1's EMP). Rearms after a raid. | machines |
| **SPORE TRAP** | 1 × 1 | 0 | 150 RESIN | Hidden; a gas haze that slows and hurts creatures. | creatures |
| **SENSOR MAST** | 1 × 1 | -1 | 250 ORE | Spots: turrets in its range hit harder (5.4); warns of a coming attack (7.4). | |
| **SHIELD PYLON** | 2 × 2 | -4 | 1 000 ORE + 400 CRYSTAL + 2 RIME SHARD | A rime-glass dome over buildings in range: it takes damage first and recharges between raids. | breaching |
| **KENNEL** | 2 × 2 | -2 | 600 ORE + 2 HOUND SERVO | 2 reprogrammed HOUNDs that chase attackers in range and come back. | everything, early |

**Troops** (section 6): **CAMP** (3 × 3, -2 power, 500 ORE: bunks for troops) and **TRAINING YARD** (3 × 3, -2 power,
800 ORE + 200 RESIN: unlocks troop kinds). Both in `fleet/troops.ron`.

### 5.4 Synergies: buildings within range (rule 3)

A synergy is on when the two buildings' nearest cells are within the range (in cells, Chebyshev distance: a square
ring, easy to read on the grid). Each building gets each kind of bonus once, however many partners are in range, so
spamming a pair doesn't stack. Numbers in `fleet/bases.ron` `synergies`.

| Pair | Range | Gives |
|---|---|---|
| DRILL + REFINERY | 4 | The drill's yield +20 %. |
| DRILL + SILO | 3 | Drones skip a trip: the drill's yield +10 % (it never stalls on a full hopper). |
| GREENHOUSE + GENERATOR | 3 | Waste heat: RESIN +25 %. |
| FOUNDRY + REFINERY | 4 | Foundry costs -20 %. |
| SENSOR MAST + any turret | 5 | The turret's damage +25 % and reach +1. |
| SHIELD PYLON + any building | 4 | Covered (5.3). |
| REPAIR DOCK + any building or wall | 6 | Repaired for free after a raid; without, a repair costs 10 % of its price. |
| COPY ANNEX + RELAY MAST | 6 | Needed: an annex with no mast in range does nothing. |
| CAMP + TRAINING YARD | 5 | Training costs -15 %. |
| CAMP + any defence | 6 (the camp's rally ring) | Troops from that camp defend inside the ring first (6.3). |
| KENNEL + SENSOR MAST | 5 | The hounds start their chase earlier (+2 cells). |
| DRILL + COPY ANNEX | 2 | **A penalty:** drills shake; the annex's copies come back with a part 10 % less often. |

The penalty pair exists so a dense block of everything is not always right. One is enough to start (question 8).

### 5.5 Logistics: drone hubs (rule 5, recommended; question 6)

- **A DRONE HUB** (2 × 2, -1 power, 300 ORE) has a range ring of 8 cells (×1 per level up to 12). Every producer and
  store must be inside **some** hub's ring, or it stalls when its small internal buffer is full (2 h of output).
- **Hubs chain:** two hubs whose rings overlap share their network. The hull counts as a hub with a 6-cell ring.
- **Drones are visible** in the 3D base and as dots on the grid: small, flat-coloured carriers that fly between
  buildings. They are targets in a raid: a hub that is disabled stalls its ring until repaired.
- **Why drones and not roads:** roads take space and turn the base into a routing puzzle (a factory game, which
  principle 1 rules out). Drone rings fit the range rule the user asked for in rule 3, keep the grid clean for walls
  and turrets, and read as one ring per hub. **The mix:** paths can be laid as cosmetic paint (no rule), so a base
  can look tidy.

### 5.6 Power

A fleet-free, per-base number: generators give, buildings take (the Power column). With less power than needed,
every building works at `given / needed` (never zero). The hull gives some (5.2). Shown as one bar on the BUILD
screen.

### 5.7 Resources and production

- **Bulk resources** are ledger numbers, not stash items: **ORE**, **RESIN**, **CRYSTAL** (and **FOLD GLASS**, a
  small count). They never take stash space and are never carried into a raid. Section 8 has where they come from.
- **Production runs on the PC clock**, like ECONOMY's crafts: when you open the game, the time since the last save is
  simulated for every base (production, upkeep, attacks: 7.4), in order, from the bases' seeds.
- **Caps:** production stops when the fleet's storage is full. The storage target: a fleet whose silos match its
  drills fills in **about 16 hours** (`fleet/bases.ron` `fill_target_h`, a tuning goal checked by `fleet_flow`). That
  is the "come back" pull without a daily login: a day away wastes only a little.

### 5.8 Pacing without build timers, and upkeep

Nothing waits on a timer (rule 2). What paces progress instead:

| Pace | How |
|---|---|
| **Production rates** | Every cost is hours of output. A level-L building costs about `6 × 1.6^(L-1)` hours of a matched base's production (the `fleet_flow` target). |
| **Storage caps** | You can't save up beyond your silos, so big costs need storage first (and storage is what attackers take). |
| **Level costs** | ×1.6 a level for buildings, steeper for the hull (5.2). |
| **The hull level cap** | No building above the hull's level; the hull from level 4 needs raid items. |
| **Raid-only items** | From level 4, buildings and the hull need SALVAGE, RECORDS or RIME items found in raids (ECONOMY 2.3). |
| **The base-count curve** | Each new hull ×1.75 (5.9). |
| **Upkeep** | Per base, rising with fleet size (below). |
| **Attacks** | They take a share of what is stored, and they cost troops (7.4). |

**Upkeep** (`fleet/bases.ron` `upkeep`): each base costs `4 × (bases - 1)` CRYSTAL an hour, so one base is free, two
cost 4 each (8 an hour), four cost 12 each (48), eight cost 28 each (224). Unpaid upkeep (CRYSTAL at 0) halves every
base's production until it is paid. Nothing is ever destroyed by upkeep.

**What there is to come back to** (the offline loop without timers): silos near full; the attack report with wrecks to
salvage; troops to rebuild; copies home with parts (copy runs are runs, not builds, so they take real time: 10.3);
a survey that found a richer site; enough stock for the next level or hull.

### 5.9 The base-count cost curve

Every new hull is grown in the HULL FOLD. Hull `n` (the n-th base) costs `1.75^(n-2)` times the second's
(`fleet/bases.ron` `new_hull: (ore: 12000, crystal: 2000, mult: 1.75)`), plus `n - 1` FOLD GLASS and a claimed site.

| Base | ORE | CRYSTAL | FOLD GLASS | Upkeep each (CRYSTAL/h) | Rough time at a matched fleet (`fleet_flow` target) |
|---|---|---|---|---|---|
| 1 | free (phase 4's first hull) | | | 0 | – |
| 2 | 12 000 | 2 000 | 1 | 4 | 2-3 days |
| 3 | 21 000 | 3 500 | 2 | 8 | 3-4 days |
| 4 | 36 750 | 6 125 | 3 | 12 | 4-5 days |
| 5 | 64 300 | 10 700 | 4 | 16 | about a week |
| 6 | 112 500 | 18 750 | 5 | 20 | 1-2 weeks |
| 7 | 197 000 | 32 800 | 6 | 24 | 2 weeks |
| 8 | 344 600 | 57 400 | 7 | 28 | 3 weeks |

No cap: base 12 is possible, just far (about 3.2 million ORE). Each base adds production, so the time per base grows
slower than the price; upkeep and FOLD GLASS (raid-fed, 8.3) keep it from running away. Question 9.

### 5.10 Every base is also a 3D place

- **The grid generates a builder layer.** Each building kind and level is a **prefab**: a small placements document in
  the builder format (`BUILDER_MODE.md`: box, wall, ramp, stairs, wedge, cylinder; paints) plus a few code-built props
  (a drill head, a dome, drones), in `game/assets/fleet/prefabs/<building>_<level>.ron`. The base is the prefabs at
  their cells, the hull at the centre, walls joined cell to cell, on the site's ground.
- **The site's ground** is a flat pad the hull presses when it lands (the area) inside a ring of the site's terrain: on
  a mission world, chunks of its biome (9.2); on a colony body, a ring from a small set of hand-made surrounds (snow
  field, red mesa, reef shelf, meadow).
- **WALK THE BASE** from the FLEET tab drops you by pod onto the pad (no risk: no attackers, nothing to lose). You walk
  the base, collect wrecks by hand, look at it. The GALLERY's trophies can stand in a plaza.
- **The same layer is the FPS map** of a live defence (7.5) or of someone else's raid on it (7.7). The tests that
  check maps check it too (9.6): the hull reachable from every edge spawn, every turret standing on ground, no gap
  under a wall.
- **The builder (F8) does not edit bases:** the grid is the editor, so a base can never be put in a state the grid
  can't show.

## 6. Troops and camps (rule 6)

### 6.1 What a troop is (lore)

A troop is a **drone frame** *(new)*: a cheap body on a narrow link, run by the hull mind (no copy, no splinter, no
mind of its own). That keeps the copy bay's ethics apart and fits the robot world. Its body is built from resources
and frame parts at the FRAME WORKS' pattern, so the troop roster reuses the frame constructor's parts.

### 6.2 The troop kinds

Costs are per troop at level 1 (`fleet/troops.ron`). **Bunks** is camp space (a CAMP holds 10 bunks at L1, +4 a
level). Upgrading a kind's level is done once at the FRAME WORKS (6.4) and applies to all of that kind.

| Troop | Bunks | Cost | Body | Role in defence | Role in a raid |
|---|---|---|---|---|---|
| **SCRAPPER** | 1 | 40 ORE | a scrap robot with a claw (SCRAP CLAW's family) | fast melee, blocks a gap | fast melee, goes for the nearest building |
| **RIFLE** | 2 | 90 ORE + 10 RESIN | a basic legged frame with a Mako-class gun | holds the rally ring | general fighter |
| **BREACHER** | 4 | 220 ORE + 40 CRYSTAL | a stocky work-frame with a ram (C3's look) | – (defence: slow, tanky) | goes for walls first |
| **SPOTTER** | 2 | 120 ORE + 30 CRYSTAL | a hover drone (H2's egg core, small) | marks attackers: turrets in range +15 % | marks turrets: troops hit them +25 % |
| **MENDER** | 3 | 160 ORE + 60 RESIN | a slim frame with a repair arm | repairs troops and walls in its ring | repairs troops |
| **HOUNDLING** | 3 | 150 ORE + 1 HOUND SERVO | a reprogrammed HOUND | chases, like the KENNEL's | fast flanker, goes for turrets |
| **LONG GUN** | 4 | 260 ORE + 60 CRYSTAL + 1 LENS BLANK | a tall frame with a rail rifle | hits heavies from range | outranges turrets |

Seven kinds to start; four (SCRAPPER, RIFLE, BREACHER, SPOTTER) in the first troop step (14). Bodies are built in code
from the player frames' parts and the machine kit, in flat colours: no new character modelling.

### 6.3 Training

- **Training is instant and paid** (recommended; question 10): pick a kind, pay, the troop is in its camp. Camps cap
  the army by bunks, so the army is paced by camp space and cost, and every troop lost is a cost again.
- **No troop upkeep.** Losses are the sink.
- **Where they defend:** each troop belongs to a camp; in an attack it fights inside its camp's rally ring (6 cells)
  first, then wherever the attackers are going. A troop killed in an offline defence is gone; one that lives heals.

### 6.4 Troop levels

A kind's level (1-5) is raised at the FRAME WORKS with frame parts and resources: `level × 2` frame parts of a matching
kind (FRAME_UPGRADES.md's parts: legs for SCRAPPERS and HOUNDLINGS, arms for RIFLES, cores for BREACHERS...) plus
`600 × 1.6^(level-1)` ORE. Each level: +15 % HP and damage (`fleet/troops.ron` `level_step`). This is the main place
frame parts go besides frame upgrades, so free runs and the copy bay feed the army.

### 6.5 Troop raids (PvE first)

- **Targets** (from the FLEET map): Unlinked camps on the colony bodies, Caretaker claims and native nests in the
  Reach, House Tallage's survey posts later. Each target is a generated grid (a camp's walls and guns) with a level.
- **The battle is top-down**, on the target's grid, with the same rules as an offline defence (7.4), but you watch it
  and play it: drop troops at the edges (a drop line), one SPOTTER call (mark a building), one pull-back. It lasts up to
  3 minutes.
- **Rewards:** bulk resources (a share of the target's store), SALVAGE from machine targets, specimens (8.2) from
  nests; clearing a Reach target can also claim its site (7.1).
- **The FPS way in:** the same target can be raided in person instead: GO IN drops your squad (your kit at risk, as
  in extraction) onto the target's 3D layer. Up to four troops you choose fill the squad's empty seats as AI
  squadmates (the bot brain, ENEMIES part A, REGULAR skill). In person pays more (×1.5 rewards, plus the target's
  loot containers) and risks your kit; troops risk only troops.
- **PvP troop raids** come in phase 7 (7.7).

## 7. Landing sites, staying in space, raids

### 7.1 Sites

A base lands only on a **claimed site**. Sites come from three places:
- **Quiet sites** (threat 0) on Calve's ice shelf and Ochre's mesas, given at the start of phase 4: low richness, no
  attacks. The first base can live in peace (question 11).
- **Colony sites** on Hesper, Lisle, Calve and Ochre, away from the hand-made maps: claimed by a clean-up mission or a
  troop raid on the Unlinked or Caretakers holding them. Attackers: Caretakers and the Unlinked.
- **Reach sites** on the mission worlds: claimed by a CLEAR AND CLAIM mission (9.5). Attackers: natives, plus
  Caretakers where it was a colony claim.

Each site has (`fleet/sites.ron`): a body or world seed, a biome, a **richness** (0.5-2.0), its deposits (cells and
kinds), a **threat** (0-5), an attacker table, and its modifiers (9.4). Higher richness comes with higher threat.

### 7.2 Staying in space: HOLDFAST

- A hull with a **HOLDFAST** (fitted at the hull, from hull level 5: 4 FOLD GLASS + 1 COIL FRAGMENT + 20 000 ORE,
  `fleet/bases.ron` `holdfast`) can **stay in orbit** instead of landing.
- In orbit its buildings stay folded inside and work at **60 %** (`orbit_mult`), and **drills stop** (no ground): an
  orbiting base makes RESIN, runs its foundry, refinery, copy annex and relay, and stores.
- **In orbit nothing ground-based attacks it.** Only flyers (Caretaker LOOKOUT swarms near colony bodies, rarely) and,
  later, PvP raids. So orbit is the safe store and the copy hub; ground is the mine. A player chooses per base.

### 7.3 Who attacks where (PvE)

| Site | Attackers | What they go for |
|---|---|---|
| Colony bodies (Hesper, Lisle, Calve, Ochre) | **Caretakers** (HOUND packs, SKITTER swarms, LOOKOUTs; PLOW and TRESTLE at threat 4-5): CAIRN stops anything that arrives by link, and a landed hull is one. **The Unlinked** (rogue frames with guns): they come for stores. | Caretakers: the hull and the relay mast. The Unlinked: silos. |
| Reach worlds that were colony claims | **Caretakers** in the biome's dust and crust, plus that biome's **natives** | the hull; natives: the nearest building |
| Reach worlds beyond the Pair | **Natives** only; later **House Tallage**'s collector frames (story) | natives: nearest; Tallage: silos and FOLD GLASS |

Attackers' kinds decide which defences matter (5.3's last column), so a site is also a choice of puzzle.

### 7.4 Offline raids: how they resolve

Simulated on the owner's PC, from the base's seed and the clock, in **watches** of 2 hours (`fleet/raids.ron`).

1. **Will one come?** Each watch rolls: `chance = threat × 0.05 × (0.5 + stored / storage)` (threat 3, half full: 15
   % a watch). At most 2 attacks a day per base; after an attack, a **calm** of 12 hours (`calm_h`).
2. **What comes:** a party from the site's attacker table worth `threat × 100 × (1 + hull_level × 0.3)` threat points
   (±20 %), drawn as real units with HP, damage, speed, targets and type (walker, flyer, swarm, heavy).
3. **The battle runs** as a cheap grid simulation at 4 ticks a second for up to 3 minutes: attackers enter from one
   or two edges, path (A*, walls block, breachers attack walls) to their target kind, turrets and troops fight with
   their reach, rally rings and synergies. Pure, deterministic, engine-free (`vetf_sim::fleet::battle`), so it is
   tested like everything else and is the same code as troop raids (6.5).
4. **The result:**

| Result | When | Cost to you | Gain |
|---|---|---|---|
| **REPELLED** | every attacker dead before reaching a target | troops lost | attackers' wrecks: SCRAP PLATE and SALVAGE (clean kills: ENEMIES B1), natives' specimens |
| **HELD** | targets reached but the hull stands | up to 5 % of this base's share of the store; hit buildings disabled | wrecks of those killed |
| **BREACHED** | the hull's HP to 0 | up to 20 % of this base's share (`max_loss`); hit buildings disabled | wrecks of those killed |

- **Never lost:** buildings (disabled only, until repaired: free in a REPAIR DOCK's ring, else 10 % of the price),
  hulls, FOLD GLASS, anything in the stash or on the ship.
- **The report** on next start (or a toast if online): what came, a top-down replay of the battle on your grid
  (attackers as icons, shots as lines, about 30 s at speed), what was lost, the wrecks waiting. A base's tile on the
  FLEET map shows REPELLED / HELD / BREACHED until you read it.

### 7.5 Live defence

- If you are online when an attack is rolled, you get a warning (ten minutes ahead with a SENSOR MAST in range of the
  hull, else two): "HOUNDS MOVING ON <base>". Choose **LET IT PLAY** (the sim resolves it) or **DEFEND** (drop in).
- **DEFEND** is an FPS mission on the base's 3D layer (5.10): your squad (friends can join through the lobby) plus your
  garrison as AI allies, against the attack as real machines or natives, with the campaign's SURVIVE and DEFEND STATION
  objectives on the hull. Turrets fight on their own with the same numbers.
- **Your kit is at risk** as in a raid (or a loaner kit at half rewards, as CAMPAIGN 4.1). Winning in person: no loss
  and **double** wreck salvage. Losing in person costs what the sim would have (never more).

### 7.6 Offline-raid frustration: the answers

Losses capped and never permanent; the calm after each attack; quiet sites with no raids; threat chosen by site, so
raids are opted into by greed; storage is what is taken, so spending is safe; wrecks pay back a good layout; orbit
(7.2) for a safe store; a setting to switch offline attacks off entirely, which also switches off threat sites'
richness bonus (question 12).

### 7.7 PvP raids (last; opt-in)

- **Opt-in per base:** a base flies a **CLAIM BEACON** (a building, free). With it, other players can raid it, and it
  gets **+25 %** production (`fleet/pvp.ron` `beacon_bonus`). Without it, no player can ever raid that base.
- **Troop raids first:** the attacker's troops against the defender's layout and garrison, top-down (6.5), on a layout
  snapshot. Serverless-friendly: friends' games exchange snapshots (grid, levels, garrison, store share) when both are
  online, signed with the account key (ACCOUNTS.md). The defender can be offline. The result goes to the defender's PC
  as a signed receipt the next time both are online; until it arrives the defender loses nothing (the friends-game
  trust model).
- **FPS raids on a player base later still:** the attacker's squad on the defender's 3D layer, defended by its turrets
  and garrison (and by the owner and friends if they are online and accept the alert).
- **Protection:** a **shield** of 24 hours after being raided by a player (`shield_h`); matching only within ±1 hull
  level; at most 10 % of the base's share of the store per raid (`pvp_max_loss`); never stash items.
- **Friends only** at first (the friend list), since there is no server to match strangers.

## 8. Minerals and resources

### 8.1 The bulk resources

| Resource | From | Spent on | Notes |
|---|---|---|---|
| **ORE** | drills on ore deposits (most sites); wrecks | almost everything | the common currency of building |
| **RESIN** | drills on resin deposits (fungal, forest); GREENHOUSES anywhere | greenhouses, foundry, troops, traps | organic: plant and fungus resins |
| **CRYSTAL** | drills on crystal deposits (crystal flats, glass desert, Calve's ice shelf) | defences, upkeep, higher levels, troops | the scarce bulk; upkeep is paid in it |
| **FOLD GLASS** | the REFINERY, from **RIME SHARDS** (raid-only, ECONOMY 2.3: RIMEWELL and others) + CRYSTAL | new hulls, hull levels 4+, HOLDFAST | the raid gate: no FOLD GLASS without raiding |

Bulk resources live in `stash.ron`'s career next to marks. PELL buys bulk at a poor rate (ORE 1 mk, RESIN 2 mk,
CRYSTAL 4 mk a unit, `fleet/minerals.ron` `pell_rates`), capped at **1 500 mk a restock**, so a big fleet can't
replace raids as a money source. Nothing sells bulk.

### 8.2 Specialties: one per biome (stash items)

Each Reach biome has one **specialty** deposit (rare cells on its sites), mined as a stash item, a new **MINERAL**
category beside ECONOMY's six (`economy/items.ron`). And each biome's natives drop a **SPECIMEN** item when killed
clean (a new SPECIMEN category, or part of SALVAGE: question 13).

| Biome | Specialty (item) | Size · stack | Use (never the only input of a top recipe) |
|---|---|---|---|
| Crystal flats | **PRISM SPAR** | 1×1 · 4 | optics recipes as an alternative to LENS BLANK; BEAM POST |
| Fungal lowlands | **SPORE AMBER** | 1×1 · 6 | SEALANT and REPAIR PATCH recipes; SPORE TRAP levels |
| Glass desert | **SUNGLASS PANE** | 1×2 · 2 | GENERATOR levels; a heat-shield frame upgrade input |
| Bone reef | **REEF LIME** | 1×1 · 8 | WALL and SHIELD PYLON levels; HULL PUTTY recipe |
| Living forest | **HEARTWOOD** | 2×1 · 2 | rig and stock recipes (a cosmetic wood finish); MENDER levels |
| Ash world | **CINDER IRON** | 1×1 · 6 | AP I rounds at the PRESS (instead of SKITTER LEGS); BREACHER levels |

### 8.3 Where it all goes in the economy

- **Bulk → the fleet.** ORE, RESIN and CRYSTAL build bases and troops. Only a trickle becomes marks (PELL's capped
  rate) or stash commons (the FOUNDRY's daily cap).
- **Raids → the fleet's gates.** FOLD GLASS needs RIME SHARDS; building levels 4+ need SALVAGE or RECORDS; troop
  kinds need HOUND SERVOS, LENS BLANKS; a hull at 7 needs a RIME SEED.
- **The fleet → raids.** Commons from the FOUNDRY, specialties and specimens for alternative recipes, frame parts via
  the copy bay and troop raids, SALVAGE from defended wrecks. All of it helps a kit; none of it is a kit.
- **Mission worlds** pay bulk, specialties, specimens and MATERIALS (commons and uncommons), never guns, halo cores or
  Epic items (9.5).

## 9. Procedural mission worlds

### 9.1 What they are

Co-op PvE drops (1-4 players, the campaign's lobby and squad rules) onto generated worlds in the Reach. They are where
sites are cleaned and claimed (the user's clean-up missions), and where natives live. They are not PvP and not
extraction raids: no other squads. Your kit is at risk as in a raid (question 14), with a loaner option at half
rewards.

### 9.2 The generator, in plain terms

Everything runs from one **world seed** in `vetf_sim::fleet::worldgen` (engine-free). Host and clients generate the
same world from the seed and the generator's version; only those two go over the wire.

1. **Pick the world:** biome, 0-2 modifiers (9.4), mission type (9.5), size (S: 4 × 4 chunks, M: 5 × 5, L: 6 × 6, of
   64 m each: 256-384 m across). The CHART ROOM shows the world's card (biome, modifiers, threat, pay) before the drop.
2. **Place the set pieces first:** the drop zone, the mission's site (a deposit, a nest, a claim), 2-3 **beacon pads**
   (9.3), and 1-2 optional points of interest, at distances from the mission's rules (the site 150-250 m from the
   drop on M).
3. **Fill the slots with chunks.** Each chunk is hand-made for its biome: a 64 × 64 m heightfield patch plus builder
   pieces and props, with a **socket** on each edge (open, cliff, ramp, shore) and a height at each corner. A chunk
   fits a slot when its edges match its neighbours'. The generator fills slots in a random order and backs up a step
   when a slot has no fit. Edges are blended over 6 m so seams vanish under organic shapes (one reason the worlds are
   alien, not towns).
4. **Scatter:** cover and props by the biome's rules, with a minimum spacing and "cover within 15-25 m of any open
   cell" (the maps' fill rule, RIMEWELL BUILD_NOTES); nothing on routes, pads, spawns or the site.
5. **Lay the play:** enemy spawn zones and lairs (by the biome's enemy table and a threat budget), loot spots
   (MATERIALS, specialties), the mission's objectives.
6. **Check** (9.6). A failed check re-rolls the failing chunk (up to 8 tries), then the whole world with the next
   seed. The seed is shown on the card: a good world can be replayed and shared.

**Where chunks come from:** made with the builder (F8) on a **chunk bench** (a flat test map with a 64 m frame and
edge markers), saved as `game/assets/fleet/chunks/<biome>/<id>.ron` (a heightfield, the builder layer, sockets,
tags such as `deposit_ok`, `nest_ok`). Agents propose chunks as builder proposals, as for maps. A biome needs about
**12-20 chunks and 3-5 set pieces** to feel varied.

### 9.3 Getting out: beacon pads

Up needs a station (DL 43), and the Reach has none. Before the drop the ship sends down **beacon pads** *(new)*: a beam
station folded into a pod. A pad is the campaign's DEFEND STATION (CAMPAIGN 6.3, 7): call it, it warms up while you
hold near it, then beams every frame on it. One pad is always open; others open as the mission goes on. A pad is the
extract; there is no other.

### 9.4 Biomes and modifiers

**Six biomes, each one strong idea** (`fleet/worlds/biomes.ron`). Palettes are flat colours in the ink-and-cel style.

| Biome | The idea | Palette and sky | Terrain shapes | Props (10-20) | Set pieces | Hazard |
|---|---|---|---|---|---|---|
| **CRYSTAL FLATS** | A white salt plain grown through with huge clear crystals. | white, ice-blue, lilac; a pale violet sky, two suns low; thin haze | flat pans, crystal ridges, sinkholes | crystal spires (faceted prisms), shard fields, salt crusts, geodes | a crystal cathedral (a hollow geode), a drowned colony claim | crystals ring when hit, so gunfire carries further (noise × 1.5) |
| **FUNGAL LOWLANDS** | A warm, wet basin of giant mushrooms and spore mist. | ochre, coral, moss green, cream caps; a hazy yellow sky; thick low fog | mud flats, stalk forests, terraces of shelf fungus | stalks and caps, puffballs, shelf fungi, bubbling pools | a ring of giant caps (walkable tops), a sunken drill | spore clouds (a gas haze, 9.4 below) |
| **GLASS DESERT** | Dunes fused to glass by an old sun flare. | amber, honey, black glass, white sand; a hard white sky | glass dunes, sand ridges, glass sheets (slick) | glass arches, fulgurite spikes, half-buried pods | a sunken glass city of natural pillars, an old colony solar farm | glare at noon (bloom), slick glass |
| **BONE REEF** | A dry ancient seabed of white bone-like arches. | bone, rust red, teal water; a deep blue sky | terraces, arches, dry trenches | ribs, arches, tube clusters, shell heaps | a great arch spine, a tidepool basin | tide pools (wading slows) |
| **LIVING FOREST** | A forest that moves: trees that turn toward sound. | deep greens, magenta flowers, gold light shafts; green-gold fog | root ridges, hollows, big trunks | trunks (stocky, DL 32), root arches, flower heads, vines | a hollow giant tree, a clearing ring | slow turning trees (cover shifts on a cycle) |
| **ASH WORLD** | Black ash plains, lava seams and glowing vents. | charcoal, ember orange, grey; a red-brown sky; ash fall | ash plains, basalt columns, cooled flows | vents, columns, slag heaps, ash dunes | a lava causeway, a dead colony foundry | hot ground near seams (damage over time) |

**Modifiers** multiply variety (`fleet/worlds/modifiers.ron`). Each raises the world's pay. Frame upgrades
(FRAME_UPGRADES.md) help with some but are never required: every world is passable without them.

| Modifier | Effect | Pay | An upgrade that helps |
|---|---|---|---|
| **LOW GRAVITY** | gravity × 0.55, longer jumps and falls | +10 % | – |
| **TOXIC AIR** | the frame's seal drains: like LANTERN REEF's deep water (DL 60), `seal_s: 30`, then `shorts_hp_per_s: 2`; it refills in 6 s inside a pad's field or the site's dome | +25 % | the deep seal |
| **STORMS** | whiteouts on a cycle (RIMEWELL's numbers), sight to 30 m for 60-90 s | +15 % | – |
| **NIGHT** | dark world, lit by bioluminescence and your own lights | +15 % | – |
| **HEAT** | jetpack fuel recharges at 60 %; hot ground hurts more | +15 % | the heat shield |
| **RICH SEAM** | double deposits, +1 threat | +30 % | – |
| **SWARM SEASON** | natives ×1.5 | +20 % | – |

### 9.5 Mission types

All built from the campaign's objective catalogue (CAMPAIGN 6.3) as data templates (`fleet/worlds/missions.ron`).

| Mission | Shape | Objectives used | Pays | Length |
|---|---|---|---|---|
| **CLEAR AND CLAIM** (the core) | drop, clear the site, plant the drill, defend it while it runs, extract at a pad | KILL (the site's guards), INTERACT (plant), DEFEND STATION + SURVIVE (the drill, 4-6 min of waves), DEFEND STATION (the pad) | claims the site for a base; bulk; a specialty | 15-25 min |
| **SURVEY** | walk four points and scan, light combat | REACH, UPLINK | reveals 2-3 sites and their richness on the FLEET map | 8-12 min |
| **NEST PURGE** | destroy native nests before they spread | DESTROY, SURVIVE | lowers a claimed site's threat by 1 for a week; specimens | 10-15 min |
| **DEAD CLAIM** | an old colony claim held by Caretakers: power it, pull its cores, ride the ore lift out | INTERACT, RETRIEVE, RIDE | SALVAGE, CRYSTAL, a chance of a COIL FRAGMENT | 15-20 min |
| **HAUL** | escort an ore crawler to the pad | ESCORT, DEFEND STATION | a lot of bulk | 12-18 min |
| **RELIEF** | your own base under attack, played on its layer (7.5) | SURVIVE, DEFEND STATION | as 7.5 | 6-10 min |

### 9.6 Reachability and fairness checks

The same kinds of checks the hand-made maps run (RIMEWELL's `every_extract_is_reachable_from_every_spawn`, LANTERN
REEF's route graph), run on every generated world before the drop, and on **1 000 seeds per biome and mission** in
`cargo test` (a failure rate over 2 % after re-rolls fails the test).

| Check | Rule (`fleet/worlds/checks.ron`) |
|---|---|
| Reach | A flood over the ground (1 m steps, 45° at most, a player's box free) from the drop zone reaches every objective and every pad. |
| Way out | Every objective reaches at least two pads; one pad is always open. |
| Spawn safety | No enemy spawn within 60 m of the drop zone or in its line of sight. |
| Cover | No open cell more than 25 m from cover 1 m or taller. |
| Sight lines | No straight open line over 120 m at eye height except where a set piece allows one. |
| Hazards | Hazard ground (hot seams, deep pools, spore vents) never blocks the only route; toxic-air worlds have a refill within 150 m of every point on the main route. |
| Budget | Enemy threat points within the mission's budget for its tier and squad size (±10 %). |
| Time | Route length at run speed plus objective times inside the mission's length band. |
| Seams | No step over 0.5 m or gap over 0.3 m along chunk edges. |
| Budget (render) | Triangles and props under the biome's budget (`map_perf.ron`). |

### 9.7 Enemies per biome: natives and robots

**How they mix** (question 16): every world has its **natives**; worlds that were colony claims also have
**Caretakers** (CAIRN's machines, the existing roster in the biome's dust and crust), who are the **cross-biome
faction**: they guard claim sites and anything built (pads, drills), while natives own the open ground and the nests.
Natives and machines do not fight each other (it would be noise for little play), but both fight frames.

**Natives reuse the machine framework** (ENEMIES B1, `machines.ron`): a body plus parts with HP and plating, the same
senses, the same state machine and fair-attack tells. Each native is a new body and data on an existing behaviour
archetype, so a creature costs a model and a data block, not new AI. Built in code from flat shapes (no image-to-3D).

| Biome | Small / swarm | Hunter / heavy | Archetype used | Caretakers there |
|---|---|---|---|---|
| Crystal flats | **CHIMES**: crystal hoppers in flocks; they ring when alarmed and call others | **PRISMBACK**: a slow plated grazer; front plates tier IV, belly weak; charges when hurt | SKITTER (swarm, alarm like a LOOKOUT); PLOW (frontal shield) | HOUND, LOOKOUT |
| Fungal lowlands | **SPORELINGS**: puff-bodies that burst into a gas haze | **CAPWALKER**: a stilt-legged fungus that stamps and flings caps | SKITTER (burst); TRESTLE (mortar, stomp) | SKITTER, PICKET |
| Glass desert | **SKIMMERS**: six-legged pack hunters that glint before they strike | **SUNCATCHER**: a rooted dish that focuses sunlight into a beam, with a long charging glow | HOUND (pack); LONGSIGHT (sniper) | HOUND, PICKET |
| Bone reef | **PIPERS**: burrow dwellers that whistle and spit from the bone tubes | **REEFCRAWLER**: a segmented shell crawler, each segment its own HP | PICKET (fixed post); LAMPREY (segments) | PLOW, SKITTER |
| Living forest | **BRISTLES**: quilled pack predators that hunt by sound | **STRIDER**: a tall canopy walker that drops seed pods | HOUND; TRESTLE | LOOKOUT, HOUND |
| Ash world | **CINDERLINGS**: ember swarms that leave fire | **SLAGHIDE**: an armoured burrower that charges | SKITTER (fire, like a molotov); PLOW (charge) | TRESTLE, PICKET |

Twelve natives; the first biome needs two (phase 5). Clean kills drop the biome's SPECIMEN (8.2). Natives also attack
bases on their worlds (7.3).

## 10. The copy bay

### 10.1 What it is

A fold on the ship (3, fold 14), and later COPY ANNEXES at bases (5.3). It runs **copies**: splinters on scrap robots,
sent on free runs while you are away (or playing). Each run brings back a random **frame part**, the same parts a
played free run gives (DL 61). It never brings guns or halo cores.

### 10.2 Bandwidth: how many run at once

Each running copy uses 1 **link bandwidth**. Bandwidth = the link level (1-4, from extracts: INVENTORY 8) + 1 per
RELAY MAST in the fleet, up to **8** (`fleet/copy_bay.ron` `max_bandwidth`). Slots = 1 for the COPY BAY + 1 per COPY
ANNEX, but never more than the bandwidth. So link levels matter twice: a bigger link pocket and more copies.

### 10.3 A run

- **Send:** pick a target (a hand-made map, or a Reach world you have surveyed). Harder targets take longer and pay
  better parts.
- **Time:** 4 hours on a map, 6 in the Reach (`run_h`). A run is a run, not a build (rule 2 is about building), so it
  takes real time; that is what the copies are for.
- **Result:** 1 frame part (2 on a hard target), rolled from the copy table, whose rarity odds are **one step worse**
  than a played free run's. 15 % of runs come back with nothing ("the copy didn't come home"; 25 % on hard targets).
  A few commons ride along in the link pocket (1-2 MATERIALS).
- **Played beats idle:** a free run you play pays 1-3 parts plus loot (INVENTORY 10). The copy bay is a trickle.
- **No contracts** count from copy runs (they can't be steered).

### 10.4 The splinters (lore, optional; question 17)

A copy that doesn't come home fades on the planet and joins the Unlinked (lore bible 5.5). Proposal: now and then a
raid's Unlinked bot carries **your callsign with a suffix** ("VOSS-2"), a copy of yours that never came back. A small,
odd story beat, and a reason PELL dislikes the copy bay. Off by a data switch if it is unwelcome.

## 11. How it ties into the extraction loop

```
  raids ──items, marks──▶ workshop, traders, frame upgrades ──▶ better and safer raids
    │  RIME SHARDS, SALVAGE, RECORDS (the gates)                     ▲
    ▼                                                                │ commons, specialties,
  the fleet: bases ──bulk──▶ buildings, troops, more hulls           │ frame parts, salvage
    ▲  claims         └─ FOUNDRY, specialties, wrecks, copy bay ─────┘
    │
  mission worlds (claim, survey, purge, haul) ◀── troops and squads
```

**What keeps raids the point** (data tests in `cargo test -p vetf_sim fleet_`):
1. **Bases never make combat power:** no guns, gun parts above T1, halo cores, ammo above STD, keys, or anything Epic
   and up, from any building.
2. **The FOUNDRY makes commons only**, capped per day per base; PELL's bulk rate is capped per restock.
3. **Every building level from 4, every hull level from 4, every hull from the second, and the HOLDFAST** need an item
   only raids give (RIME SHARD via FOLD GLASS, SALVAGE, RECORDS, COIL FRAGMENT, RIME SEED).
4. **The copy bay pays less than a played free run** (10.3).
5. **Mission worlds pay no guns, cores or Epic items;** extraction raids remain the only source of the strongest gear.
6. **The `fleet_flow` test** simulates 60 days of a player who raids 3 times a day and checks: the share of marks from
   the fleet stays under 15 %; a base's best day never beats an average extracting raid in marks value; base 5 comes
   in about four weeks.

## 12. Data and code plan

### 12.1 Data files (`game/assets/data/fleet/`)

| File | Holds |
|---|---|
| `ship.ron` | The Seam Hall's slots, the folds (costs, what opens them, their station screen). |
| `bases.ron` | Grid cell size, hull levels (5.2), every building (size, power, cost, levels, output, raid item from L4), `level_mult`, synergies (5.4), drone hubs (5.5), upkeep, `new_hull` curve (5.9), `fill_target_h`, HOLDFAST, `dismantle_refund`. |
| `troops.ron` | Troop kinds, bunks, costs, levels, camps and yards. |
| `sites.ron` | Quiet and colony sites; Reach site rules (richness and threat ranges per biome). |
| `raids.ron` | Watches, chance formula numbers, calm, threat points, attacker tables per site kind, result bands and losses. |
| `pvp.ron` | Beacon bonus, shield, matching, max loss. |
| `minerals.ron` | Bulk resources, PELL rates and cap, the FOUNDRY's recipes and cap. |
| `copy_bay.ron` | Bandwidth, slots, run times, part tables, loss chances, the splinter switch. |
| `worlds/biomes.ron`, `worlds/modifiers.ron`, `worlds/missions.ron`, `worlds/checks.ron` | Section 9. |
| `natives.ron` | The twelve natives, in `machines.ron`'s shape (or as new kinds in `machines.ron`: question 16). |
| `game/assets/fleet/prefabs/`, `game/assets/fleet/chunks/<biome>/` | Building prefabs (builder format) and world chunks. |
| `economy/items.ron` | Gains the six specialties and six specimens. |

### 12.2 Code (engine-free first)

| Module | What |
|---|---|
| `vetf_sim::fleet::grid` | Placement, footprints, deposits, area by hull level, synergy ranges, drone coverage, power. |
| `vetf_sim::fleet::economy` | Production, caps, upkeep, offline catch-up by watches (pure: `advance(&mut Fleet, from, to, &Data)`). |
| `vetf_sim::fleet::battle` | The grid battle (offline defence, troop raids, PvP troop raids): units, A*, reach, results. Deterministic. |
| `vetf_sim::fleet::layer` | Grid → builder placements layer (prefabs, walls, the pad). |
| `vetf_sim::fleet::worldgen` | Seeds, chunk matching, scatter, play layout, checks. |
| `vetf_sim::fleet::copies` | Bandwidth, slots, runs, results. |
| `vetf_sim::objectives` | Shared (ECONOMY 8.2, CAMPAIGN 6); mission templates build on it. |
| `val_etf` | The FLEET and BUILD screens (ink-and-cel UI), the battle replay, the Seam Hall and fold rooms, base and world loading through the existing map path. |

**Netcode:** mission worlds send the seed and generator version; base defences send the base's layer hash (every
player needs the same layer: the host sends the grid, a few hundred bytes, and clients build it). Nothing else is new
beyond the campaign's objective messages.

**Save:** a `fleet` section in `stash.ron`'s career (ECONOMY 8.4: one atomic write): hulls, sites, grids, garrisons,
bulk, copies running, unread reports, the last simulated time. A clock that goes backwards pauses the fleet (as
crafts).

**Tests:** synergy ranges; drone coverage stalls; area by level; cost curves; offline catch-up equals the same time in
small steps; battles are deterministic; losses never exceed caps; no building outputs a banned item; worldgen's 1 000
seeds per biome; the layer of every prefab passes the builder check; `fleet_flow`.

## 13. Risks

| Risk | Why | Answer |
|---|---|---|
| **Scope** | A base builder, a battle sim, troops, a world generator and twelve creatures is a second game. | One engine per job (the grid battle serves defence and raids; the objective engine serves missions; the builder format serves bases and chunks; natives reuse the machine framework). Phases ship one playable step at a time; the 3D base and live defence come after the grid works; one biome before six. |
| **Offline-raid frustration** | Coming back to losses you could not stop. | 7.6: capped losses, nothing permanent, calm, quiet sites, opt-in threat, wrecks as a reward, orbit, a setting to turn attacks off. |
| **Pay-to-win feel** | Not money (there is no store), but time: a big fleet out-gears a small one. | Bases make no combat power (11); frame upgrades are sidegrades that cost a slot (DL 61); PvP raids are opt-in and level-matched; the steep curve. |
| **Raids made pointless** | Free income from bases. | Section 11's six rules and the `fleet_flow` test. |
| **Seams and sameness in generated worlds** | Chunk worlds can look stitched or repeat. | Organic biomes, edge blending, set pieces first, 12-20 chunks a biome, modifiers; the 1 000-seed tests catch broken seams. |
| **Unfair generated worlds** | A bad seed (no cover, a spawn in view). | 9.6's checks before every drop; re-roll; shown seeds so a bad one can be reported. |
| **Serverless PvP trust** | A modded save could fake a base. | Friends only; signed snapshots; capped losses; the friends-game trust model, as the stash. |
| **The hub failed once** (DL 27) | Menus as walk-up stations didn't work. | The ship stays optional; menus stay 2D and reachable from anywhere; the hall is small and calm. |
| **Clock tricks** | Moving the PC clock fast-forwards production. | Trusted like crafts; caps limit the gain; a backward clock pauses. |

## 14. Build order (each phase playable; the smallest first step of each)

| Phase | What | Smallest first step |
|---|---|---|
| **0** | Finish the five maps (DL 60). | (in progress) |
| **1** | The stash and the first extraction raid; ECONOMY E1-E5. | (ECONOMY 8.5) |
| **2** | **The folded ship as the hub.** The Seam Hall, the start folds, the workshop folds as ECONOMY E6-E7 land. | WALK THE SHIP opens the Seam Hall with three open seams (LOCKER, CHART ROOM, DROP DECK) whose stations open today's 2D screens. |
| **3** | **The copy bay** (needs FRAME WORKS and frame parts from FRAME_UPGRADES). | One slot, one target (Harbour Yard), a 4 h run, one part into INCOMING, on the 2D screen. |
| **4** | **One base**: grid, production, then PvE attacks, then 3D. | The FLEET → BUILD grid on one quiet site on Calve: HULL 1, DRILL, SILO, GENERATOR, DRONE HUB; production and caps on the clock; no attacks. Next: WARD POST, WALL and offline attacks on one threat-2 site with the report. Next: camps and four troop kinds. Next: WALK THE BASE (the layer). Next: live defence. |
| **5** | **Mission worlds and mining.** | CRYSTAL FLATS only: 12 chunks, 3 set pieces, CLEAR AND CLAIM, CHIMES + PRISMBACK + HOUNDs, the checks over 1 000 seeds, a claimed site to land on. Then SURVEY, modifiers, then the next biomes one by one. |
| **6** | **More bases**: the HULL FOLD, the curve, upkeep, troop raids on PvE targets, HOLDFAST. | A second hull on a second site, with the shared ledger and upkeep. |
| **7** | **PvP raids**, opt-in. | CLAIM BEACON and a friends-only troop raid on a signed snapshot; FPS PvP raids after it has been played. |

## 15. New names (for CANON.md, when approved)

| Name | What | Status |
|---|---|---|
| **fold**, **fold glass**, **the Seam Hall**, **seam** | The FTL and the inner rooms; refined rime glass; the ship's hall; a fold's door | proposed |
| **HOLDFAST** | The ring that lets a hull stay in orbit | proposed |
| **hull**, **the fleet**, **the HULL FOLD** | A base's ship; all of them; where hulls are grown | proposed |
| **the Reach** | The mission worlds (the Pair's outer worlds and the nearest stars) | proposed (the word appears in some BUILD_NOTES as plain English only) |
| **beacon pad** | A beam station dropped in a pod | proposed |
| **drone frame**, the troop kinds (SCRAPPER, RIFLE, BREACHER, SPOTTER, MENDER, HOUNDLING, LONG GUN) | Troops | proposed |
| Buildings: WARD POST, MORTAR NEST, FLAK MAST, BEAM POST, EMP TRAP, SPORE TRAP, SENSOR MAST, SHIELD PYLON, KENNEL, CAMP, TRAINING YARD, DRONE HUB, DRILL, GREENHOUSE, REFINERY, FOUNDRY, SILO, GENERATOR, RELAY MAST, COPY ANNEX, SALVAGE YARD, REPAIR DOCK, CLAIM BEACON | Base buildings | proposed |
| ORE, RESIN, CRYSTAL, FOLD GLASS; PRISM SPAR, SPORE AMBER, SUNGLASS PANE, REEF LIME, HEARTWOOD, CINDER IRON | Resources and specialties | proposed |
| CRYSTAL FLATS, FUNGAL LOWLANDS, GLASS DESERT, BONE REEF, LIVING FOREST, ASH WORLD | Biomes | proposed |
| CHIMES, PRISMBACK, SPORELINGS, CAPWALKER, SKIMMERS, SUNCATCHER, PIPERS, REEFCRAWLER, BRISTLES, STRIDER, CINDERLINGS, SLAGHIDE | Natives | proposed |
| CLEAR AND CLAIM, SURVEY, NEST PURGE, DEAD CLAIM, HAUL, RELIEF | Mission types | proposed |

## 16. Questions for the user

Each has a recommendation. The user's base rules (rules 1-6 at the top) are already decided and not asked again.

1. **The base builder's view:** a 2D top-down grid you build on from the menu, with every base also generated as a 3D
   place you can walk and defend in person; or full 3D building in the world (placing buildings as yourself).
   *Recommended: 2D grid + 3D walkable.* Full 3D building would double the project and needs a second editor.
2. **The ship's outside:** a clean monolith (one smooth slab with a glowing seam; the tug's look only inside the drop
   deck); or keep the tug exterior of DL 23. *Recommended: the monolith*, as the user described ("like the vault").
3. **Build times anywhere?** Rule 2 drops build timers for the base. Apply the same to the ship's folds and ECONOMY's
   workshop module upgrades (paid, done at once), while crafts keep their ship time (decided)? *Recommended: yes.*
   Alternative: the workshop modules keep their ship time.
4. **Where the mission worlds are:** the Reach (the Pair's outer worlds, some old colony claims with Caretakers, plus
   the nearest stars with only natives); or only other star systems; or only the Pair. *Recommended: the Reach.*
5. **The ship as the hub again:** optional WALK THE SHIP from the 2D menus, every station opening the same 2D screens
   (DL 27's menus stay the way in). *Recommended: yes.* Alternative: keep the ship as 2D screens only.
6. **Logistics (rule 5):** drone hubs whose range rings must cover producers and stores (rings chain); or roads the
   player lays; or both. *Recommended: drone hubs*, with paths as cosmetic paint. Roads take space and become a routing
   puzzle (a factory game); rings fit rule 3's range mechanic and keep the grid for walls and turrets.
7. **A soft limit per kind?** Rule 2 says no hard limit. Should each extra copy of the same building cost a little more
   (for example +10 % each), so one strong building isn't simply spammed? *Recommended: no soft limit to start*; area,
   power, deposits and synergies that don't stack already shape a base. Revisit after playtests.
8. **Synergies:** the twelve pairs in 5.4 (ranges 2-6 cells), each bonus counted once, with one penalty pair (drills
   shake copy annexes). *Recommended: yes, as listed.* Alternatives: only bonuses; or fewer pairs (five).
9. **The base-count curve:** each new hull ×1.75 the last (base 2: 12 000 ORE, 2 000 CRYSTAL, 1 FOLD GLASS; base 8:
   about 345 000 ORE), plus `n - 1` FOLD GLASS and upkeep of `4 × (bases - 1)` CRYSTAL an hour per base; no cap.
   *Recommended: yes.* Alternatives: ×1.5 (more bases, flatter) or ×2 (fewer, steeper).
10. **Troop training:** instant and paid, capped by camp bunks, no troop upkeep; or training takes a short real time
    per troop. *Recommended: instant and paid* (it matches rule 2; losses are the sink).
11. **Offline raids at first:** on from phase 4, but the first base sits on a quiet site where nothing attacks, and
    attacks start only on the sites you choose (threat 1-5). *Recommended: yes.* Alternatives: off until live defence
    exists; or on everywhere.
12. **A setting to turn offline attacks off** (and with it the threat sites' richness bonus)? *Recommended: yes*,
    default on.
13. **Specimens:** native creatures' clean kills drop a SPECIMEN item: a new category, or part of SALVAGE?
    *Recommended: part of SALVAGE* (one fewer filter), with a SPECIMEN tag.
14. **Kit on mission worlds:** your own kit at risk (as a raid), with a loaner kit at half rewards; or no risk.
    *Recommended: at risk, with the loaner option* (as CAMPAIGN 4.1), so mission worlds aren't a free farm.
15. **Bases per account or per career?** There are no characters; the fleet could belong to the account (in
    `stash.ron`, moving with it) or to a separate career you could restart. *Recommended: per account*, in the career
    section of `stash.ron`.
16. **The enemy mix on mission worlds:** natives on every world (two per biome, reusing the machine behaviours);
    Caretakers as the cross-biome faction on old colony claims; natives and machines don't fight each other.
    *Recommended: yes.* Alternatives: natives only; robots only; or natives and machines fight each other.
17. **The copy bay's limits:** slots capped by link bandwidth (link level + relay masts, up to 8); runs of 4-6 h; one
    frame part a run (two on hard targets), rarity one step under a played free run; 15-25 % of runs lost.
    *Recommended: yes.* And the splinters as Unlinked bots with your callsign (10.4)? *Recommended: yes, behind a data
    switch.*
18. **Which biomes first:** CRYSTAL FLATS first (the most alien, the simplest shapes: prisms on a flat plain), then
    FUNGAL LOWLANDS and ASH WORLD. *Recommended: yes.* Alternatives: LIVING FOREST first (the user's interest in
    forests and trees, DL 32), or GLASS DESERT.
19. **Staying in space:** a HOLDFAST from hull level 5; in orbit buildings work at 60 % and drills stop, and only flyers
    (rarely) or PvP raids can reach it. *Recommended: yes.* Alternative: orbit with full production but a big upkeep.
20. **PvP raids ever?** Opt-in per base with a CLAIM BEACON (+25 % production), friends only, troop raids first on
    signed snapshots, FPS raids on player bases later, a 24 h shield, ±1 hull level, at most 10 % of the store.
    *Recommended: yes, last, opt-in.* Alternatives: never; or troop raids only, never FPS.
21. **Live defence:** when you are online and an attack comes, drop in as an FPS mission on your own base with your
    garrison as allies (kit at risk, double salvage). *Recommended: yes*, after the grid battle works.
22. **Build order:** ship hub (2), copy bay (3), one base (4), mission worlds (5), more bases (6), PvP (7), after the
    maps and the first extraction raid. *Recommended: yes.* Alternative: mission worlds before the first base (claims
    first, then land).
