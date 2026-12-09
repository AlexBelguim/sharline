# Frame upgrades and the extracts that need them (design)

DIRECTION_LOG 61. The user (2026-12-08): "Yes scrap them into frame parts". A free-run scrap robot that extracts is
broken down into **frame parts** for the frame constructor. **Frame upgrades** are built at the constructor from frame
parts and fitted to a frame, and some extracts need one. The coordinator's rules, which the user saw:

- every player always has an ordinary way out: an upgrade extract is quicker, safer or closer, never the only one;
- a fitted upgrade is visible on the frame, so enemies can read it;
- an upgrade costs a choice (a slot).

**Status: a proposal, not built.** Every number is a placeholder for data. Section 12 asks the user's decisions.
Names follow `CANON.md`; new names are proposals. It builds on `INVENTORY.md` (the frame's ports, the link pocket, free
runs), `ECONOMY.md` (the workshop, marks, traders), `CAMPAIGN.md` (frame parts as mission rewards), `LORE.md` (the link,
beam stations) and the five new maps' MAP.md files.

**Already in code (a stand-in):** `vetf_sim::raid` `ExtractDef.requires_upgrade`, `raid.ron`'s extract override
`requires_upgrade: Some("deep_seal")`, the `NeedsUpgrade` raid event and the replicated `FrameUpgrades(Vec<String>)` on
the player (`vetf_net` `raid.rs`, a TODO pointing here). No map sets one yet (`raid/tests.rs` checks that).

## 0. In short

- **Five upgrades, one per map to start:** DEEP SEAL (LANTERN REEF), HEAT MANTLE (HOLLOW SUN), TETHER CLAMP (SKYFOOT),
  ICE SPIKES (RIMEWELL) and PRY JAW (HULLFALL). The coordinator's "heat shield" is renamed so "shield" keeps meaning the
  halo.
- **One UPGRADE port per frame**, two on WORKFRAME (its first real gimmick), none on scrap robots. SCRAP CLAW's claw
  counts as a PRY JAW.
- **Each upgrade does two things:** it opens its map's upgrade extract, and it softens its hazard **on every map**
  where that hazard exists (the seal holds longer in any deep water, the mantle cuts any steam). It never touches guns,
  the halo, damage from players, or speed on open ground.
- **Built at the FRAME CONSTRUCTOR**, the workshop's eighth module (`ECONOMY.md` 5.2 kept its slot as LATER), from four
  kinds of frame parts plus colony materials and marks. Frame parts come from free runs, the campaign and, rarely,
  Unlinked wrecks. No trader sells parts or upgrades.
- **Death:** the upgrade comes home with the link's last burst, **broken**; a repair costs half its frame parts. Nobody
  can loot it. (Section 4 gives the trade-off and two alternatives, one data value apart.)
- **Readable:** each upgrade is a piece on the body, built in code on the bones like the armor plates (DL 51), read by
  shape at mid range.
- **The extracts:** a flooded-ring exit at LANTERN REEF's Dry Dock, a pad between HOLLOW SUN's steam stacks that only
  opens while they blow, a solo climb up SKYFOOT's Line between departures, a relay on RIMEWELL's ice cliff face, and
  HULLFALL's jammed lifeboat. Each opens at 5:00, sits at least 150 m from every spawn zone, and keeps the map's
  ordinary extracts as they are.

## 1. Principles

1. **Never the only way out.** A test fails if any map has a side with no always-open extract that needs no upgrade.
2. **Map, not gunfight.** An upgrade changes how the map treats your frame. It never changes damage given or taken from
   another player or machine, the halo, recoil, or movement on open ground. That is the answer to pay-to-win.
3. **Earned, not bought.** Upgrades come from free runs (risk-free) and found items. Marks pay part of a recipe; marks
   alone buy nothing here.
4. **You can see it.** If a frame can use an upgrade extract, everyone near it can tell.
5. **A slot is a choice.** Every upgrade has a use on more than one map, so the port is a real pick each raid.
6. **No wiki.** Tooltips list every use: a frame part lists the upgrades it builds; an upgrade lists its extracts (by
   map and name) and its hazard effects. The map shows each upgrade extract to everyone, with the upgrade's glyph.
7. **Every number is data.** The files are named in each section and collected in section 10.

## 2. What an upgrade is

### 2.1 The port

The frame column of the INVENTORY (`INVENTORY.md` 3) gains an **UPGRADE** port on the frame plate, under the frame's
name. It holds one upgrade item. Like CHANGE FRAME, it changes **only outside a raid**: fitting is ship work.

| Frame | Ports | Why |
|---|---|---|
| STANDARD | 1 | The baseline. |
| REARVIEW | 1 | |
| WORKFRAME | **2** | A salvaged work robot with tool mounts: its first gimmick, and a reason to pick it. |
| HOVER (hidden) | 1 | When it ships. ICE SPIKES fit its arms only (it has no feet). |
| SCRAP CLAW and free-run scrap robots | 0 | Scrap is not yours to fit. SCRAP CLAW's claw **counts as a PRY JAW** (it already pries crates, DL 30). |

- Data: `frames.ron` gains `upgrade_ports: 1` per frame (default 1; WORKFRAME 2, SCRAP CLAW 0) and, for SCRAP CLAW,
  `counts_as: ["pry_jaw"]`.
- **The upgrade lives on the kit, not on a frame.** Frames are not items (`INVENTORY.md` 3). The UPGRADE port is part of
  the loadout like the HALO port. Changing frames keeps the fitted upgrades if the new frame has the ports; any that
  don't fit go back to the stash. This answers the TODO in `vetf_net` `raid.rs`: `FrameUpgrades` follows the kit.
- **The item:** kind `Upgrade`, size 2 × 1, stack 1. It goes in the stash, a backpack or the bay of a carried kit, but
  **never in the link pocket** (like guns, halos, rigs and bags: the link carries small things).
- **Modes:** extraction raids and the campaign (with your own kit; loaner kits have none). Not in free runs, TDM, FFA,
  the battle royale, FRONTLINE or the range.

### 2.2 The five upgrades and what they do in a raid

| Upgrade | Its extract | What it does anywhere | Where else it matters |
|---|---|---|---|
| **DEEP SEAL** | LANTERN REEF X7 Flooded Ring | Water that shorts a frame waits for the seal: **30 s** with it (DL 60's seal is 8 s on LANTERN REEF; other maps short at once). Refill unchanged (4 s). | LANTERN REEF's whole seabed and flooded rooms; HOLLOW SUN's flooded Coolant Galleries (the over-the-head short). |
| **HEAT MANTLE** | HOLLOW SUN X5 Stack Gallery | Map heat and steam do **× 0.25**: the vent steam's core, LANTERN REEF's Ventworks purge, HULLFALL's Ember Field pools. Thrown fire (molotovs) is a weapon: unchanged. | Three maps. |
| **TETHER CLAMP** | SKYFOOT X6 Ribbon Climb | Gusts and air drift do nothing to you. You can climb any lattice tagged `clampable` at 3 m/s, hands busy (no gun). | SKYFOOT's collar and weather mast; RIMEWELL's derrick; HOLLOW SUN's crest gantry legs. |
| **ICE SPIKES** | RIMEWELL X6 Cliff Relay | You can climb any face tagged `ice_face` up to 14 m at 2 m/s, hands busy. You climb out of slush with a full mantle (2.2 m, not 1.2). | RIMEWELL's ice cliff and crevasse walls. The narrowest of the five, so the cheapest to build. |
| **PRY JAW** | HULLFALL E6 Lifeboat | Locked crates open **× 1.6** faster (the claw's `pry_speed_mult`). Doors and hatches tagged `jammed` open in 1.5 s (no one else can open them). | Every map's crates; HULLFALL's bulkheads that the second settle jams shut; the Lifeboat's outer hatch (4 s for others). |

All effects soften a hazard; none removes it. A sealed frame still shorts on a long seabed crossing; a mantled frame
still burns a little in steam; a climber is slow and cannot shoot. The numbers go in `game/assets/data/frame_upgrades.ron`
(new):

```ron
upgrades: {
    "deep_seal":    (name: "DEEP SEAL",    effects: (deep_seal_s: 30.0)),
    "heat_mantle":  (name: "HEAT MANTLE",  effects: (heat_mult: 0.25)),
    "tether_clamp": (name: "TETHER CLAMP", effects: (gust_mult: 0.0, lattice_climb_mps: 3.0)),
    "ice_spikes":   (name: "ICE SPIKES",   effects: (ice_climb_mps: 2.0, ice_climb_max_m: 14.0, slush_mantle_m: 2.2)),
    "pry_jaw":      (name: "PRY JAW",      effects: (pry_speed_mult: 1.6, force_jammed_s: 1.5)),
},
```

- Map hazards read the effect by name, so a new map's steam or deep water picks the upgrades up for free. The maps tag
  surfaces (`clampable`, `ice_face`, `jammed`) in their own data.
- **Squads:** each frame needs its own. The beam locks one frame at a time.

## 3. How an upgrade is built

### 3.1 Frame parts

When a free-run scrap robot extracts, its loot comes home as usual and the robot is broken down (DL 61). It yields
**1-3 frame parts** (DL 30): one always, one more if it extracts with at least half its health, one more if it extracts
in the second half of the raid. A run worth playing gives more. Each part's kind is rolled from the odds below.

A new LOOT category, **FRAME PARTS** (tile band: rust), joins `ECONOMY.md` 2.1's six.

| Part | Rarity | Odds a part | Size · stack | Value | Flavour |
|---|---|---|---|---|---|
| **ACTUATOR** | Common | 45 % | 1×1 · 5 | 150 mk | A scrap robot's knee, still twitching for a leg it lost. |
| **FRAME PANEL** | Common | 35 % | 1×2 · 3 | 120 mk | Rusted shell, the colony's paint showing through. |
| **MOTOR CONTROLLER** | Uncommon | 14 % | 1×1 · 2 | 450 mk | The board that told the limbs what to do. It still argues. |
| **LINK SPLICE** | Rare | 6 % | 1×1 · 1 | 1 200 mk | Where the copy's link was spliced in. Warm. It never fires again. |

- **Other sources:** CAMPAIGN missions with salvage (`CAMPAIGN.md` 4.2, the prologue's first part); an Unlinked frame's
  wreck rolls one part in 10 % of kills.
- **Not sold by any trader, not in any loot box.** They can be sold (PELL's 30 % reclaim, the FACTOR's 60 %), as
  everything can.
- Data: `inventory.ron` `free_run.frame_parts: (base: 1, half_health: 1, second_half: 1, odds: {...})`; the items in
  `economy/items.ron`; the Unlinked drop in `loot_boxes.ron` (the wreck's ticket).

### 3.2 The FRAME CONSTRUCTOR

The lore's machine that builds frames (`LORE.md`), as the workshop's eighth module (`ECONOMY.md` 5.2's LATER slot). One
craft runs at a time with a queue of 3, on ship time, as every module. Building frames and cosmetics there comes later.

| Level | Needs | Unlocks |
|---|---|---|
| 1 | PELL's contract SPARE PARTS (after your first free-run extract), then 4 ACTUATOR + 2 FRAME PANEL + 1 CONTROL BOARD + 1 500 mk | PRY JAW, DEEP SEAL, repairs |
| 2 | 2 MOTOR CONTROLLER + 4 FRAME PANEL + 1 HOUND SERVO + 4 000 mk | HEAT MANTLE, ICE SPIKES |
| 3 | 1 LINK SPLICE + 1 LINK CAPACITOR + 8 000 mk | TETHER CLAMP |

### 3.3 Recipes

| Upgrade | Lv | Frame parts | Found items | Marks | Time |
|---|---|---|---|---|---|
| **PRY JAW** | 1 | 3 ACTUATOR + 1 FRAME PANEL | 2 FASTENER TIN | 800 | 1 h |
| **DEEP SEAL** | 1 | 2 FRAME PANEL + 1 MOTOR CONTROLLER | 2 HULL PUTTY | 1 200 | 2 h |
| **ICE SPIKES** | 2 | 3 ACTUATOR + 1 FRAME PANEL | 1 PENETRATOR RODS | 1 000 | 1 h 30 |
| **HEAT MANTLE** | 2 | 3 FRAME PANEL + 1 MOTOR CONTROLLER | 2 COOLANT CELL | 2 000 | 3 h |
| **TETHER CLAMP** | 3 | 2 ACTUATOR + 1 MOTOR CONTROLLER + 1 LINK SPLICE | 1 COPPER SPOOL + 1 HOUND SERVO | 3 000 | 4 h |
| **REPAIR** (a broken upgrade) | 1 | half the upgrade's frame parts, rounded up | – | – | 30 min |

- **The pace (for tuning):** about 2 parts a free run. The first upgrade comes after about 5 free runs (constructor 1
  plus a PRY JAW). All five and constructor 3 take about 20-25 free runs, plus raid loot. A repair costs about one free
  run.
- Data: `economy/workshop.ron` (the module, its levels, the recipes). The `economy_flow` balance test gains free runs.

## 4. Death, the link and the safe pocket

The EFT question: does a fitted upgrade go at risk with the rest of the kit?

| Option | On death | For | Against |
|---|---|---|---|
| **A. Kept** | Nothing happens. | Simple; kind to new players. | Fitting costs nothing, so everyone always fits. The slot is the only cost. |
| **B. Lost to the wreck** | It stays on your wreck, whole. Anyone can loot it and fit it. | Full gear risk; a kill pays. | A readable upgrade becomes a target painted on you. Hunting sealed frames at the Flooded Ring pays better than looting. New players lose 2-3 free runs a death. |
| **C. Home, broken** (recommended) | The link's last burst carries it home **BROKEN**. A REPAIR costs half its frame parts and 30 min. Nobody can loot it. | A real cost each death (about one free run), with no pinata. It needs nothing new in the netcode: it rides the death's `RaidReceipt` with the link pocket. | Less EFT than B: a killer gains nothing from it. |

**Recommendation: C.** The lore holds: the upgrade is wired into the link's harness, so the last burst always takes it,
and the burst cooks it. It **takes no link pocket space**, so the safe pocket keeps its job (small valuables).

- MIA (a disconnect past 60 s) counts as a death: broken.
- An extract brings it home whole.
- A broken upgrade can't be fitted. Its tooltip says REPAIR AT THE CONSTRUCTOR and what that needs.
- Data: `frame_upgrades.ron` `death: ReturnBroken` (or `Keep`, `Wreck`), `repair_parts_share: 0.5`, `repair_s: 1800`.

## 5. How it shows on the frame

Each upgrade is a piece built in code on the UE5 mannequin bones, like the armor plates (DL 51: `render/armor.rs`, sized
from each body's measured line in `armor_look.ron`). One set fits every frame. Each reads first by **silhouette**,
then by one accent stripe in a flat palette colour that is never a tier colour (white, blue, violet, gold), never crane
yellow and never the teammate glow. All original designs.

| Upgrade | The piece | Silhouette at 50 m |
|---|---|---|
| DEEP SEAL | A thick ribbed collar ring round the neck; rubber gaiters on the elbows and knees; a round pressure gauge on the chest. | The head sits in a cup. |
| HEAT MANTLE | A quilted mirror-foil mantle over the shoulders and upper back, in overlapping scales that lift in steam. | Broad, rounded shoulders that flash in the sun. |
| TETHER CLAMP | A spine bar down the back, a reel drum at its foot, a two-jaw clamp folded up over the right shoulder. | A hook standing over one shoulder. |
| ICE SPIKES | A fan of three picks along each forearm's outer edge; toothed plates on the feet. | Serrated forearms. |
| PRY JAW | A two-tine hydraulic jaw folded along the left forearm, past the hand, with a piston. | One long, heavy forearm. |

- **Hitboxes stay the same** (DL 24: upgrades may add bulk, not hitboxes).
- **First person:** your own forearm pieces show (ICE SPIKES, PRY JAW), as the armor's forearm guards do.
- **On the wire:** the fitted ids already replicate (`FrameUpgrades`). No HUD tell, no scoreboard column: the body is the
  read.
- Data: `upgrade_look.ron` (new): per upgrade, the bones, the shapes and their sizes, the accent colour. A WORKFRAME
  with two upgrades shows both; the pieces are placed so no two share a bone.

## 6. The extract condition

**The data shape** (already parsed by `vetf_sim::raid`): an extract's optional `requires_upgrade: Some("<upgrade id>")`.

- New extracts are added in the map's own data (`new_maps/<map>.ron` `raid.extracts`, or `hullfall.ron` and the others'
  equivalents), with `requires_upgrade` there, or set by `raid.ron`'s per-map override.
- **Opens at 5:00:** every upgrade extract has a `Timed(windows: [(300.0, <raid end>)])` window, or its own timed window
  starting no earlier, so nobody drops and leaves.
- **At least 150 m from every spawn zone** of a side that may use it. A data test checks it.
- **For which side:** an upgrade extract keeps the map's crossing rule (each side's always-open extract is across the
  map). It shortens a side's crossing; it never sits on that side's own spawn edge. `for_side` says which.
- **The ordinary-way-out test:** for every map and side, at least one `Always` extract with no `requires_upgrade`.
  This replaces today's "no upgrade-gated extracts yet" check in `raid/tests.rs`.

**What a player sees:**
- The map and minimap show every upgrade extract to everyone, with the upgrade's glyph. Without the upgrade the marker is
  hollow and its row says NEEDS DEEP SEAL (the no-wiki rule; it also shows new players what upgrades are for).
- Standing in one without the upgrade: no countdown, and the prompt names the upgrade once (`NeedsUpgrade`, built).
- **Lore line for all five:** a beam can't lock a frame the place is wrecking (shorting, steam-scattered, dust-blind).
  The upgrade is what gives the station a clean lock.

## 7. The upgrade extracts, map by map

One per map to start (DL 61). Times are at a 7 m/s sprint, as in the map docs.

### 7.1 LANTERN REEF: X7 Flooded Ring (DEEP SEAL)

- **Where:** the Dry Dock's freight receiver ring (175, 86, 0), the same ring as X3, while the dock is **flooded** (most
  of the raid). In through the dock's south sea-door porch.
- **Condition:** DEEP SEAL. 15 s in the ring under 15 m of water (X3 drained is 10 s). Two at a time. `for_side: north`,
  as X3. Opens at 5:00.
- **Why it is worth it:** no lever, no 60 s of pump alarms the whole south hears, no 80 m of open drained floor. In the
  water the fog and the muffle hide you.
- **Why it is not the only way:** north spawns keep X6 South Bell (always), X1 Glass Lift and X2 the Mule, and anyone can
  still drain the dock for X3. When the dock is drained, X3 is open to everyone at the same ring, so no inverse
  condition is needed.
- **Counterplay:** a sealed enemy can follow you in; EMP radius is × 1.25 in water; the porch is the one way in.
- **Improves on the brief's trench:** the sub channel and the drop-off sit within 30-70 m of spawn zones S5, S3 and S6.
  The flooded dock needs no new geometry and gives the seal a reason to exist in the city's busiest wet room.

### 7.2 HOLLOW SUN: X5 Stack Gallery (HEAT MANTLE)

- **Where:** a service walkway on the dam's downstream face at z 45, between the six steam stacks (about (545, 735)).
  Up a ladder from the Turbine Hall roof (z 20) or down a hatch from the crest's downstream rail (z 60).
- **Condition:** HEAT MANTLE, and **only while the stacks blow** (the vent's steam phase, 0-20 s of each vent: 10:00,
  16:00, ... 34:00, since the 4:00 vent comes before the 5:00 opening; a PURGE moves them). 8 s on the pad, so a frame must be in place when the steam starts. Two a vent.
  `for_side: both`. Kind: `Timed` from the vent clock, not fixed windows, so PURGE shifts it. A mantled frame takes
  2.5 HP a second in the core (20 HP over the stand).
- **Why it is worth it:** it is in the hot zone, 30-40 s from the Core Hall's L4 loot, with no gorge crossing (X2 and
  X4 are 2-3 minutes away). The steam blocks every sightline onto it while it counts.
- **Why it is not the only way:** X1 Uplink, X3 Overland Tram and each side's X2 or X4 are unchanged.
- **Counterplay:** the vent clock is public (the lamp board and the horn), so enemies can wait at the ladder's foot and
  the crest hatch. The steam blinds them too.

### 7.3 SKYFOOT: X6 Ribbon Climb (TETHER CLAMP)

- **Where:** the Line itself. Clamp on at the collar gallery (+24, two stairs from the platform) and climb the ribbon
  up the open shaft to +400, where the dust layer ends and the beam locks (the map's own lore, MAP.md 2).
- **Condition:** TETHER CLAMP, while the shaft is clear of the car: from T+60 to T-210 of each 600 s cycle (about 55 %
  of the raid). One frame on the ribbon at a time. The climb is the countdown: 14 m/s, about 27 s. Kind `Ride` with
  `Timed` windows from the timetable. `for_side: both`. Opens at 5:00.
- **Why it is worth it:** no waiting for a departure at 10:00, 20:00 or 30:00, and faster than the car (27 s against
  50). In a dust front (the fog ends at 140 m) the climber vanishes above +140.
- **Why it is not the only way:** X1 the climber (everyone, squads and all), X3 Freight Gate (always) and X2, X4, X5.
- **Counterplay:** alone in open sky in clear weather, every scoped gun on the map has a shot. A frame killed on the
  ribbon falls; its wreck lands in the cradle on the platform, for whoever holds it.
- **Improves on "ride outside the climber":** hanging on the car would add nothing the car doesn't give. The clamp
  instead frees the player from the timetable, which is the map's real constraint.

### 7.4 RIMEWELL: X6 Cliff Relay (ICE SPIKES)

- **Where:** an old survey relay bolted to a 2 m ledge halfway up the ice cliff (about (700, 600), z 6), under an
  overhang. Reached only by an ICE SPIKES climb: 6 m up from the sea ice or down from the cliff top.
- **Condition:** ICE SPIKES. 8 s, 16 s in a whiteout (the map's open-sky rule). One at a time. `for_side: Land`.
  Opens at 5:00. 200 m or more from S2 and S3; 268 m from S6.
- **Why it is worth it:** Land spawns leave by X2 on the frozen ship, whose three ways up are exposed and overlooked by
  its bridge. The relay is about 45 s from the drill (X2 is 56 s), needs no ship climb, and the overhang hides it from the shelf.
- **Why it is not the only way:** X2 (always), X3, X4 and X5 are unchanged.
- **Counterplay:** the sea ice below is open ground; a frame climbing can't shoot.
- **Alternative (question 6):** a HEATER that ends chill and keeps open-sky extracts at 8 s in a whiteout, with a
  whiteout-only extract. Spikes are recommended: the cliff is a physical gate, while a storm rule is only a number.

### 7.5 HULLFALL: E6 Lifeboat (PRY JAW)

- **Where:** the escape capsule in the south woods (742, 196). Its outer hatch is the existing 4 s jam (anyone; 1.5 s
  with a jaw). Inside, the **inner seal** is welded by the impact: only a PRY JAW (or SCRAP CLAW's claw) opens it, in
  3 s. Then the capsule's own distress receiver locks.
- **Condition:** PRY JAW. 10 s inside, one at a time, 30 s to recharge after each. `for_side: W` (west spawns, whose
  always-open E5 Supply Dish is 245 m further on). Opens at 5:00. 181 m from S6.
- **Why it is worth it:** about 35 s closer than E5, in the woods instead of at the forest edge, and next to the
  Lifeboat's L3 lockers.
- **Why it is not the only way:** E5 (always), E2, E3 and E4.
- **Counterplay:** a small box with one hatch. One grenade. The jaw on the forearm tells anyone where you are going.
- **SCRAP CLAW:** its claw counts. A free frame gets a free exit here, paid for by no guns.

### 7.6 OPALINE: X5 the Jammed Boat (PRY JAW) (DIRECTION_LOG 72)

- **Where:** lifeboat 7 on the aft starboard davit, about (92, 40, 6.0), hanging 2 m below her davit heads outside
  the dining room's windows, keel above the raid's highest water. She was being lowered for one more tender run when
  everyone was called aboard; the winch brake seized mid-fall and nobody came back.
- **Condition:** PRY JAW. A jaw forces the `jammed` winch brake in 1.5 s (SCRAP CLAW's claw counts); the winch
  shrieks (heard 40 m) and she drops to the water in about 4 s. Her rescue receiver wakes afloat: 10 s inside, one
  frame at a time, 20 s between frames, each with its own jaw. After 60 s STEWARD's auto-recovery hauls her back up.
  Opens at 5:00; for the forward pods (P3, P5, P6).
- **The 150 m rule:** cannot be met on a 264 m ship (130 m from P5's nearer pod, 138 m from P3). OPALINE's data test
  uses **120 m and across the atrium**, with pod zones in place of sides.
- **Counterplay:** the loud winch, the balconies looking straight down, a fibreglass shell, the visible jaw.
- **The Stores Pad** in the forward cold stores stays a place with no extract (its coil was pulled for the funnel
  uplink). Details: `design/maps/cruise_liner/STORY_LAYOUT.md`. The numbers above are first proposals for playtests.

### 7.7 A second extract per map (later)

Not proposed now. Candidates if playtests want more: LANTERN REEF the drop-off (if spawns move), SKYFOOT a clamp line
off the Lamp House, HULLFALL the Bow's bridge hatch after the third settle.

## 8. Balance risks and answers

| Risk | Answer |
|---|---|
| **Pay-to-win feel** | Nothing is bought with money or marks alone. Upgrades never touch a gunfight (principle 2). Upgrade extracts are never the map's best: the Glass Lift, the climber, the Uplink and the Lantern stay the big ones. |
| **New players** | They have none, and need none: every map keeps its ordinary exits. Free runs are risk-free and feed the constructor; the PRY JAW comes after about five; SCRAP CLAW uses the Lifeboat from day one. Option C (section 4) never strips a lost upgrade from them. |
| **Camping upgrade extracts** | The look tells enemies who can use them; the windows (5:00, the steam, the shaft) are public. Both sides can read the same things. |
| **Hazards stop mattering** | Every effect softens: × 0.25 heat, a 30 s seal, slow climbs with no gun. |
| **Drop and leave** | Opens at 5:00; 150 m from spawns; the crossing rule. |
| **One upgrade is always right** | Each works on two or three maps (2.2), and WORKFRAME's second port is a frame choice. Tune with how often each is fitted per map. |
| **ICE SPIKES feels narrow** | It is the cheapest. If it is never fitted outside RIMEWELL, that is fine. |
| **Squads split by who has what** | The extract list shows which frames in the squad can use each exit. A squad can choose to meet at an ordinary one. |

## 9. Build order

1. **The smallest step:** DEEP SEAL on LANTERN REEF only. A `frame_upgrades.ron` with one entry; the kit's UPGRADE
   port carrying it into `FrameUpgrades`; the seal effect (`deep_seal_s` from the upgrade); X7 in `lantern_reef.ron`
   with `requires_upgrade`; the hollow marker and NEEDS row. A dev grant (a `--upgrade deep_seal` flag, as `--bots`)
   stands in for the constructor. Tests: the seal time, the extract refusing and allowing, the ordinary-way-out test.
2. **The look:** the DEEP SEAL collar in `upgrade_look.ron`, on every frame.
3. **Frame parts:** the free-run breakdown into the `RaidReceipt`, the four items, the tooltips.
4. **The constructor:** the module, its levels and recipes (after the workshop, `ECONOMY.md` E6).
5. **Death:** the broken return and the REPAIR recipe.
6. **The other four,** map by map, with each map's hookups: PRY JAW and HULLFALL first (no new movement), then HEAT
   MANTLE, ICE SPIKES and TETHER CLAMP (the two climbs need a small climb mode in movement).

## 10. Data files

| File | What |
|---|---|
| `frame_upgrades.ron` (new) | The upgrades, their effects, the death rule, the repair share. |
| `upgrade_look.ron` (new) | Each upgrade's pieces, bones, sizes and accent. |
| `frames.ron` | `upgrade_ports` per frame; SCRAP CLAW's `counts_as`. |
| `inventory.ron` | `free_run.frame_parts`; the `Upgrade` item kind's size. |
| `economy/items.ron` | The four frame parts. |
| `economy/workshop.ron` | The FRAME CONSTRUCTOR, its levels and recipes. |
| `new_maps/<map>.ron`, `raid.ron` | The upgrade extracts and their `requires_upgrade`; surface tags (`clampable`, `ice_face`, `jammed`). |
| `loot_boxes.ron` | The Unlinked wreck's frame-part roll. |

## 11. New names

| Name | What | Status |
|---|---|---|
| **frame parts**; ACTUATOR, FRAME PANEL, MOTOR CONTROLLER, LINK SPLICE | The constructor's inputs | DL 61 decided "frame parts"; item names proposed |
| **FRAME CONSTRUCTOR** | The workshop's eighth module | the lore's name |
| DEEP SEAL, HEAT MANTLE, TETHER CLAMP, ICE SPIKES, PRY JAW | The upgrades | proposed (HEAT MANTLE replaces "heat shield") |
| **UPGRADE** port | The frame plate's slot | proposed |
| Flooded Ring, Stack Gallery, Ribbon Climb, Cliff Relay, Lifeboat | The upgrade extracts | proposed |
| SPARE PARTS | PELL's contract that opens the constructor | proposed |

## 12. Decisions for the user

1. **Ports:** one UPGRADE port on every built frame, two on WORKFRAME, none on scrap robots; SCRAP CLAW's claw counts as
   a PRY JAW. *Recommended: yes.* Alternative: one port on every frame, WORKFRAME included.
2. **Death:** the upgrade comes home broken with the last burst; a repair costs half its frame parts; nobody can loot
   it. *Recommended: C.* Alternatives: A, always kept; B, lost to the wreck, lootable whole (full EFT risk).
3. **The link pocket:** upgrades never fit in it, and a fitted upgrade takes none of its space. *Recommended: yes.*
   Alternative: a fitted upgrade takes 1 × 1 of the pocket (a cost every raid, harsh at link level 1).
4. **In-raid effects:** each upgrade also softens its hazard on every map, never anything about a fight. *Recommended:
   yes.* Alternative: upgrades are extract keys only (then the slot is no choice: everyone fits the map's one).
5. **The five and their names:** DEEP SEAL, HEAT MANTLE (not heat shield, so "shield" stays the halo), TETHER CLAMP, ICE
   SPIKES, PRY JAW. *Recommended: yes.*
6. **RIMEWELL:** ICE SPIKES with the Cliff Relay, or a HEATER with a whiteout extract? *Recommended: ICE SPIKES.*
7. **LANTERN REEF:** the Flooded Ring at the Dry Dock, or a new trench extract (the sub channel or the drop-off, which
   would need the spawns moved)? *Recommended: the Flooded Ring.*
8. **SKYFOOT:** the Ribbon Climb (alone, up the Line between departures), instead of riding outside the car.
   *Recommended: yes.*
9. **Frame parts:** four kinds; 1-3 a free run (one more for half health, one more for the raid's second half); also
   from the campaign and 10 % of Unlinked wrecks; never sold by traders. *Recommended: yes.*
10. **The constructor:** the workshop's eighth module, three levels, opened by PELL's SPARE PARTS contract after the
    first free-run extract; the recipes in 3.3. *Recommended: yes; the user may tune any number.*
11. **Placement rules:** every upgrade extract opens at 5:00, sits 150 m or more from every spawn zone that may use it,
    and keeps the map's crossing rule (`for_side`). *Recommended: yes.*
12. **Showing it:** on the body only (plus the wire, already); no HUD tell, no scoreboard column. Every player sees
    every upgrade extract on the map, hollow if they can't use it. *Recommended: yes.* Alternative: hide upgrade
    extracts from players without the upgrade.
13. **Squads:** each frame needs its own upgrade; nobody tows a squadmate. *Recommended: yes.* Alternative: a TETHER
    CLAMP carries two on the ribbon.
14. **One upgrade extract per map now,** a second later only if playtests want it. *Recommended: yes.*
15. **Build order:** DEEP SEAL and X7 first with a dev grant, the economy after (section 9). *Recommended: yes.*
