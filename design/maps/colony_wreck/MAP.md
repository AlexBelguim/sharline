# HULLFALL: the crashed hauler map

**Status: a proposal.** Nothing here is in `art/DIRECTION_LOG.md`. "Hullfall" is a working name (section 2). The folder
keeps the id it was given, `colony_wreck`; the map id proposed for the code is `hullfall`. Every number is a starting
value for the build and for playtests.

![plan](plan.png)

![section](section.png)

| File | What it is |
|---|---|
| `MAP.md` | This document. |
| `plan.svg`, `plan.png` | The top-down plan (2000 × 1440 px): zones, POIs, routes, movers, switches, extracts, spawns, the boss area, sightlines. |
| `section.svg`, `section.png` | Two true-scale sections: A-A along the scar (with the Bow's four settle stages) and B-B across it (Hold Fore's roll and the Lantern crater). |
| `CONCEPT_PROMPTS.md` | Five Krea2 prompts for concept art (not rendered yet). |
| `src/layout.py` | The layout's numbers in one place: the scar's axis, the hull sections, the stages, POIs, extracts, spawns, ziplines, the crawler's loop. It prints the travel times in section 6 and 9. |
| `src/make_plan.py`, `src/make_section.py`, `src/render.py` | Draw the two SVGs from `layout.py` and render them to PNG with headless Chrome. |

Regenerate after an edit to `layout.py`:

```bash
cd "F:/git/val etf/design/maps/colony_wreck/src"
python layout.py && python make_plan.py && python make_section.py && python render.py
```

---

## 1. The pitch and the lore

**The pitch.** A colony bulk hauler came down shallow over a forest valley, cut a 650 m furrow through the pines and broke
into four pieces along it. The engines lie at the start of the scar, still smoking. A field of burning debris follows.
The two cargo holds lie split open across the scar, rolled on their sides, their cargo spilled down the low side. The bow
ploughed on alone and stopped with its nose hanging over a river gorge, where it is still sliding. Off to one side, thrown
out of the hold, lies the thing the hauler was carrying: a white spindle in a crater of fused glass, older than the colony,
and built by the same people who build the frames.

The map plays as an extraction raid around a wreck that is still moving: the bow settles three times in a raid, a salvage
crawler drives the scar on its own, fuel fires come and go in the debris field, the holds' cargo handler still shifts
pods, and a team that does the work can wake the spindle and use it as a beam station.

### What crashed: three options, one recommended

| Option | What it is | What it gives the game |
|---|---|---|
| A. A colony hauler | The *Long Patience*, a 2060s orbital bulk hauler that ran ore and cargo between the orbital yards and the ground ports. A guidance fault on descent. | Grounded, readable, all 2060 tech. Loot is colony cargo. No new lore. |
| B. A station module | A habitat or factory module from the colony's orbital station, dropped when its ring failed. | A rounder, stranger silhouette. Raises the question of what happened to the station, which no other map answers. |
| **C. A colony hauler carrying something of ours (recommended)** | The *Long Patience* again, but its last cargo was an object colony prospectors found in a high parking orbit: **the Lantern**, a link relay from an earlier expedition of the players' own civilisation. The hauler was bringing it down to study it. Its link field woke during re-entry and scrambled the hauler's guidance. | Everything in A, plus a reason why frames come here, a reason a beam station works in the middle of a forest, a boss that ties into the free-run lore, and a hook for the whole campaign. |

**The recommendation is C.** It keeps the wreck itself grounded and colony-made (2060 hull, cargo pods, crew lockers,
emergency lighting), so the map reads at once, and puts the strangeness in one place: the Lantern and its crater.

### The twist, as a proposal for the campaign (to reconcile with `design/systems/CAMPAIGN.md`)

_Reconciled (second pass, 2026-12-07): `CAMPAIGN.md` chapter 4 takes option C, the twist and all three hooks. The
relay is the House ark's (the _Far Errand_), and the Castaway is its keeper. Because the user named the underwater city
LANTERN REEF, `design/systems/CANON.md` proposes calling the relay **the Listener** (and its key the LISTENER KEY); this
doc keeps "the Lantern" until the user agrees._

These are proposals, marked so, for whoever writes the campaign. They change open points in `design/LORE.md`.

1. **Someone from the players' civilisation came here before.** The Lantern is their link relay: the same kind of
   uplink the players' own ship carries, but old. That expedition never went home.
2. **The colony's beam stations are copies of the Lantern.** `LORE.md` says extracts are planet-side receivers but not
   who built them. Proposal: colony engineers took the Lantern's receiver apart decades ago (it was easier to reach in
   orbit then) and built their supply-receiver network from it. That is why a 2060 planet has beam stations at all, and
   why the players' frames can use them.
3. **The Lantern still holds a mind.** A copy of the old expedition's keeper, still running in the relay, still working
   an old frame. It does not know it is a copy (the same idea as the user's free-run copies, `LORE.md`). It is this
   map's boss, the Castaway (section 8).
4. **Why the ship sends frames here.** The Lantern's beacon is how the ship found this valley. Frames come for the
   cargo, and the campaign brings them back for the Lantern.

If the campaign does not want the twist, option A drops in with no layout change: the Lantern becomes an ordinary
"high-value cargo module" (a sealed colony reactor core or a prototype receiver) and the boss becomes a colony security
chief. Section 13 lists what changes.

### Why there are beam stations here (every extract is one, DIRECTION_LOG 43)

- **The recovery contractor's masts.** After the crash a salvage contractor built a camp by the wreck and put up beam
  receivers to lift salvage out: the **Ridge Mast** on the north ridge and a survey mast at the **Logging Landing** on the
  west bank. Then the robots it brought to strip the wreck turned on it, and it left.
- **Pinewatch's Supply Dish.** The forest hamlet got its supplies by beam, like every remote colony settlement (which the
  twist explains).
- **The hauler's own crew pad.** A small crew-transfer receiver behind the bridge. It still works, badly: it can lift a
  frame and its rig but not a backpack, and it only works while the Bow is not tipped too far.
- **The Lantern.** Woken, it is a receiver of the original pattern, and the best one on the map.

---

## 2. The name

| Name | Why | Notes |
|---|---|---|
| **HULLFALL** (favoured) | Says what happened in one word. Easy to call out ("going Hullfall"). | Original as far as I know; check before it ships. |
| **LANTERN SCAR** | The scar and the thing at the heart of it. Ties to the twist. | Gives away the Lantern before players find it, and depends on the twist. |
| **LONG PATIENCE** | The hauler's name. Quiet and odd, like a colony ship name. | Works best as the name of a raid or a campaign chapter. |

Callouts are English only, like the other maps: the Tail, Ember Field, Hold Aft, Hold Fore, the Spine Gap, the Furrow,
the Bow, the Anvil, the Lantern, Recovery Camp, Fire Lookout, Pinewatch, Sawmill, the Lifeboat, Ranger Post. The map is
on **the big planet** (`maps.ron` `body: "planet"`), like Landfall Valley and Old Haven.

**Not to use:** "WRECK". The inventory already calls a dead frame's container a wreck (`INVENTORY.md` section 9), so no
container or callout here uses that word.

---

## 3. Size, frame and boundary

- **Play area: 1000 × 800 m (0.80 km²)**, x 0..1000 (east), y 0..800 (north). That is **56 % of Landfall Valley**
  (1300 × 1100 m, 1.43 km²). It is a medium map built round one dense centre.
- **Frame:** the project's design frame (metres, x east, y north, z up, origin at the south-west corner). Bevy =
  `(x, z, −y)`, as everywhere.
- **The scar's own frame.** The impact scar is a straight line from its first touch at **(870, 640)** toward the
  south-west, at a bearing of 214°. `s` is metres along it (unit vector (−0.829, −0.559)), `t` metres across it, positive
  to its south-east side (unit vector (0.559, −0.829)). Everything on the wreck is placed in (s, t);
  `layout.py` `q(s, t)` turns it into (x, y).
- **Crossing times at a 7.0 m/s sprint** (`movement.ron`): east to west 143 s, north to south 114 s, corner to corner
  183 s, all as the crow flies. The gorge adds 10-40 s for anyone who has to cross it (section 6).
- **Height range:** the river bed at −12.5 to the Fire Lookout's platform at +40. The highest standing points: the
  Lookout +40, the Tail's roof +28, the Bow's stern end after the third settle +44 (its roof; it is not reachable then).
  **Ceiling clip +60.**
- **Raid size:** 12 players (six spawn zones), up to 16 with S7 and S8 open (DIRECTION_LOG 21 decided 16 for Landfall).
  At 12 it holds 15 players per km², at 16 it holds 20, against Landfall's 11.2. That is intended: Hullfall is a hot map
  with one big centre, not a wide one. **Raid length: 25 minutes** (Landfall's proposal is 30). The settles at 07:00,
  14:00 and 20:00 are spread through it.
- **Boundary**, every edge natural with `player_clip` behind it up to the ceiling:

| Edge | What the player sees |
|---|---|
| North | The ridge's far slope falls away into dense pine. |
| East | Forest and the Forest Road leaving through a deer fence gate (closed, clipped). |
| South | Dense old forest and a deer fence. The river leaves through a clipped culvert under a forest track. |
| West | Steep wooded hills on the west bank. The Logging Landing's track ends at a felled-timber barrier. |

---

## 4. The layout in one view

The scar runs diagonally through the middle, from the Tail in the north-east to the Bow at the gorge in the south-west.
Everything else hangs off it:

- **North of the scar:** the Recovery Camp (150 m from the holds), and behind it the North Ridge with the Fire Lookout and
  the Ridge Mast. The ridge looks down the whole scar: it is the map's high ground.
- **South of the scar:** the Lantern's crater (120 m south-east of Hold Fore), then open forest with the Lifeboat and the
  Sawmill.
- **East:** Pinewatch, a forest hamlet the debris clipped, and the Supply Dish at the south-east corner.
- **West:** the Silt River gorge (34 m wide, 12 m deep) cuts off a strip of west bank with the Ranger Post and the Logging
  Landing. Four ways across: the Gorge Footbridge (north), the Logging Bridge (south), zipline Z2 (one way, west), and the
  Anvil under the Bow's nose (one way west until the second settle, then both ways).

The halves have different characters, like Landfall Valley's:
- **The east side is the wreck's start:** the Tail, the Ember Field, Pinewatch, open burnt woods with long lines.
- **The west side is the wreck's end:** the Bow over the gorge, the Furrow, the river, close pine woods with short lines.

---

## 5. Zones and points of interest

Loot tiers run L1 (low) to L4 (high), as on Landfall Valley. The containers are in section 11.

### 5.1 The Tail (s 30-105): the engine section. L3

- **What it is:** the hauler's stern: three engine bells (12 m across) pointing back up the scar the way it came, the
  drive room behind them, and the cell bay. It broke off first and sits almost upright (rolled 6°). It smokes from a vent
  all raid: the map's tallest landmark is its smoke column, leaning east in the wind.
- **Size and heights:** 75 × 44 m, decks at 0, +7 and +14, the roof at +28 (open through a blown hatch). The bells are
  a cave-like approach from the north-east: you can walk into a bell and up its throat into the drive room.
- **Purpose:** the power key of the map. **SW1a, the Tail breaker**, is in the drive room (+7). The **cell racks** that
  give FUEL CELLS for the Ridge Mast are in the cell bay (+14). Two **fuel valves (V1, V2)** on its flanks set the Ember
  Field alight on demand (section 7).
- **Sightlines:** from the roof (+28) down the Ember Field to Hold Aft (L4, 210 m, broken by the fire smoke). Inside,
  short and boxy: machinery, pipes and catwalks.
- **Cover:** engine casings, pipe runs, catwalk rails (see-through), the bells.
- **Verticality:** three decks joined by two ladder shafts (mantle-sized rungs) and one open steel stair. The roof by a
  ladder shaft. Zipline **Z3** leaves the roof for the east woods (146 m, 10°).
- **Ways in and out:** the bells (north-east), a hull breach on each flank at deck 0, the roof hatch, Z3.
- **Robots:** a cargo walker on deck 0 and a pair of salvage dogs in the drive room. A boss lair (20 %) in the drive room.

### 5.2 Ember Field (s 105-250): the burning debris field. L2

- **What it is:** 145 m of scar floor strewn with hull plates, spilled cargo pods, a broken deck crane and pools of leaked
  fuel. Eight fuel pools (F1-F8) burn in turns (section 7, MV4). The woods either side burned: black-trunked pines with no
  crowns, ash on the ground, so the lines are long and the cover is low.
- **Purpose:** the dangerous, rewarding middle of the east half. Five cargo pods lie here; two sit inside fire pools (F3
  and F6) and can only be looted while their fire is out.
- **Sightlines:** long along the scar (up to 210 m from the Tail's roof), short across it where smoke hangs. A burning
  pool's smoke column is a moving wall: it blocks sight like a smoke grenade while it burns.
- **Cover:** hull plates (waist to head high), pods, the crane's jib lying across the scar, the scar's walls. Little
  height except the plates.
- **Ways in and out:** the scar floor from both ends, down its walls anywhere (35°, walkable), the crawler (MV3) passes
  through it twice a loop.
- **Robots:** three salvage dogs and two spotter drones work the field.

### 5.3 Hold Aft (s 250-335): the rear cargo hold. L3

- **What it is:** the rear half of the cargo spine, 85 × 30 m, rolled 8° to the south-east. Its top split open along the
  spine: five open bays you look down into from the top deck.
- **Heights:** tank top −1, mezzanine +5, catwalk +10, top deck +16 (± 2.1 m across the roll).
- **Purpose:** the first big loot room on the way in from the east. It is the high end of the **Spine Gap**.
- **How the tilt plays:** 8° is below the 11.4° line, so it plays almost flat. Slides across it last longer than on flat
  ground (about 39 m from a sprint instead of 11.6 m) but never gain speed.
- **Sightlines:** down into the bays from the top deck; along the hold on the catwalk (80 m). From the Ridge Mast hill
  onto its top deck (L2, 295 m).
- **Cover:** cargo pods and racks in the bays, bay walls, frames.
- **Ways in and out:** the broken aft end (scar floor, a 3 m step up through the torn frames, mantle), two side breaches,
  the top deck from zipline **Z4** (from a ridge spur, 226 m, nearly flat: a long, exposed ride), and the Spine Gap.
- **Robots:** a deck turret on the north rim of the top deck that covers the scar floor north of the hull.

### 5.4 The Spine Gap and Hold Fore (s 335-434): the drift deck. L3, L4 in its strongroom

- **The Spine Gap** is the 14 m break between the holds. Two ways over:
  - **SW3, the spine ramp:** the aft hold's cargo ramp, lowered by a lever at either end, bridges mezzanine to mezzanine
    (+5 to +4). Section 7.
  - **A jet across the top:** from Hold Aft's top deck (+16) to Hold Fore's (+12), 14 m with a 4 m drop. Light and
    Medium halos make it; a Heavy halo only just does (section 6.3). Falling short drops you to the scar floor (−4): 20 m
    down from the deck, 13 m over the free drop, 156 HP to the legs. The ramp is the safe way.
- **Hold Fore** is the front half of the spine, sunk deeper and **rolled 18° to the south-east**: the drift deck.
  - Heights on its centre line: tank top −2, mezzanine +4, catwalk +8 (on the high north side only), top deck +12
    (± 4.6 m across). Its low side is dug 5 m into the scar floor.
  - Its cargo slid to the low side, so the high side is open floor and the low side is a jumble of pods and racks: the
    cover is all downhill.
  - **The drift:** 18° is over the 11.4° line. A slide from the high side downhill speeds up (+2.1 m/s²) and hits the
    13 m/s cap in about 1.5 s. The fast way from the catwalk to the low side is a slide; the way back up is a walk (you
    walk uphill at full speed) or a jump, never a slide.
  - **MV2, the hold trolley,** still runs along the roof frames and moves cargo pods from one end to the other (section 7).
  - **The strongroom:** the cargo master's cage at the fore end (+4) holds the hold's secure box (L4). Its door is a
    bulkhead (SW2).
- **Purpose:** the best loot in the wreck outside the Lantern, and the crossroads between east and west. **SW1b, the
  junction,** is on its south flank, where the recovery crew spliced their cable.
- **Sightlines:** from its top deck's high edge down to the Lantern's crater floor (about 110 m, section B-B). Along the
  hold, 80 m on the catwalk.
- **Ways in and out:** the Spine Gap (ramp or jet), the fore end (torn open onto the Furrow), three breaches along the low
  side at scar-floor level (crouch through), the top deck.
- **Robots:** a deck turret on the south rim, two salvage dogs inside. The Castaway passes through on its patrol.

### 5.5 The Furrow (s 434-560): the torn trench. L2

- **What it is:** where the bow tore free and ploughed on: 126 m of deeper trench (floor −6), scattered pods, the snapped
  **keel spar** (a steel beam lying at 26° from the floor up to the Bow's broken stern end), and the recovery crew's lattice
  **derrick** (+24).
- **Purpose:** the approach to the Bow from the east, and the jump-off for zipline **Z2**: from the derrick's top across
  the gorge to the west bank (171 m, 7°). A one-way crossing west, fast and exposed.
- **Cover:** pods, the spar's root, the derrick's base, the trench walls. The crawler turns here.

### 5.6 The Bow (s 560-650): nose-down over the gorge. L3, L4 on the bridge

- **What it is:** the hauler's front section, 90 m long, 32 m wide, 20 m deep, resting on the gorge's east rim with its
  nose over the river and its broken stern end propped on the keel spar. It is **pitched nose-down 10°** at the start of
  the raid and tips further at each settle (**MV1, the Settle**, section 7): 14°, 18°, 22°.
- **Inside:** three decks parallel to the keel: the **keel walk** (a corridor down its whole length), the **crew deck**
  (cabins, mess, medbay, the **crew pad E4**) and the **bridge** at the front (+14 at the start), with big windows over
  the gorge and the west bank.
- **How the tilt plays:** every floor in the Bow is a slope, and the slope grows:
  - **Start, 10°:** slides fade very slowly (−0.45 m/s²): a slide from the stern end carries almost the whole 86 m
    keel walk. Walking is normal.
  - **After 07:00, 14°:** slides downhill speed up a little.
  - **After 14:00, 18°:** the keel walk is a chute: from the stern end to the bridge bulkhead in about 7 s.
  - **After 20:00, 22°:** 13 m/s in about a second. The keel walk drops 32 m from end to end.
  - Uphill slides die at once (−10.9 m/s² at 22°). Uphill walking keeps its full speed.
  - Loose props in the Bow (chairs, crates) are placed against the downhill walls as if they slid there; each settle
    adds a few more (art only).
- **Ways in and out change with the settles** (section 7 has the table):
  - the stern end, over the keel spar (walk at the start; a mantle after settle 1; a jet after settle 2; gone after
    settle 3, when the stern is 26 m up);
  - the **lip breach**, a torn gash where the hull rides the rim, at ground level on the north side: always open;
  - the roof, by a jet from the spar's top (start and settle 1 only);
  - the nose, onto **the Anvil**, a rock stack in the gorge (top −8): a one-way jet-hop west at the start, both ways from
    settle 2, a walk from settle 3. From the Anvil the recovery crew's scaffold stair climbs the west cliff.
- **Purpose:** the west half's prize: crew lockers, the captain's safe on the bridge (L4), the crew pad extract, and a
  boss lair (30 %). It is the closest big POI to the west spawns, but they have to cross the gorge to reach it.
- **Sightlines:** the bridge windows look west over the gorge onto the west bank and the Logging Landing's track (L3,
  about 210 m). Inside, short lines down slopes: whoever is uphill sees over cover onto whoever is downhill, and whoever
  is downhill has cover that slid down with them.
- **Robots:** two salvage dogs on the crew deck.

### 5.7 The Lantern (crater at (613, 322)). L3 crater, L4 vault

- **What it is:** a smooth pearl-white spindle 26 m long and 8 m thick, with three swept fins and a seam of mint light
  along it, lying tilted 28° in a 70 m crater whose floor fused to glass (floor −6). It is the only thing on the map that
  is not colony-made, and it must look like it: no panel lines, no stencils, one continuous curve.
- **Inside:** a small **vault** (6 × 14 m) through a seam in its side, holding two **ark caches** (L4). The seam opens
  with a **LANTERN KEY** (the boss drops it) or by itself while the Lantern is awake.
- **Purpose:** the map's event. **SW1, the wake-up,** turns it into extract **E3** for 90 s (section 7 and 10). It is the
  boss's main lair (50 %).
- **Sightlines:** the crater is a bowl: anyone on the rim sees its floor, and anyone on the floor sees only the rim and
  the sky. From Hold Fore's high deck (110 m) and from the south berm of the scar.
- **Cover:** the spindle itself, its fins, three glass ridges thrown up by the impact (waist high, bullets stop), and
  the rim.
- **Ways in and out:** the rim anywhere (the inner slope is 28°, walkable; sliding down it gains speed), a cut in the rim
  on the south side where the recovery crew drove in.

### 5.8 Recovery Camp ((540, 600)). L2, L3 in the site office

- **What it is:** the salvage contractor's camp, left in a hurry: site cabins stacked two high, light towers, gensets, a
  fuel bowser, cable reels, a scissor lift, portable toilets, and the **crawler depot** where the salvage crawler (MV3)
  starts and ends its loop. Mesh fence panels on blocks, as at Showhome's worksite. Most of its parts are already in the
  prop catalogue (section 14).
- **Purpose:** the north side's loot stop and the way down from the ridge: zipline **Z1** lands here from the Fire
  Lookout (160 m, 12°).
- **Cover and height:** cabins (roofs +2.9 and +5.8, reached from the bowser's ladder and a stair), the light towers'
  bases, gensets, cable reels.
- **Robots:** a cargo walker parked in its bay (asleep until shot or the camp alarm sounds) and a camp turret on a cabin
  roof. Two AI players spawn here.

### 5.9 North Ridge: the Fire Lookout and the Ridge Mast. L1-L2

- **The ridge** rises to +24 along the north edge and looks down the whole scar. It is the sniper's ground, and the one
  place the map's long lines live on purpose.
- **The Fire Lookout ((430, 735)):** a timber fire tower on the crest, platform at +40 (16 m tower). From it: Hold Fore's
  top deck (L1, 336 m), the Lantern's rim (452 m), the Recovery Camp. It is open on all sides, and the cab has a stair
  inside, so whoever holds it is seen by everyone on the scar.
- **The Ridge Mast ((700, 762), base +26):** the contractor's beam mast, extract **E2**. It needs a FUEL CELL (section 10).
  It sees down onto Hold Aft (L2, 295 m).

### 5.10 Pinewatch ((905, 430)). L2

- **What it is:** a forest hamlet of six timber cabins, a clinic, a general store with a charging stop, and a water
  tower. A hull plate from the Tail sliced through one cabin and stands in it like a blade.
- **Purpose:** the east side's town loot (cabinets, the clinic's medical boxes) and its close fights. Two AI players
  start here.
- **Cover:** houses with interiors (outer walls stop bullets, inner walls can be shot through), fences, cars left on the
  road with their doors open (DIRECTION_LOG 19: the world is abandoned).

### 5.11 The Lifeboat ((742, 196)). L3

- One of the hauler's escape capsules came down in the south woods and never opened. A small, contested L3 spot in the
  middle of nowhere: two sealed crew lockers and a medical box inside. Its hatch is jammed: opening it takes a 4 s hold of
  F (the SCRAP CLAW frame pries it in 2 s, like crates, DIRECTION_LOG 30).

### 5.12 Sawmill ((485, 135)). L2

- A mill shed, log decks (stacks of logs: big, bullet-proof cover), a log pond and a conveyor, beside the Logging Bridge.
  The south road's crossing point. Two AI players start here.

### 5.13 West bank: Ranger Post ((118, 520)) and the Logging Landing ((58, 198)). L1-L2

- **The Ranger Post:** a small forest-ranger cabin with a radio mast and a lookout deck (+4). L1-L2.
- **The Logging Landing:** a skidder landing at the end of the logging track, with stacked timber, a felled-timber barrier
  at the map edge, and the contractor's survey mast: extract **E1**.
- **The river bank** inside the gorge: gravel bars at −12 along the river, reached from the Anvil's stair and from steps
  under the Logging Bridge. A low, hidden route between the bridge and the Bow's nose (water is shallow over gravel here:
  a visual layer you wade through, as loud as a sprint).

### 5.14 Debris strays. L1

- A cargo pod hanging in pines north of the scar ((660, 690)), a drive fin standing in the woods west of the Furrow
  ((300, 470), on the west bank's edge of the gorge), the hull plate in Pinewatch. Each holds one pod or ground loot.

---

## 6. Movement

All numbers come from `game/assets/data/movement.ron` and `game/crates/vetf_sim/src/movement/mod.rs`.

### 6.1 The limits the layout is built to

| Rule | Value | Where it comes from |
|---|---|---|
| Walkable slope | up to **46°** | `ground.max_slope_deg` |
| Step | 0.35 m | `ground.step_height` |
| Mantle | ledges 0.6-2.2 m | `mantle` |
| Running jump on flat ground | about 4.5 m (airtime 0.65 s at 7 m/s) | `jump_v0` 6.16, `gravity` 19 |
| Slide-jump | about 5.8 m (9 m/s kept) | `slide.boost` 3, `jump_keep_frac` 0.9 |
| Jet rise from standing | Light 5.65 m, Medium 5.25 m, Heavy 4.65 m | `jetpack.max_rise_m` |
| Free drop | 7 m, then 12 HP a metre to the legs | `fall_damage` |
| Zipline | 8-13 m/s, 11 on the flat | `zipline` |

Design rules that follow:
- **Ledges up to 2.2 m:** anyone mantles. **2.2-4.6 m:** a jet, any halo. **4.6-5.6 m:** Light halos only (a few
  shortcuts on purpose, marked in build mode). **Over 5.6 m:** a stair, a ladder or a zipline.
- **Gaps:** up to 4.5 m with a sprint-jump, up to 5.8 m with a slide-jump, up to 14 m with a jet only when the far side is
  at least 3-4 m lower. Every authored gap gets a movement test with all three halo weights (section 16).
- **No drop on a main route is over 7 m.** The deadly ones (the stern end after the third settle, the gorge) are edges
  you have to walk off on purpose.

### 6.2 How tilted floors play

The movement code keeps horizontal speed on any walkable slope: **walking or sprinting uphill is as fast as on the flat**,
and the ground snap (0.6 m reach) keeps you stuck to a slope going down. Only slides feel a slope: their friction is
3.75 m/s², and downhill they gain 19 × sin θ along the slope (from 8°, `slide.downhill_min_deg`). The two cancel at
**11.4°**, the number that sorts every tilted floor in the map:

| Tilt | Where | A straight downhill slide | Uphill slide |
|---|---|---|---|
| 6° | the Tail | below the 8° line: a flat slide (1.7 s, 11.6 m) | as flat |
| 8° | Hold Aft | −1.11 m/s²: lasts 5.8 s, about 39 m | dies in 0.5 s |
| 10° | the Bow at the start | −0.45 m/s²: about 14 s, the whole keel walk | dies in 0.4 s |
| 14° | the Bow after 07:00 | +0.85 m/s²: speeds up gently | dies at once |
| 18° | Hold Fore; the Bow after 14:00 | +2.1 m/s²: 10 to 13 m/s in 1.4 s | dies at once |
| 22° | the Bow after 20:00 | +3.4 m/s²: 13 m/s (the cap) in about 1 s | dies at once |
| 26-35° | the keel spar, the scar walls | +4.6 to +7.1 m/s² | dies at once |
| 28° | the crater's inner slope | +5.2 m/s²: a fast drop into the bowl | dies at once |
| over 46° | hull plating, the gorge cliffs | not ground: you slide off it in the air | |

What this gives play:
- **Downhill is fast and committed.** A slide down the drift deck or the Bow's keel walk is the fastest way through, but
  it ends at the bottom with your back to whoever is uphill.
- **Uphill holds the angle.** On a slope the uphill player sees over cover onto the downhill one. The downhill side has
  the cover (everything slid down). The fights inside the holds and the Bow are about that trade.
- **Across a slope:** a slide across a tilted deck curves downhill (the steer is 90° a second). Hold Fore's drift is
  built so that slides across it end in the pods on the low side.
- **Bots** walk tilted decks like any slope; the royale's nav grid takes up to 40° (`royale/nav.rs`), so every deck
  stays on it. The Bow needs one nav graph per stage (section 16).
- **The camera stays level.** Nothing tilts the view; the slope is read from the floor, the walls and the props.

### 6.3 Gaps, jets and drops on the map

| Where | What | Who makes it |
|---|---|---|
| Spine Gap (top decks) | 14 m across, 4 m down | Light, Medium; Heavy just (estimate: about 15 m of jet-jump reach with a 4 m drop). Test it. |
| Spine Gap (SW3 ramp) | walk, 14 m at 4° | everyone, while it is down |
| Bow nose to the Anvil, start | 13 m across, 5.3 m down | Light, Medium jet-hop. One way. |
| Bow nose to the Anvil, after 07:00 | 5 m across, 4.1 m down | sprint-jump, everyone. One way. |
| Anvil to the nose, after 14:00 | 1.6 m across, 2.3 m up | jump and mantle, both ways |
| Keel spar to the stern end | walk at the start; 1.5 m mantle after 07:00; 4.2 m jet after 14:00; 9 m after 20:00 (gone) | |
| Spar top to the Bow's roof (start) | 4 m up | jet, any halo |
| Crew-pad deck to the scar floor (side window) | about 12 m down | 5 m over the free drop: 60 HP to the legs. A way out under pressure. |
| Tail roof to Ember Field | Z3 or the ladder shaft | |

### 6.4 Ziplines

| Line | From | To | Length | Fall | Ride |
|---|---|---|---|---|---|
| **Z1** | Fire Lookout platform (+40) | Recovery Camp (+5) | 160 m | 35 m (12°) | ~13 s, fast |
| **Z2** | Furrow derrick (+24) | west bank (+3), across the gorge | 171 m | 21 m (7°) | ~15 s; one way west |
| **Z3** | Tail roof (+28) | east woods (+2) | 146 m | 26 m (10°) | ~12 s; the Tail's back door |
| **Z4** | ridge spur below the Mast (+22) | Hold Aft's top deck (+16) | 226 m | 6 m (1.5°) | ~21 s, slow and seen from everywhere: a gamble |

Every zipline runs downhill one way and can be ridden back up at the zipline's own speed (8-13 m/s); the arrows on the
plan mark the way down.

### 6.5 Main routes and travel times

Straight legs at 7 m/s, through the nearest crossing when a gorge is in the way (`layout.py` prints these):

| Spawn | Side | → Hold Fore | → the Bow | → the Tail | → the Lantern | Its extracts |
|---|---|---|---|---|---|---|
| S1 North-West Woods | W | 85 s (FB) | 82 s (FB) | 116 s (FB) | 101 s (FB) | E5 160 s, E2 103 s, E3 101 s, E4 82 s |
| S2 Gorge West | W | 98 s (FB) | 94 s (FB) | 129 s (FB) | 111 s (LB) | E5 150 s, E2 116 s, E3 111 s, E4 95 s |
| S3 South-West Pines | W | 70 s (LB) | 50 s (LB) | 112 s (LB) | 63 s (LB) | E5 102 s, E2 124 s, E3 63 s, E4 49 s |
| S7 Far South-West (16) | W | 106 s (LB) | 86 s (LB) | 149 s (LB) | 100 s (LB) | E5 138 s, E2 152 s, E3 100 s, E4 86 s |
| S4 North-East Woods | E | 73 s | 103 s | 30 s | 79 s | E1 150 s (Anvil), E2 29 s, E3 79 s, E4 105 s |
| S5 East Edge | E | 66 s | 89 s | 50 s | 54 s | E1 135 s (Anvil), E2 78 s, E3 54 s, E4 91 s |
| S6 South-East Woods | E | 70 s | 76 s | 85 s | 53 s | E1 111 s (LB), E2 109 s, E3 53 s, E4 77 s |
| S8 Ridge Top (16) | E | 53 s | 75 s | 46 s | 68 s | E1 116 s (FB), E2 22 s, E3 68 s, E4 76 s |

FB = Gorge Footbridge, LB = Logging Bridge. Add 10-20 % for real paths through the woods.

- **West spawns** are next to the Bow but must cross the gorge; their always-open extract (E5) is across the map.
- **East spawns** are next to the Tail and the Lantern; their always-open extract (E1) is on the west bank, and their
  fastest way there is through the Bow and down onto the Anvil.
- So, as on Landfall Valley, **everyone crosses the middle at least once.**

The named lanes:
1. **The scar floor:** Tail → Ember Field → the holds → the Furrow → the Bow. Fast, the crawler's road, watched from the
   ridge and the berms.
2. **The north berm:** the Recovery Track along the top of the scar's north wall, from the camp to the Tail. Looks down
   into the scar; the burnt woods give it no cover.
3. **The south woods:** Pinewatch → Lifeboat → the Lantern → the Furrow. Covered, slower, the flank.
4. **The ridge:** Lookout ↔ Mast along the crest. High and slow; Z1 and Z4 drop off it.
5. **The riverbed:** Logging Bridge → gravel bars → the Anvil → the Bow's nose. The rat route, and the only way into the
   Bow that no one on the scar sees.

### 6.6 Key sightlines

| Line | Length | Note |
|---|---|---|
| L1 Fire Lookout → Hold Fore's top deck | 336 m | the ridge's main line. Broken by the trolley's pods when they pass and by the Ember smoke when the wind carries it. |
| L2 Ridge Mast → Hold Aft's top deck | 295 m | covers Z4's landing. |
| L3 the Bow's bridge → the west bank | about 210 m | covers the Logging Landing's track and Z2's landing. |
| L4 the Tail's roof → Ember Field | 210 m | broken by the burning pools' smoke. |
| The scar's own length | 650 m end to end | no straight line on the scar floor longer than about 180 m: the holds lie across it, and the Ember smoke, the crane jib and the keel spar break it. |

---

## 7. Moving and interactable objectives

Two kinds, as Harbour Yard's crane and the doors do today:
- **Scripted movers** are a pure function of the match's tick: where they are depends only on the time into the raid
  (`Level::pose_scripted`, `maps::scripted_at`, `CollisionWorld::set_scripted`), so the host and every client agree with
  nothing sent. A player standing on one rides it (`CollisionWorld::carry`).
- **Switches** are set by a player (F). Each switch has one replicated value, **the tick it was last fired** (an
  `Option<u32>` per switch, sent with the doors' states, `Level::pose_doors`). What it moves is then a pure function of
  the tick and that value. The host decides who fired it and when.

Every number below goes in data: a new `game/assets/data/hullfall.ron` (sketch at the end of this section).

### MV1. The Settle (scripted; the Bow)

- **Trigger:** the raid clock. **07:00, 14:00 and 20:00** (data). Fixed times keep it a pure function of the tick; a
  per-raid jitter of ±60 s could come later if the match-start message carries the raid seed to clients.
- **Warning:** 20 s before, the Bow groans (a low metal sound map-wide, loud inside), dust falls from every ceiling
  inside, the emergency lights flicker, loose props rattle. A HUD-free tell: you hear and see it.
- **The move:** over 6 s the whole Bow slides 4 m along its keel toward the gorge and tips 4° further, pivoting on the
  rim lip. A shower of debris falls into the gorge.

| Stage | From | Pitch | Nose tip | Stern end | What changes |
|---|---|---|---|---|---|
| 0 | start | 10° | −2.7 | +12.9 | stern-end entry over the spar on foot; nose → Anvil only by a jet-hop west |
| 1 | 07:00 | 14° | −3.9 | +17.8 | spar entry needs a mantle; nose → Anvil is a sprint-jump; slides start to gain |
| 2 | 14:00 | 18° | −5.7 | +22.1 | spar entry needs a jet; **the Anvil works both ways**; keel walk is a chute; two crew-deck bulkheads jam shut and the bridge bulkhead jams open |
| 3 | 20:00 | 22° | −8.0 | +25.7 | stern entry gone; the nose rests on the Anvil (a walk); **E4 shuts down**; the roof is out of reach |

- **What it does to play:** the Bow is three different buildings in one raid. Early it is a west-side loot stop with a
  back door; by the middle it is a fast chute with a new crossing at the nose; at the end it is a steep slope you can
  only enter from the lip breach and the Anvil, and its extract is dead.
- **In code:** the Bow's brushes are built in its own hull frame and posed each tick by a rotation about the lip's pivot
  line plus a slide along the keel, eased over the 6 s of each settle (the same easing as the crane's legs). Planes are
  rotated, so the brushes are general convex brushes, not boxes (already supported: `Brush` is a list of planes, as
  ramps and the Showhome v3 roofs use). For `carry`, each brush's "moved" vector is the displacement of the point under
  the player (the rotation is slow: 1° in 1.5 s), so a player inside rides the settle. Anyone a settle would push into
  geometry is moved out on the open side, as when the yard crane's box comes down. At most three settles a raid, so
  the four poses can be built once at load and interpolated.
- **Data:** `settle: (times_s: [420, 840, 1200], warn_s: 20, move_s: 6, pitch_deg: [10, 14, 18, 22], slide_m: 4,
  pivot: (s: 645, z: -2), pad_off_stage: 3)`.

### MV2. The hold trolley (scripted; Hold Fore)

- **What it is:** the hold's own cargo handler, a trolley on a rail along the roof frames (+14.5) with a spreader. Still
  on emergency power, still trying to unload: it lifts a cargo pod at one end of the mezzanine, carries it the length of
  the hold, and sets it down at the other end. Two pods, so the cover on the mezzanine moves from end to end.
- **Timing:** a loop of about 2 minutes: hoist (6 s), travel 70 m at 1.6 m/s (44 s), lower and let go (8 s), rest (6 s),
  back for the other pod. The hung pod clears the mezzanine by 4.6 m, so it never hits a head; it is set down only on two
  marked bays.
- **What it changes:** the mezzanine's cover swaps ends every minute; a pod passing over is a moving wall against the
  Lookout's line onto the top deck (L1). Players can stand on a set-down pod (a step up to the catwalk) and on a hung one
  (it carries them; a jump onto it from the catwalk is 2.6 m down).
- **Loot:** the moving pods are not lootable (a container on a mover is a later idea). The pods are scenery cover.
- **In code:** exactly Harbour Yard's crane pattern (`crane::legs`, `crane::pose`) with one axis.

### MV3. The salvage crawler (scripted; the scar)

- **What it is:** the contractor's tracked salvage carrier (14 × 7 m, a flat deck at 3 m, a cab at 5 m, a small deck
  crane folded down), still running its last route. Colony yellow, slow, unstoppable.
- **Route:** out of the camp depot, down the Recovery Track into the scar, east along the scar's north side to the Tail,
  round, back west along the south side past the holds to the Furrow, and up the spur to the camp. **1,021 m at 2.5 m/s
  with four 20 s stops (Tail, Ember Field, Hold Fore, Furrow): about 8 minutes a loop.**
- **What it changes:** a big piece of cover crossing the open scar, at a walking pace. It is how a squad crosses the
  scar under the ridge's guns: walk beside it, or ride its deck (it is low enough to mantle onto: 3 m, a jump and
  mantle). Its stops put it beside Hold Fore's breaches and the Tail's flank for 20 s.
- **Rules:** like Harbour Front's trucks: **it pushes, it never hurts.** Two seconds before it moves off it sounds a horn
  and flashes an amber beacon; reversing, it beeps. Its route keeps 1.5 m of clear floor on at least one side
  everywhere. It cannot be damaged. Bullets stop on it (`Phys::MetalHeavy`).
- **In code:** a path follower on the tick (points, speed, stops), its collision two boxes (body and cab), rotated to its
  heading. A test checks it never overlaps a hull, a fire pool's centre or another mover at any tick of its loop.

### MV4. The Ember Field fires (scripted, plus two valves)

- **What it is:** eight fuel pools (F1-F8, radius 4-7 m) that flare, burn and die down on their own, each on a **90 s
  cycle**: 40 s burning, 10 s dying, 40 s out, with set phase offsets so three to five burn at once.
- **What it changes:** the routes through the field open and close; each burning pool's smoke column blocks sight like
  a smoke grenade (the existing smoke look, `throwables.ron`). Two cargo pods sit in pools F3 and F6: their loot is only
  reachable while those are out.
- **Damage:** a burning pool hurts like the molotov's fire (`throwables.ron` burn numbers): the feet in it burn. A fire
  never spreads past its pool.
- **The fuel valves V1 and V2 (switches),** one on each flank of the Tail: hold F for 2 s to open a valve; fuel runs
  down the field and **every pool on that side flares at once for 30 s**, out of its cycle. Then the valve is dry for
  3 minutes (it shows: the wheel spins back). A way to cut the field in half for a fight, or to burn out a camper.
- **Smoke puts fire out** (DIRECTION_LOG 18 already): a smoke grenade on a pool douses it for the rest of its burn.
- **In code:** each pool's state is a function of the tick and the two valves' fired ticks. The host deals the burn,
  as for molotovs.

### SW1. Wake the Lantern (switches; the map's event)

1. **SW1a, the Tail breaker** (the drive room, +7): hold F for 5 s. The hauler's surviving cells feed the recovery
   crew's cable: a line of lights runs from the Tail down the south side of the scar over 30 s, visible from anywhere on
   the map.
2. **SW1b, the junction** (Hold Fore's south flank, at the scar floor): hold F for 3 s, within **4 minutes** of the
   breaker. If nobody sets it in time, the breaker trips back and the lights die. A squad can split, or one player can
   run it (the Tail to the junction is 325 m, 46 s).
3. **The spin-up:** 60 s. The Lantern's seam brightens, a tall mint light rises from it (seen from the whole map), and a
   low tone builds. **Every robot within 150 m wakes and comes to the crater**, and two reinforcement waves come in
   (section 8).
4. **E3 opens for 90 s**: anyone who stands 8 s in the beam ring (r 12 m, on the crater floor) goes up with everything
   they carry. The vault's seam opens while it is awake.
5. **Once a raid.** After the window it goes dark for good (data: `lantern.uses: 1`).

- **What it changes:** a map-wide signal that pulls every team to one bowl at a known time, as a timed extract does
  (Landfall's X2), but one that someone has to make happen, and that the makers know about first.
- **In code:** two switches with fired ticks; the light, the extract and the vault seam are functions of them.

### SW2. Bulkheads (switches; the holds, the Bow and the Tail)

- About **12 sliding bulkhead doors** (9 shown on the plan; build mode places the rest). A wall panel on each side:
  F closes or opens it in 2 s. Closed, it stops bullets and players.
- They cut a corridor or a hold in two: hold a door shut behind you, or close one on a team coming up the keel walk.
- **The Settle jams some** (stage 2: two on the crew deck jam shut, the bridge's jams open): the Bow's inside changes.
- **The boss uses them** (section 8).
- **In code:** the existing door system (`interact::DoorSpec`, `DoorState`) with a new sliding kind.

### SW3. The spine ramp (switch; the Spine Gap)

- The aft hold's cargo ramp. A lever at each end (F, 1 s). It lowers in 4 s, stays down 45 s, raises in 4 s, then is
  locked for 30 s. While it is down the gap is a walk (14 m at 4°); while it is up, only a jet crosses at the top.
- Lowering it is loud (a hydraulic whine and a siren light): everyone nearby knows someone is crossing.
- **In code:** one switch with a fired tick; the ramp's angle is a function of the tick since it was fired.

### Data sketch: `game/assets/data/hullfall.ron`

```ron
// HULLFALL's movers and switches (design/maps/colony_wreck/MAP.md section 7). Times in seconds of raid clock.
(
    settle: (times_s: [420, 840, 1200], warn_s: 20.0, move_s: 6.0, pitch_deg: [10.0, 14.0, 18.0, 22.0],
             slide_m: 4.0, pivot: (s: 645.0, z: -2.0), pad_off_stage: 3, jam_shut: ["crew_1", "crew_2"], jam_open: ["bridge"]),
    trolley: (rail_z: 14.5, spots_s: [356.0, 426.0], hoist: (1.0, 1.5), travel: (1.5, 1.6), rest_s: 6.0, latch_s: 1.0,
              clear_m: 4.6),
    crawler: (speed_mps: 2.5, turn_mps: 1.5, stops: [(at: 3, s: 20.0), (at: 6, s: 20.0), (at: 10, s: 20.0), (at: 12, s: 20.0)],
              horn_s: 2.0, size: (14.0, 7.0, 5.0), deck_z: 3.0),
    fires: (period_s: 90.0, burn_s: 40.0, fade_s: 10.0,
            pools: [("F1", 120, -12, 6, 0), ("F2", 140, 14, 5, 22), ("F3", 160, -2, 7, 45), ("F4", 180, 18, 5, 67),
                    ("F5", 196, -18, 6, 11), ("F6", 212, 6, 6, 56), ("F7", 228, -8, 5, 33), ("F8", 240, 20, 4, 78)],
            valves: [(id: "V1", side: South, flare_s: 30.0, dry_s: 180.0, hold_s: 2.0),
                     (id: "V2", side: North, flare_s: 30.0, dry_s: 180.0, hold_s: 2.0)]),
    lantern: (breaker_hold_s: 5.0, junction_hold_s: 3.0, junction_window_s: 240.0, cable_run_s: 30.0,
              spin_up_s: 60.0, open_s: 90.0, uses: 1, ring_r: 12.0, stand_s: 8.0, wake_radius_m: 150.0),
    bulkheads: (close_s: 2.0),
    ramp: (hold_s: 1.0, lower_s: 4.0, down_s: 45.0, lock_s: 30.0),
)
```

---

## 8. Spawns: players, AI players, robots and the boss

### 8.1 Player drop pods

Frames arrive by drop pod (`LORE.md`). Each spawn zone is a pod landing strip at the map's edge: the squad's pods come
down together (the 3-4 s pod descent already hides the load, DIRECTION_LOG 23), crack open, and stay as husks: scenery
and cover, with nothing inside.

| Zone | Side | Rect (design m) | Open |
|---|---|---|---|
| S1 North-West Woods | W | x 0..16, y 600..700 | always |
| S2 Gorge West | W | x 0..16, y 330..430 | always |
| S3 South-West Pines | W | x 250..350, y 0..16 | always |
| S4 North-East Woods | E | x 850..950, y 784..800 | always |
| S5 East Edge | E | x 984..1000, y 250..350 | always |
| S6 South-East Woods | E | x 760..860, y 0..16 | always |
| S7 Far South-West | W | x 0..16, y 40..120 | 16-player raids |
| S8 Ridge Top | E | x 500..600, y 784..800 | 16-player raids |

- Three points a zone, a squad together, solos spread as on Landfall Valley. The closest pair is S1-S2 (270 m, dense
  woods between them); every other pair is 300 m or more.
- Spawns are at the raid's start only, so a spawn beside an extract (S8 by the Ridge Mast, S2 by the Logging Landing)
  is not a trap: those extracts belong to the other side or need a cell.

### 8.2 AI players

Bot frames (the existing bot system) run as rival scavengers:
- **At the start:** five, at the Recovery Camp, Pinewatch, the Sawmill, the Ranger Post and the Lifeboat (grey diamonds
  on the plan). They loot their spot, then roam toward the wreck.
- **Two waves of three** at 06:00 and 14:00, from the spawn zones no player used. They head for the holds.
- They extract like players (any open extract), so a late-raid E3 can have bots in it.

### 8.3 Robot machines (PvE; to reconcile with `design/systems/ENEMIES.md`)

The lore for this map: **the contractor's salvage machines**, left running on a corrupted order ("strip the claim,
defend the claim"). They are colony-made, yellow and grey, worn. The class names below are placeholders for whatever
`ENEMIES.md` calls them.

| Group | Where | Make-up | Spawn chance | Behaviour |
|---|---|---|---|---|
| Ember pack | Ember Field | 3 salvage dogs, 2 spotter drones | 100 % | The dogs work the debris (cutting torches); the drones circle at 25 m and call the dogs onto anyone they see. They avoid burning pools. |
| Tail crew | the Tail | 1 cargo walker (deck 0), 2 dogs (drive room) | 80 % | The walker holds the drive-room stair; it is slow and armoured, with a rivet gun. EMP stuns it longer. |
| Deck turrets | Hold Aft (north rim), Hold Fore (south rim) | 1 each | 100 % | The hauler's own point-defence turrets, re-aimed down. Fixed; 120° arc over the scar floor; can be EMP'd or destroyed (they drop nothing). |
| Hold pair | Hold Fore | 2 dogs | 70 % | Patrol the mezzanine; use the drift (they slide downhill too). |
| Bow pair | the Bow, crew deck | 2 dogs | 60 % | Hold the crew deck; come down the keel walk at speed. |
| Camp security | Recovery Camp | 1 cargo walker (asleep), 1 camp turret | 100 % | The walker wakes when shot or when the camp's alarm goes off (a tripwire on the gate). |
| Forest patrols | north woods, south woods | 2 pairs of dogs | 50 % each | Walk fixed loops along the berms and through the south woods. |
| Lantern waves | from the Tail and the Furrow | 2 waves: 4 dogs + 1 drone, then 3 dogs + 1 walker | only when the Lantern wakes | They converge on the crater during the spin-up and the open window. |

### 8.4 The boss: THE CASTAWAY

- **What it is (lore, with the twist):** a frame of an old pattern from the players' own civilisation: tall, slender,
  pearl-white panels gone chalky, a single mint lens, a long coat of salvaged hull fabric. It is run by the copy of a
  mind stored in the Lantern, the old expedition's keeper, who still thinks this is their ship and the frames are
  looters. It talks on the open link as it fights (short voice lines or glyphs: "you're not crew", "get off my ship").
  Original design; without the twist it becomes a colony security chief in a heavy work frame.
- **Spawn chance: 35 % a raid** (data). Where:

| Lair | Chance | Where it waits |
|---|---|---|
| The crater | 50 % | inside the Lantern's vault, coming out to the spindle's fins |
| The Bow's bridge | 30 % | at the bridge windows, watching the gorge with a long gun |
| The Tail's drive room | 20 % | by the breaker |

- **Guards:** two **Hollows** (older frames of the same pattern, run by fragments of the same copy: one with a shotgun,
  one with a DMR) and two **re-flagged salvage dogs** (their lamps turned mint, so they read as the boss's).
- **Patrol:** the triangle **crater → Hold Fore → the Bow's bridge → crater**, one round in about 6 minutes, stopping
  2 minutes at each lair. It crosses the scar on the crawler's stops (when the crawler is beside Hold Fore), never across
  the open floor alone.
- **Behaviour:**
  1. **Watch:** at a lair it holds a high angle (the bridge windows, the spindle's fin, the drive-room catwalk) with a
     DMR-class gun.
  2. **Hunt:** when it or a guard is shot, or when anyone fires SW1a, it goes after the nearest team. It **closes
     bulkheads** behind players (SW2) to split them, and **opens a fuel valve** (V1 or V2) to burn a team out of the
     Ember Field. The guards push; it flanks.
  3. **Relink:** once a fight, at 40 % health, it falls back to the Lantern and re-links: 8 s on the spindle refills
     its shield. An EMP or 150 damage during those 8 s breaks it off.
  4. **The wake-up:** if the Lantern wakes, the Castaway goes to the crater and stays there ("the ship is calling"),
     and fights anyone in the beam ring. Waking the Lantern while the boss is alive is the hardest version of E3.
- **Drops:** the **LANTERN KEY** (always; opens the vault's two ark caches without waking the Lantern), its gun with a
  rare optic, a stack of 6 halo cores, and later a cosmetic (its lens, for a frame's head).
- Its health, armour and damage go in `ENEMIES.md`'s boss data; it should take a squad's coordinated push, as a
  Tarkov-style boss does.

---

## 9. PvP extraction: how a raid plays

1. **0:00-5:00, the edges.** West spawns loot the west bank or cross early to the Bow (it is at its easiest now: the
   spar walk, the crew pad live). East spawns hit the Tail (cells, the breaker), Pinewatch or the Lifeboat. The ridge
   fills with anyone who wants to watch the scar.
2. **5:00-14:00, the middle.** Everyone converges on the holds: the spine ramp's siren, the trolley's pods, the drift
   deck. The crawler gives cover across the scar every 8 minutes. The first settle (07:00) reshapes the Bow and tells
   the whole map where the west team is.
3. **The Lantern, any time after about 5:00.** A team that has the breaker and the junction chooses its moment. The
   light tells everyone; the 60 s spin-up gives every team on the map time to get there. The fight is in a glass bowl:
   rim against floor.
4. **14:00-25:00, the exits.** After the second settle the Anvil works both ways and the Bow becomes the west's busiest
   crossing. E4 dies at 20:00. The ridge and the gorge are where late players get caught leaving.

**What makes it contested:**
- One centre (the holds and the Lantern are 120 m apart), and everyone's always-open extract is across it.
- The ridge watches the scar; the scar has moving cover (the crawler, the trolley's pods, the fire smoke) but no fixed
  safe line across.
- The movers make the same place play differently in each phase, and the settles are on a clock everyone hears.
- Sound: settles, the ramp's siren, the crawler's horn, the cable lights and the Lantern's tone are all map-wide tells.

**Third-party traps on purpose:** the Spine Gap ramp (loud, slow), the crater (a bowl), the keel walk (a chute with
nowhere to stop), the Anvil (one rock, one stair).

---

## 10. Extracts

Every extract is a beam station (DIRECTION_LOG 43). **Each player sees four:** the three shared ones plus the
always-open one for their spawn side, which is across the map.

| Extract | Where | Kind | Condition | Countdown | For |
|---|---|---|---|---|---|
| **E1 Logging Landing** | (58, 198), west bank | always | always open: the contractor's survey mast at the landing | 8 s in the zone (r 10) | east spawns |
| **E2 Ridge Mast** | (700, 762), ridge, +26 | conditional | insert a **FUEL CELL** (from the Tail's cell racks) into the mast's socket; 45 s warm-up; then **open for 4 minutes for anyone**; its beacon lights up the ridge | 8 s | everyone |
| **E3 The Lantern** | (613, 322), crater floor | event | woken by SW1 (breaker + junction, 60 s spin-up); open 90 s, once a raid | 8 s in the beam ring (r 12) | everyone |
| **E4 Bow Crew Pad** | the Bow's crew deck, about (356, 293), +11 | conditional | **no backpack** (the pad's link is too narrow, like Landfall's X6); off after the third settle (20:00) | 12 s (a damaged pad) | everyone |
| **E5 Supply Dish** | (976, 118), south-east corner | always | always open: Pinewatch's supply receiver at the forest edge | 8 s | west spawns |

What makes each contested:
- **E1 and E5** are always open but far from the spawns that use them, and reached through the gorge (E1, by the Anvil or
  a bridge) or the south woods (E5).
- **E2** needs a cell from the Tail, then 45 s of warm-up on an open ridge with a beacon that shows the whole map. Once
  it is open anyone can use it for 4 minutes: the team that powered it has to hold it or race the others out.
- **E3** is the big one: everyone sees it coming 60 s ahead, and its window is 90 s in a bowl. The Castaway, if alive,
  goes there too.
- **E4** is inside the tilting Bow, costs you your backpack, has a slow 12 s countdown, and dies at 20:00.

**A Lantern bonus (a decision for the user):** extracting through the Lantern could **count as two extracts toward the
link level** (`INVENTORY.md` section 8), the Lantern's wider link. One data value, and it ties the lore to the
economy. Without it E3 is simply the extract everyone can use.

---

## 11. Loot

### 11.1 Where it is

| Place | Tier | Containers (existing box types unless marked new) |
|---|---|---|
| Hold Fore | L3, L4 strongroom | 8 cargo pods (new), 2 weapon cases, 1 medical box, 1 secure box (the cargo master's cage), 4 ground |
| Hold Aft | L3 | 6 cargo pods (new), 4 supply crates, 2 ammo boxes, 1 weapon case |
| The Bow | L3, L4 bridge | 10 crew lockers (new), 2 medical boxes, 2 duffels, 2 ammo boxes, 1 secure box (the captain's safe, bridge) |
| The Tail | L3 | 4 cell racks (new), 3 supply crates, 3 ammo boxes, 1 weapon case |
| The Lantern | L4 vault, L3 crater | 2 ark caches (new, in the vault: the LANTERN KEY or the wake-up), 4 ground on the crater floor |
| Ember Field | L2 | 5 cargo pods (new; 2 in fire pools F3 and F6), 6 ground |
| The Furrow | L2 | 3 cargo pods (new), 2 duffels (the recovery crew's), 5 ground |
| Recovery Camp | L2, L3 office | 5 supply crates, 3 duffels, 2 ammo boxes, 1 medical box, 1 weapon case, 1 secure box (the site office) |
| Pinewatch | L2 | 8 duffels and crates through the houses, 3 medical boxes (the clinic), 4 ground |
| The Lifeboat | L3 | 2 crew lockers (new; their "good" tickets raised), 1 medical box |
| Sawmill | L2 | 4 supply crates, 1 ammo box, 4 ground |
| Fire Lookout | L1-L2 | 1 duffel, 1 ammo box, 2 ground |
| Ranger Post | L1-L2 | 2 supply crates, 1 weapon case, 2 ground |
| Debris strays | L1 | 3 cargo pods (new), 6 ground |

About **125 loot spots**; the user sets the exact ones in build mode, as on Landfall Valley. Where loot lies has to make
sense (DIRECTION_LOG 47): crew lockers only where the crew lived, cell racks only in the cell bay, pods where the holds
split, ground loot spilled downhill of a split pod.

### 11.2 Four map-specific containers

All in the "slightly open" style (DIRECTION_LOG 18): lootable means ajar.

| Container | Look | Size | Grid | What it holds |
|---|---|---|---|---|
| **CARGO POD** (`wreck_pod`) | The hauler's standard cargo pod: a rounded-edge box in hull white with a safety-orange end band and big black stencil numbers, its clamshell seam split and one door hanging. Some lie on their sides. | 4.0 × 2.4 × 2.4 m (a small 2060 container) | 7 × 4 | Mixed colony cargo: everything, with more gear and attachments than a crate. |
| **CREW LOCKER** (`crew_locker`) | A tall slate-blue crew locker in a bank of three, door sprung on a bent hinge, a name strip and a sticker on it, tilted with the Bow. | 0.6 × 0.6 × 2.0 m | 4 × 5 | Personal things: meds, rigs and bags, throwables, a little ammo. |
| **CELL RACK** (`cell_rack`) | A wall rack of chunky power cells, each a hand-sized amber-ended cylinder; one cassette tray slid half out; a hazard-striped frame. | 1.6 × 0.6 × 1.8 m | 4 × 3 | Halo cores (energy, in lore), FUEL CELLS for E2, EMP throwables. |
| **ARK CACHE** (`ark_cache`) | A smooth pearl capsule set into the vault's wall, its lid slid aside on a curved track, a mint line glowing inside. Not colony-made: no stencils, no screws. | 1.2 × 0.8 × 0.8 m | 4 × 4 | The best loot on the map. Only in the Lantern's vault. |

A data sketch for `loot_boxes.ron` (tickets and odds are placeholders to tune):

```ron
// HULLFALL's own boxes (design/maps/colony_wreck/MAP.md section 11).
tickets: {
    "pod": (types: {Weapon: 2, Ammo: 3, Magazine: 2, Meds: 2, Core: 1, Gear: 2, Attachment: 3, Throwable: 1}),
    "locker": (types: {Meds: 4, Gear: 3, Throwable: 2, Ammo: 2, Magazine: 1, Attachment: 1}),
    "cells": (types: {Core: 3, Throwable: 1}, set: {Throwable: (epic: 0.45, rare: 0.30, uncommon: 0.30)}),
    "ark": (types: {Weapon: 2, Core: 2, Attachment: 2, Gear: 1},
            raise: (legendary: 0.08, epic: 0.30, rare: 0.25, uncommon: 0.20)),
},
boxes: {
    "wreck_pod": (name: "CARGO POD", prop: "cargo_pod", grid: (7, 4), pulls: (3, 5), bag: [("pod", 5), ("good", 2)]),
    "crew_locker": (name: "CREW LOCKER", prop: "crew_locker", grid: (4, 5), pulls: (2, 4), bag: [("locker", 4), ("good", 1)]),
    "cell_rack": (name: "CELL RACK", prop: "cell_rack", grid: (4, 3), pulls: (2, 3), bag: [("cells", 3)]),
    "ark_cache": (name: "ARK CACHE", prop: "ark_cache", grid: (4, 4), pulls: (2, 3), bag: [("ark", 3)]),
},
```

**New items this needs** (each a small code change, since the game refuses unknown ids):
- **FUEL CELL** (1 × 2, stack 1): a utility item. It rolls from cell racks (a new item type, `Utility`, or a fixed
  extra item per cell rack: the simpler first step is "every cell rack holds one FUEL CELL plus its rolls").
- **LANTERN KEY** (1 × 1): a key (`loot.ron` keys exist). The boss always drops it.

---

## 12. PvE campaign hooks (to reconcile with `design/systems/CAMPAIGN.md`)

Three missions, written so they work with or without the twist (the twist version is given).

**M1. BLACK BOX** (early campaign; solo or squad)
- **Goal:** recover the hauler's flight recorder from the Bow's bridge and bring it out through any extract.
- **The catch:** the mission raid starts at 12:00 on the raid clock, so the Bow is one settle from losing its stern
  entry, and E4 dies 8 minutes in. The recorder is 1 × 2 and cannot go in the link pocket.
- **Enemies:** the Bow pair and the Hold pair, plus a drone pair on the scar.
- **Story:** the recorder's last minutes show the hauler was carrying "the object from the high orbit" and that its
  guidance went wrong when the object woke. First mention of the Lantern.

**M2. LANTERN LIGHT** (mid campaign; squad)
- **Goal:** wake the Lantern (breaker, junction, spin-up) and **hold the crater for the 90 s window**, then go up
  through it.
- **Enemies:** both Lantern waves, doubled; the turrets on the holds' rims cover the scar floor while you run the cable.
- **Story:** the Lantern recognises the frames' link and answers it. It is a link relay of the players' own pattern,
  older than the colony. Someone came before.

**M3. THE CASTAWAY** (late campaign; squad, a boss hunt)
- **Goal:** find and stop the Castaway (100 % spawn in this mission, always starting at the bridge), take the LANTERN
  KEY, and open the vault.
- **A choice at the end:** the vault holds the stored copy. **Uplink it** through the Lantern (it learns it is a copy and
  goes home: the ship gains an old mind with the first expedition's memory) or **leave it** (it keeps running the
  Lantern: the map's boss stays in future raids, and the campaign keeps its mystery a while longer). The choice is the
  campaign writers' to keep or cut.
- **Story:** the first expedition's fate, and why the colony has beam stations (the twist's point 2).

For the overarching story: the Lantern is the thread to the other new maps. Every planet-side beam station is its
descendant, so the tether base, the ice station and the others can each hold a station older or stranger than the rest.

---

## 13. Without the twist (option A)

If the campaign rejects the twist, only these change; the layout, movers and extracts stay:
- The Lantern becomes a **sealed colony reactor core** thrown from the hold, in the same crater; waking it is restarting
  it, and E3 is the contractor's emergency receiver it powers.
- The Castaway becomes **the contractor's site chief** in a heavy work frame, with salvage dogs as guards.
- The ark caches become **reactor lockers** (the same loot, a colony look).
- The pearl-and-mint look becomes colony white and safety orange.

---

## 14. Art direction: ink and cel

The style is Harbour Yard's (DIRECTION_LOG 48): one flat paint per surface, light banded in steps by the cel material
(`assets/shaders/cel.wgsl`), black ink outlines on every edge (`render/ink.rs`), chunky bevelled shapes so the ink has
edges to draw. Saturated but calm; the players stand out. The world is abandoned (DIRECTION_LOG 19), in a stylised way.

### 14.1 Time of day and sky

- **Late morning, clear.** The sun high in the south-east (azimuth about 140°, elevation 50°), so the scar (which runs
  north-east to south-west) is lit along its length and the hulls throw short, crisp shadows north-west onto the camp
  side.
- The painted sky dome as Harbour Yard's (`harbour/sky.rs`): fog colour at the horizon to deep blue overhead, two-tone
  outlined clouds. The big planet's sky: a pale moon low in the west.
- **Two smoke columns** as landmarks, flat two-tone cel smoke with an ink edge, leaning east with the wind: a tall one
  from the Tail, a lower, wider one over the Ember Field.

### 14.2 Palette (sRGB; most are already `harbour::Paint` colours)

| Use | Colour | Note |
|---|---|---|
| Hull white | (236, 234, 226) | `CabWhite` |
| Hauler orange band | (238, 152, 52) | `Funnel` |
| Hull slate (lower hull, lockers) | (46, 70, 120) | `HullBlue` |
| Steel, dark steel | (150, 158, 170), (68, 72, 84) | `Steel`, `SteelDark` |
| Hazard stripes | (246, 202, 64) on (40, 42, 54) | `LineYellow`, `Hazard` |
| Scorch on hull | (112, 92, 84) | new: a warm brown-charcoal, never black |
| Ash ground | (196, 190, 180) | new |
| Scar earth, Furrow earth | (206, 156, 100), (178, 126, 82) | new; warm, so the scar reads from the ridge |
| Rock, cliffs | (150, 144, 136) | `Rock` |
| Burnt trunk | (96, 82, 76) | new |
| Pine crown, round-tree crown | (58, 122, 84), (86, 150, 82) | new, `Leaf` |
| Meadow and clearings | (112, 172, 92) | `Grass` |
| River | (44, 168, 182), shallows (120, 206, 196) | `Water`, `Shoal` |
| Crater glass | (166, 221, 213) with crack lines (107, 184, 176) | new |
| Lantern pearl | (244, 247, 242) | new |
| Lantern light | mint (127, 232, 189) | new; **check against the ally glow and the shield tier colours in game** (T1 white, T2 blue, T3 violet, T4 gold must stay readable) |
| Emergency red (strips, beacons) | (232, 70, 60) | new; close to `SignCoral` |
| Fire: core, flame, smoke light, smoke shade | (255, 214, 92), (246, 130, 48), (214, 208, 204), (156, 150, 152) | new |
| Colony machine yellow (crawler, walker) | (250, 192, 44) | `CraneYellow` |

### 14.3 Emergency lighting inside a bright style

The brief asks for emergency red. Inside the hulls it is red, but never dark and never black:
- Each hull is an **interior volume** (`interiors.ron`, as Harbour Yard's warehouse): inside, the sky light drops to
  about 45 % and turns warm coral. The cel material's `shadow_lift` keeps every face readable.
- **Red emergency strips** run along every corridor at foot and ceiling height: flat emissive paint, no light each. A
  few **rotating red beacons** (an emissive dome plus one shadowless point light, a turning band) mark the junctions and
  the bulkheads.
- **Sun shafts** come in through every breach and the split tops of the holds: hard-edged bright patches on the floor
  (the cel bands make them crisp), so the holds are red-lit with pools of daylight. This is how the interiors stay "bright":
  daylight is always visible from inside.
- The frames keep their own lighting and the ally glow; nothing inside tints them red beyond the ambient. Players stand
  out against red-and-slate walls.
- When the Lantern wakes, its mint light floods the crater and catches the Holds' south flanks.

### 14.4 Landmarks (for finding your way)

1. **The Tail's three engine bells and its smoke column** (north-east).
2. **The Bow's raised stern end** against the sky over the gorge (it climbs during the raid).
3. **The Lantern's white spindle in its pale glass bowl**, and its mint light pillar when awake.
4. **The Fire Lookout** on the ridge.
5. **The derrick** in the Furrow, and the **Recovery Camp's light towers**.

### 14.5 Props: reused from `harbour/props.rs` and new

**Reused from the 55-prop catalogue** (they are built in the ink-and-cel kit already):

| Where | Props |
|---|---|
| Recovery Camp | `site_cabin`, `light_tower`, `genset`, `fuel_bowser`, `scissor_lift`, `cable_reel`, `compressor`, `toilet`, `pallets`, `crates`, `drums`, `ibc`, `gas_cage`, `skip`, `jersey_barrier`, `water_barrier`, `cones`, `service_van`, `pallet_jack`, `vending`, `substation` |
| The holds and the Tail | `crates`, `pallets`, `drums`, `ibc`, `cable_reel`, `gas_cage`, `hose_cabinet`, `hvac` (as hull machinery), `reefer` and `flatrack` (colony cargo spilled from the holds), `lashing_cage`, `twistlock_bin`, `pipes` |
| Pinewatch | `ev_charger`, `bench`, `litter_bin`, `street_lamp`, `bus_shelter`, `wheelie_bins`, `planter`, `hydrant`, `vending` |
| Sawmill and the roads | `pallets`, `drums`, `tyre_stack`, `cones`, `boom_barrier` (the logging road's gate), `jersey_barrier` |
| River and nature | `tree_pine`, `tree_round`, `tree_young`, `bush_round`, `bush_flowering`, `grass`, `rock`, `life_ring` (at the Logging Bridge) |

**New props needed** (all original, all in the same kit style):

| Group | Props |
|---|---|
| The wreck kit | hull plate (3 sizes, bent and torn variants), hull frame rib, torn hull edge trim, engine bell, drive casing, catwalk and rail sections, sliding bulkhead with its panel, cargo trolley and rail, the spine ramp, the keel spar, the hold's cargo racks, crew-cabin furniture (bunk, desk, mess table, chair), the bridge consoles and windows, emergency strip and rotating beacon, crew pad |
| Containers | cargo pod (closed and split), crew locker bank, cell rack, ark cache |
| The Lantern | the spindle with its fins and seam, crater glass ridges, the beam ring |
| Fire and debris | flame cards (three sizes, cel two-tone), smoke column, small debris chunks, scorched ground decal, fuel valve wheel |
| Forest | burnt pine (no crown), stump, fallen log, root ball (where the scar tore trees out), timber stack (log decks) |
| Places | fire lookout tower, timber cabin set (Pinewatch, the Ranger Post), clinic and store fronts, water tower, sawmill shed with a conveyor, beam mast (E1, E2), supply dish (E5), lattice derrick, scaffold stair, suspension footbridge, timber road bridge |
| Machines | salvage crawler (moving, rideable), drop pod husk |

The machines that are enemies (dogs, drones, walkers, turrets, the Castaway and the Hollows) come from `ENEMIES.md`.

---

## 15. Performance

Big maps lag today (DIRECTION_LOG 46: Landfall Valley and Old Haven), so Hullfall is planned to a budget from the start.

| Item | Budget | How |
|---|---|---|
| **Draw distance** | fog from 200 m, full at 700 m (the bright style's `fog` numbers) | the map is 1 km across; beyond the boundary only the ridge silhouettes and card trees |
| **Triangles, whole map loaded** | about 3 M | four hull sections at 150-250 k each (about 0.8 M), props 0.5 M, terrain 0.3 M, the forest instanced |
| **Triangles, on screen** | at most 1.5 M | chunks culled per 100 m cell; interiors culled (below) |
| **Trees** | about 6,000 in play, 4,000 outside | GPU-instanced; two mesh levels plus a card beyond 300 m; **hard switches**, never the dithered ghosts DIRECTION_LOG 32 complained about. Thick trunks, crowns mostly above head height (DIRECTION_LOG 32). |
| **Shadowed lights** | 1 (the sun), cascades to 150 m | the far hulls cast from the last cascade |
| **Point lights** | at most 32 live, none shadowed | only lights in the interior volume you are in or within 50 m of you; burning pools get one flickering light each, only while they burn (at most 8) |
| **Emissive strips** | as many as wanted | paint, not lights |
| **Smoke and fire** | the smoke grenade's card system, 8 pools plus 2 columns | far columns are a single card each |

**Occlusion and culling:**
- The ridge, the hull sections and the gorge are natural occluders: from the Tail you never see the Bow's inside.
- Each hull's **interior** is its own chunk, drawn only when the camera is inside its volume or within 40 m of one of its
  openings. From outside, the hull's shell is enough.
- The art is merged into one mesh per paint per 100 m chunk (Harbour Yard merges per paint for the whole site, which is
  fine at 105 × 62 m but too coarse here).
- The Bow is posed per tick (MV1) but only moves for 18 s a raid: its mesh is one moving entity, not rebuilt.
- The movers' collision (crawler, trolley, ramp, Bow) is posed every tick on the host and every client, as the crane's
  is; it is a few dozen brushes, so that is cheap.

A performance check is part of the build (section 16): the user's fps on Hullfall must be close to Harbour Yard's, not
Landfall Valley's.

---

## 16. Build plan

Each step is loadable and testable on its own (the agents' rule: commit each step that loads).

| Step | What | Code and data | Tests |
|---|---|---|---|
| 1. Blockout | The terrain (a heightfield, as Landfall Valley's), the scar, the gorge, the ridge; the four hull sections as grey convex brushes in the (s, t) frame, with their tilts; the camp, Pinewatch, Sawmill as boxes | `vetf_sim::maps::hullfall` (from `layout.py`'s numbers), a `maps.ron` card (`id: "hullfall"`, `body: "planet"`, extraction only) | every deck's slope under 46° (and the listed ones at their angle); every gap in 6.3 simulated with Light, Medium and Heavy halos; no spawn sees another spawn; every extract reachable from every spawn |
| 2. The Settle | MV1: the Bow's four poses, eased; carry; push-out | `hullfall.ron` `settle`; `maps::scripted_at` gains `hullfall` | the poses match the table; a player inside rides a settle and never ends up inside geometry; the Anvil crossing works at stage 2 and not before (west-bound) |
| 3. Scripted movers | MV2 trolley, MV3 crawler, MV4 fires (cycle only) | `hullfall.ron` `trolley`, `crawler`, `fires` | the crawler never overlaps a hull or a mover over its whole loop; the trolley's pod never comes below 4.6 m over the mezzanine; fire damage zones match the art |
| 4. Switches | A replicated `fired_tick` per switch beside the doors' states; SW1 (breaker, junction, spin-up, E3 window), SW2 bulkheads (a sliding door kind), SW3 the ramp, V1 and V2 | netcode: one field in the snapshot; `interact` gains sliding doors and hold-to-use switches | serialisation round-trip of the switch state; the ramp's pose from a fired tick; the junction window |
| 5. Extracts and spawns | E1-E5 with their conditions (E2 takes a FUEL CELL; E4's no-backpack rule and its stage-3 cut-off; E3 from SW1); drop-pod zones; the pod husks | `rules.ron` extract kinds; `hullfall.ron` `lantern`; items: FUEL CELL, LANTERN KEY | each extract's condition; E4 off after stage 3 |
| 6. Loot | The four new boxes, the new items, loot spots placed by the user in build mode | `loot_boxes.ron` tickets and boxes; `items.ron` | the box odds printout (`loot_box_odds`) |
| 7. Art | The wreck kit, the Lantern, the new props, the forest, the sky and smoke, interior volumes and emergency lighting | `val_etf/src/hullfall/` (as `harbour/`), `interiors.ron`, a `lighting.ron` entry if needed | each piece inside its collision box; no flickering faces (Harbour Yard's two tests) |
| 8. PvE | Robot groups, the waves, the boss and guards, their nav (one graph per Bow stage) | after `ENEMIES.md`; bot nav from `royale/nav.rs` | nav covers every deck at every stage |
| 9. Performance | Chunked meshes, interior culling, tree instancing, the light cap | | the user's fps check |

**Risks:**
- **Rotating collision (the Settle).** Nothing rotates today; the crane only translates. Players standing on a tilting
  floor, the push-out of anyone caught, and the client and host agreeing to the last tick are the hardest code here. The
  fallback: snap between the four poses during a 1 s screen shake and dust burst, with a push-out (no easing).
- **Switch state in the netcode.** Small (one tick per switch), but new. Late joiners must get it.
- **Performance on a forested 1 km map.** Landfall Valley lags. Instancing and chunk culling must land before the art pass
  fills the forest.
- **The ridge may be too strong.** 300-450 m lines over the whole scar. The levers: more burnt-tree stands on the berms,
  the smoke columns, pods on the scar floor, or lowering the ridge.
- **Tilted interiors and the ink pass.** Sloping floors in flat colour can read as flat; the shade-per-face rule
  (DIRECTION_LOG 47: faces that point different ways must differ in shade) matters even more on a tilted deck. Props slid
  against the downhill walls help.
- **Bots on the movers.** The crawler and the Settle change the nav graph; bots need to avoid the crawler's path while it
  passes, and the Bow needs a graph per stage.
- **Scope.** This is a big map with five movers and switches. Steps 1-5 make it playable without art; the user can judge
  the movers in grey before the art is built.

---

## 17. Decisions for the user

1. **The concept:** the plain colony hauler (A), a station module (B), or the hauler carrying the Lantern, a relay of
   the players' own civilisation (C, recommended)? C also proposes the twist in section 1 for the campaign.
2. **The name:** HULLFALL (favoured), LANTERN SCAR or LONG PATIENCE.
3. **Size and raid:** 1000 × 800 m, 12 players (16 allowed), 25 minutes?
4. **The Settle:** three settles at 07:00, 14:00, 20:00, with the Bow's entries and its extract changing; or fewer?
5. **The Lantern bonus:** should a Lantern extract count as two toward the link level?
6. **The crawler:** pushes and never hurts (as the trucks), and players may ride it. Agreed?
7. **The boss:** the Castaway at 35 %, with the vault key; and in the campaign, should M3's choice (uplink the copy or
   leave it) stay?
8. **E4's rule:** no backpack (like Landfall's X6) and dead after the third settle?
9. **New items:** FUEL CELL and LANTERN KEY.

## 18. What to watch in playtests

- Is the ridge too strong over the scar? Does anyone cross the scar without the crawler?
- Do the settles read as an event, or are they missed? Does anyone get stuck in the Bow when it moves?
- Is the drift deck (18°) fun, or does it feel like a bug? Is the keel walk at 22° too fast?
- Does the Lantern get woken in most raids, or is it too much work? Is the 90 s window too long or too short?
- Do the fires block too much of the Ember Field, or too little?
- Is the gorge too much of a wall for the west spawns?
