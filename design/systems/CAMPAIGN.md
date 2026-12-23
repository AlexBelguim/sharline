# Campaign: a PvE story across the maps (proposal)

**Status: the story is decided; the missions are proposals.** The spine, the twists and the ending were approved on
2026-12-08 (DIRECTION_LOG 58), and the goal, the hive and the fifty million on 2026-12-22 and 23 (DIRECTION_LOG 91). Mission details,
spoken lines and numbers are drafts. The full lore is `design/systems/CAMPAIGN_LORE_BIBLE.md`; every canonical name is in
`design/systems/CANON.md`. "THE QUIET WORLD" is a working title. This file said "House" until 2026-12-23; the word is now **hive**.

The user (2026-12-07): "make a campaign with the different maps with an overarching lore, should be pve and add moving
and interactable objectives like the cranes".

## 0. In short

- **A co-op PvE campaign for 1-4 players**, hosted from inside the game like every other mode (host and join, the
  listen server, a lobby), with drop-in.
- **Seven chapters plus a prologue, 22 missions** of 10-25 minutes, across Lisle Port (Harbour Yard and Harbour
  Front), HOLLOW SUN (the canyon reactor), RIMEWELL (the ice station), HULLFALL (the fallen hauler), OPALINE (the
  liner), LANTERN REEF (the underwater city) and, as the finale, PLUMB LINE (the tether).
- **The story (recommended spine, "The Quiet World"):** the colony did not die. Its people found out that the player's
  own civilisation had planted them here long ago, and had made their whole beam network as a harvest net for their
  minds. Eleven years ago all fifty million of them escaped through that net, in one night, to a habitat under the ocean
  moon's sea where no beam can reach. Nearly all of them are held there, asleep in the beam, and about thirty thousand
  stay awake to look after them. Their caretaker keeps the surface running for them, and its machines fight anything that arrives
  by link. The player, sent to salvage a "quiet world", finds out piece by piece that they are what the colony is
  hiding from, and that the helpful voice on the radio is their own left-behind copy. Short alternatives: section
  1.5.
- **Every mission drops by pod and ends at a beam station**, as the lore says: down is easy, up needs a station.
- **Moving and interactable objectives are the heart of it.** Harbour Yard's crane is the pattern: machinery whose
  pose is a function of the match tick. The campaign adds machinery that players **start** (a crane they call, a cable
  car, the space elevator's climber) and machinery they **drive** (a hijacked truck, an ice drill), with as little sent
  over the network as possible (section 6.2).
- **Missions are data** (RON files), from a small fixed vocabulary of objectives, triggers and actions, checked by
  tests. No mission is code.
- **The first slice** is one mission on Harbour Yard, NIGHT SHIFT: drop in, hack the yard crane, have it move the box
  that holds a cargo manifest, carry the manifest to a beam pad on the quay and hold the pad while it warms up. It
  uses today's bots as the enemy (ENEMIES.md's Unlinked: rogue frames), so it does not wait for the new machines
  (section 7.7).

## 1. The overarching story

### 1.0 The goal of the whole game: cut the line (decided, 2026-12-23)

**You win by breaking free of the hive that owns you, and by freeing the people hiding from it.** The link that lets you play is
also the leash. Everything big in the story leads there:

- **You work for the hive first and turn on it later** (decided). The early quests are its jobs, passed on by PELL. At the end of
  chapter 4 you learn what they were for: the hive planted this colony and wants its people. Then SPARE gives you secret quests
  against it. The trail your early jobs left is how the _Tithe_ finds the way down in 6-3 (proposal).
- **The way to cut a link was found on the first map** (decided: the _Sanderling_ was a covert research ship; lore bible 3.3).
  Her sample, box SCTU 1837, is one of the things the last quest needs (proposal).
- **You were a person once** (decided; lore bible 3.2). The colonists ran from becoming what you already are.
- **The ending stays the choice at the Crown** (1.4). SILENCE is cutting the line. RECOVER is staying on it.
- **Three big quests, all playable offline** (proposals): LIGHTS OUT on Harbour Front, DEAD AIR in the middle of the story (no link,
  one life) and CUT THE LINE as the finale. LIGHTS OUT is written out: https://claude.ai/artifact/L3FfZ9TnpXugNAx2Vtbp3B

### 1.1 What is fixed

The user said the old lore can be changed (2026-12-07). What stays is what the user decided in `art/DIRECTION_LOG.md`:
frames run from orbit through a link (DL 24, 29); the safe pocket (DL 30, 43); drop pods down and beam stations up, the
extracts (DL 43); halo cores as armour (DL 41-42, 51), grown from rime glass in deep ice (DL 52); free runs on scrap
robots (DL 29-30); an abandoned, bright world (DL 19, 46); twin suns and an Earth-like planet with ocean, ice and desert
moons (DL 22-23); Landfall Valley and Old Haven (DL 38); the map names RIMEWELL and LANTERN REEF, and machines as a
third side (DL 52). Everything else is the proposal below. The full lore, with a timeline, is in
`design/systems/CAMPAIGN_LORE_BIBLE.md`; the canonical names are in `design/systems/CANON.md`.

### 1.2 The recommended spine: "The Quiet World"

**The pitch in three lines.** You are a mind sent down a line into robot bodies, to salvage a colony world that went
quiet eleven years ago. Every system that lets you play (the drop pod, the beam station, the halo on your chest, the
mind that comes home when you die) turns out to be part of the story. And the colony is not dead: it is hiding, from
you.

**The world** (lore bible 3-7):
- **The player** is a **shard**, a mind of the **hives** (a civilisation of minds living on ships), sent down **the
  line** from the tug **_Small Hours_** of **the Aumbry hive**. Its ship mind **PELL** is the voice in the player's ear. A
  free-run copy is a **splinter**. The game's title, SHARD/LINE, is something the characters say.
- **The colonists** (the **Charter**) live on the planet **Hesper** and its moons **Lisle** (ocean), **Calve** (ice) and
  **Ochre** (desert), at 2060-level tech. Their founding story: the ark **_Far Errand_** and the **Landfall**.
- **The colony's caretaker** is **CAIRN**: power, port, beam network, machines. It speaks through speakers and signs,
  in a polite municipal voice. Its local hands are KEEL (Lantern Reef), STEWARD (the _Opaline_) and the Dispatcher
  (the Line). Its machines are ENEMIES.md's **Caretakers**.
- **The beam network**: every station has a coil of **rime glass**, the crystal that grows in Calve's deep ice and that
  halo cores are grown from. Stations beam to a ship overhead, or through **the Crown** at the top of the tether to
  another station.
- **The Hush**: eleven years ago every colonist vanished in one night. The machines kept working. The port still loads
  ships, the reactor still runs, the farms still grow.

**Who wants what:**

| Who | Wants | Shows itself as |
|---|---|---|
| **The player** | Orders: survey the quiet world and salvage it. Later: the truth, and the choice. | Frames, drop pods, beam stations |
| **PELL** | Bring the hive what it asked for and keep the player safe. Grows uneasy. | The radio; briefings and debriefs |
| **the Aumbry hive** (light-years away) | **Recovery**: it seeded this people long ago and comes back to lift their minds into the fleet. A gift, to the hive. | Orders relayed through PELL; never on screen |
| **The Charter** | To be left alone, in bodies, on their world. | Absent: notes, signs, packed cabins. Then a face on a screen. |
| **CAIRN** | Keep Lowhaven hidden, fed and powered; stop anything that arrives by link. | The machines, announcements, locked doors |
| **The Unlinked** | Nothing a person would recognise: splinters that faded, holding parts of the world as gangs. | Rogue frames; the bosses' guards |
| **The Claimants** | Salvage, and the credit for a recovery. | Rival frames (bot players); the other players in multiplayer |
| **the Tallage hive** (the _Tithe_, the Assessor) | The hard line: collect what is owed, by force. | The late-game enemy frames |
| **SPARE** | Help the player find the truth, and get the colony left alone. | A scratchy voice on the maintenance band that opens doors and knows too much |
| **The Castaway** | Guard its "ship" for a hive that never came back. | HULLFALL's boss |

### 1.3 The questions the player carries

| # | Question | Where it is answered |
|---|---|---|
| Q1 | **Where did everyone go?** No bodies, no war, meals on tables. | Ch 5 (they were beamed somewhere), ch 6 (Lowhaven). |
| Q2 | **Why does the colony still run?** The port loads ships for nobody; the reactor runs at full power. | Ch 1: manifests to BERTH 0. Ch 2: power to "LISLE DEEP". Ch 6: it feeds Lowhaven. |
| Q3 | **Why do the machines attack frames, and only frames?** They ignore birds, weather, a rolling ball. | CAIRN's signs ("Arrivals by line are not permitted"); ch 4 and 6 explain it. |
| Q4 | **How does a 2060-level colony have beam stations that take our ship's lock?** | Ch 3: rime glass grows from something hive-made. Ch 4: the Listener. |

**Clues per map** (each mission has 2-4 **intel** pick-ups that fill the ship's log):

| Map | What the player finds | What it means |
|---|---|---|
| Harbour Yard, Harbour Front | Manifests to **BERTH 0**, a covered pen at the quay's end on no chart; trucks loading food, filters, medicine; the pen's lift lowering boxes into the water. | Someone is being supplied. |
| HOLLOW SUN | The plant's output log: everything goes to "LISLE DEEP". The Uplink was switched off on purpose. | Someone is being powered, and kept unreachable. |
| RIMEWELL | Brandt's logs; rime glass gets purer toward something in the deep ice; the **Lodestone**, hive-made, its last call eleven years ago; a cut tether line: "Below the line. Safe." | The crystal in our halos and in every station is the hive's. Something called us. |
| HULLFALL | The hauler's flight recorder ("the object from the high orbit" woke); **the Listener**, with the _Small Hours_' own marks; its keeper, a hive frame; the ark's orders: "Seed held for recovery." | The colony was planted by us, and its network was grown to be harvested. |
| OPALINE | 4,112 boarded, none got off; STEWARD's last log: "Disembarkation complete", through a receiver that is not on the ship's plans, routed to LOWHAVEN INTAKE. | They were beamed away, station to station, somewhere a beam from orbit can't follow. |
| LANTERN REEF | Farms that grow ten times what an empty city needs; KEEL's "deliveries: LOWHAVEN"; then the people themselves, on a screen. | They are alive, under the sea, hiding from the hive. |
| PLUMB LINE | The Crown, at the top of the tether: the network's master lock. | Whoever holds the Crown decides what the hive can take. |

### 1.4 The twists and the ending

**Twist 1 (end of chapter 4): it was ours, and it was a trap.** The _Far Errand_ was a hive ark. The Listener it left in
orbit is a hive relay with a hive keeper in it. And the colony's pride, the beam network, was the hive's design all
along: rime glass grows from the hive's Lodestone, every station is built on the Listener's pattern, and when the net
grew big enough the seed was "ripe". The colony built its own harvest net. PELL reads the Listener's marks aloud:
"That's one of ours."

**Twist 2 (chapters 5-6): they are alive, and they escaped through the net.** When Brandt's team decoded the
Lodestone's archive, the Charter learned what recovery means. In one night CAIRN beamed every colonist through the
very network meant to harvest them, station to station (4,112 of them from the _Opaline_'s hidden receiver), to
**Lowhaven**, deep under Lisle's sea, where no beam from orbit reaches, and sank the intake behind them. CAIRN keeps the
surface running because Lowhaven lives on it: Lantern Reef's food, Hollow Sun's power, the port's freight, all carried
down by the sub **the Mule**. Its machines were never mad: they stop anything that arrives by link. That means you.

**How fifty million people fit (decided, 2026-12-23; lore bible 3.1).** They were beamed in and never set back down:
CAIRN holds them, body and mind, in Lowhaven's rime glass, asleep. These are **the Held**. About thirty thousand **Wakers**
stay up in shifts to look after them. So the food is a town's worth and the power is a whole reactor's: that is why the
port's real freight is so small and why every watt goes to LISLE DEEP. It also raises the stakes: the Held can't run, and a
hive that takes the Crown can lift all of them at once.

**Twist 3 (chapter 6, the personal one): SPARE is you.** The prologue is a free run: a copy of the player's mind
links into a scrap robot already lying on the surface, loots and extracts. The loot and 1-3 of the robot's parts beam
up (DL 30, 61); the rest of it stays on the quay with the copy in it. Most splinters left behind fade into the Unlinked,
the rogue frames you fight all campaign. This one was found by CAIRN's machines within days, repaired, and taken
below, so it kept its memories. SPARE has lived a few months with the people you were sent to collect, and it wants you
to let them go. The Castaway (chapter 4) is its mirror: a copy that never learned what it is, and stayed loyal.

**The ending (chapter 7).** Recovery needs two things: a way to the people (the Mule's route, which the _Tithe_ finds in
6-3) and stations that accept a hive lift (the Crown's master lock). The Tallage hive's _Tithe_ takes the tether to seize
the Crown. The player rides the climber up the Line to beat it there. At the top, one choice:

| Choice | What happens | Epilogue |
|---|---|---|
| **SILENCE** (recommended as the canon) | The player re-keys the Crown: every station answers the _Small Hours_ alone, and the Lodestone is told the seed failed. The _Tithe_ can neither lift anyone nor extract its frames, and withdraws. The hive writes Hesper off. | The colony stays hidden, and with nobody coming, its Wakers can start to wake the Held, a town at a time (proposal). CAIRN stands its machines down for the _Small Hours_' frames on story missions. SPARE stays below. PELL chooses the player over the hive; the _Small Hours_ is on its own now. |
| **RECOVER** | The player opens the master lock to the hive. The colonists' minds are lifted through the stations. | Hesper is truly quiet. The hive honours the _Small Hours_; PELL's log fills with fifty million new voices. SPARE goes up with them. |

Either way the finale's reward in play is the same (section 4.3): the Crown's bandwidth raises the link level (a bigger
safe pocket). The multiplayer modes sit inside the story either way: the other players are Claimants.

**Why this spine:**
1. **Every decided system is plot.** The pod and the beam (why up is hard), the safe pocket (recovery is the last burst
   at the scale of a people), halo cores (rime glass is the hive's crystal), free runs (SPARE, the Unlinked, the
   Castaway).
2. **It answers "why is everything abandoned" without corpses.** Nobody died. The tone stays bright and curious (DL 46).
3. **The player is what the colony fears.** The colonists ran from becoming what the player already is: a mind without
   a body. That makes the choice personal, not abstract.
4. **Every map has a job.** Each map answers one question and asks the next (1.3), and each map doc's own lore hook is
   used (the liner's 4,112, the reactor's LISLE DEEP, the hauler's relay, the reef city's farms, the tether's timetable).
5. **The user's favourite map is the finale**: the climber ride up the Line.

### 1.5 Alternative spines (short)

**B. "The Machines Are the Colonists."** In the Hush the colonists beamed their minds into CAIRN's machines to escape
recovery. Every enemy is a person, half-remembering. Ending: give them frames from the _Small Hours_' constructor, or
leave them as they are. Stronger horror, harder to keep bright.

**C. "Salvage War."** No moral twist about the player's hive. The Tallage hive woke the Lodestone early to drive the
colonists out and claim a quiet world. The player races the _Tithe_ across the system and protects the colonists. The
simplest to write and play; the most fights against rival frames.

**D. "The Splinter" (a module, not a spine).** SPARE can be dropped into any spine, or left out. Played up, it is the
story's centre: the copy wants to come home, and the ending asks which of you goes up the line.

## 2. Structure

### 2.1 Chapters and map order

| Ch | Title | Body | Map(s) | Missions | Story beat |
|---|---|---|---|---|---|
| 0 | PROLOGUE: SPLINTER | Lisle | Harbour Yard | 1 | A free run as a scrap robot. The tutorial. The copy is left on the quay. |
| 1 | STILL RUNNING | Lisle | Harbour Yard, Harbour Front | 3 | The port works for nobody. BERTH 0. |
| 2 | DRY LIGHTNING | Ochre | HOLLOW SUN (`canyon_reactor`) | 3 | Restart the reactor and light the Uplink. Its power already goes somewhere: LISLE DEEP. |
| 3 | THE LODESTONE | Calve | RIMEWELL (`ice_station`) | 3 | Rime glass, and the hive-made thing it grows from. It called us. |
| 4 | LONG PATIENCE | Hesper | HULLFALL (`colony_wreck`) | 3 | The fallen hauler and the Listener it carried. Twist 1: it was ours, and it was a trap. |
| 5 | LISTING | Lisle | OPALINE (`cruise_liner`) | 3 | 4,112 boarded, none got off. They were beamed somewhere a beam can't follow. |
| 6 | LOWHAVEN | Lisle | LANTERN REEF (`deep_city`) | 3 | Twists 2 and 3: they are alive under the sea; SPARE is you. The _Tithe_ finds the way down. |
| 7 | THE CLIMB | Hesper | PLUMB LINE (`tether_base`) | 3 | The finale: the climber up the Line to the Crown. The choice. |

**Why this order:**
- **Harbour first because it exists.** Chapter 1 can be built and played before any new map is done.
- **Bodies alternate** (moon, moon, moon, planet, moon, moon, planet), so the ship hub's star map has a journey to
  show. The ocean moon opens and closes the mystery: the port's deliveries at the start, the city they go to at the end.
- **Difficulty and enemy variety climb** with the chapters: Unlinked frames and a few machines in chapter 1, most of
  the machine roster by chapter 3, and the hardest frames (the _Tithe_'s) last.
- **Each chapter is one map** (two for chapter 1), so a chapter can ship as soon as its map is done. If a map is late,
  the chapters around it still stand: chapters 2-4 can swap places without breaking the story (the clues are stated so
  that any order of the three still adds up; the twist then lands in whichever of them is last).

### 2.2 The shape of a mission

Every mission follows the same frame, so the player learns it once:

1. **Briefing** in the lobby: PELL over a map card (the mission's thumbnail and a short brief), the objectives, the
   enemy roles seen there, the gear choice (section 4.1).
2. **The drop**: every frame's pod falls to the mission's drop zone (the battle royale's pod, its fall and its
   landing rules).
3. **Stages**: two to five, each one or more objectives from the catalogue (section 6). Each finished stage is a
   **checkpoint**.
4. **The extract**: almost every mission ends at a beam station: warm it up, hold it, step on the pad. The finale is
   the one exception (the climber).
5. **The debrief**: what was done, intel found, time, what came home, rewards.

Lengths are for a squad of 2-4 at STANDARD (section 4.4); solo runs a little longer.

### 2.3 The missions

Enemies use the units of `design/systems/ENEMIES.md` (HOUND, SKITTER, LOOKOUT, PICKET, TRESTLE, PLOW, LONGSIGHT,
CRADLE, LAMPREY, Unlinked frames, bot-player frames) and its bosses, each on its own map; section 5 lists what the
campaign adds. "Movers" are this doc's term for moving set pieces (section 6.2). **Set pieces a map must provide are
listed per map in section 6.6.** Place names, movers (M1, MV1...) and switches come from each map's `MAP.md`
(`design/maps/<id>/MAP.md`); every map's own campaign hooks (its "PvE campaign hooks" section) are used. Where a map
differs, the map wins and the mission moves. Machine names are the canonical roster's (CANON.md 5); a map's own local
name for a variant is given in brackets the first time.

#### Chapter 0: PROLOGUE (Harbour Yard)

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 0-1 | **SPLINTER** | A free run on a scrap robot already lying broken-down on the surface: the player wakes in it, with no drop pod (a random scrap kit, as DL 30). Learn to move, jet, open and loot containers, fight, and reach the beam pad on the quay. Extract: the loot and 1-3 robot parts beam up, and what is left of the scrap robot stays on the pad. Fade; the player wakes on the _Small Hours_. | The yard crane on its normal loop (seen, not used); the quay beam pad. | 3-4 Unlinked frames (bots), spread out. | None | The loot found; the first salvage frame part; the CAMPAIGN unlock. | 10 min |

The prologue is solo by default (co-op allowed). It is the tutorial for the campaign HUD and for extracting.

#### Chapter 1: STILL RUNNING (Harbour Yard, Harbour Front)

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 1-1 | **NIGHT SHIFT** (the first slice) | Hack the yard crane's control console. Call the crane to the middle stop; it shifts the orange box so its doors face the alley. Take the cargo **manifest** out of it and carry it to the quay beam pad. Hold the pad while it warms up. | The yard crane as a **triggered** mover (players start it); the crane's beams as high ground (optional: ride the gantry). | Unlinked dockers in waves (bots); a **docker foreman** (a lead frame) with two guards in the last wave. | None (the foreman: a mini-boss) | Intel: the manifest (BERTH 0). First clear: a gun part. | 12 min |
| 1-2 | **THE GATE** | Follow BERTH 0's container. Take the port gate on the street (hold the booth override), hijack the truck that carries the box, and **escort** it from the gate through the depot court to the block. CAIRN notices: the first machines appear. | Trucks on their routes (cycle movers); the hijacked truck becomes a **driven** mover (it rolls while frames are near it and no machine is); barrier arms (triggered). | Unlinked early; then HOUNDs and a LOOKOUT (the first machines). | **THE ROADCREW** (ENEMIES C3: FLAGMAN, TARMAC, CONE), working the street; they hit the truck at the gate. | Intel: CAIRN's first announcement. First clear: a frame cosmetic. | 15-18 min |
| 1-3 | **BERTH ZERO** | In the block, ride a yellow gantry's trolley to reach the box in its stack and tag it. A truck carries it along the quay to **BERTH 0**, a covered pen at the quay's end that is on no chart, where a lift lowers boxes into the water for something to collect. Plant a tracker on the box before the lift takes it. Extract from the apron pad. | Block gantries (cycle, one triggered); the quay trucks (cycle); BERTH 0's lift (triggered, goes into the water; a set piece Harbour Front must add). | HOUNDs, LOOKOUTs, PICKETs on the apron, Unlinked dockers. | **THE STEVEDORE** (ENEMIES C2) with three dockers. Campaign haunts (mission data): a block gantry's beams, the STS sill beams, the ship's stern decks; it rides the cranes. | Chapter end: link level +1 (proposal). Intel: BERTH 0's schedule (the collector is "the Mule"). First clear: a halo core stack. | 20-25 min |

#### Chapter 2: DRY LIGHTNING (HOLLOW SUN, Ochre)

The map is **HOLLOW SUN** (`design/maps/canyon_reactor/MAP.md`): a fusion plant in an arch dam across the Sunder
gorge, three layers (mesa tops, ledges, the canyon floor), and the **vent clock**: every 360 s the reactor vents
(60 s warning, 20 s of steam, the galleries flooded to 65 s, a surge down the Outfall Slot, high water to 100 s, and
the intake tunnel's **dry window** from 10 to 100 s). Missions play the map's own clock; a mission may also force one
vent (a triggered vent with the same phases). PELL's brief: the _Small Hours_ wants big salvage beamed up, and the
heaviest station in the system, the **Uplink** on the West Mesa, is dark because its power has been cut at the
reactor. The chapter merges this doc's first draft with the map's three hooks (its section 10) and settles the three
clashes that section lists (below the table).

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 2-1 | **OUTFALL** (with the map's LOW WATER) | Drop at the Lift Head on the east rim and ride the **Cliff Lift** down (a triggered ride). Cross the floor and go up the **Outfall Slot** into the **Coolant Galleries** under the Core Hall, between two vents (240 s of quiet; the surge and the flood are the threat). Recover the plant's **core sample** from the pump room, with dry pockets as checkpoints; PURGE can flush a HOUND nest early, at the cost of time. Leave through the intake tunnel in its dry window, or by the Riser, and out by the Drain Adit (X4) before the river rises. | **M1 the vent clock** (a hazard cycle: surge, flood, high water, the dry window); **M4 the Cliff Lift**; **M7 the intake tunnel**; PURGE (switch); the galleries' blast doors. | HOUNDs in the galleries and the slots; a CRADLE in the pump room; LOOKOUTs along the gorge. | None | Intel: the maintenance logs ("output rerouted per CAIRN"). | 15 min |
| 2-2 | **BLACK START** (the map's A) | Reach the control gallery and throw **BLACK START** (M6: hold 10 s, not during a vent). Hold the panel for 90 s while the restart runs and the pylon lamps light one by one to the Uplink. **KILN** comes to reset the panel: standing between it and the panel is the objective. Then carry the plant's **output log** (heavy: no sprint) across the gorge by the crest or the **Gorge Tram** to the Uplink and beam it up when it is LIVE. The log: every watt goes to "LISLE DEEP". | **M6 BLACK START** and the pylon lamps; **M2 the crest gantry**; **M3 the Gorge Tram** (two cabins passing mid-air); **X1 the Uplink** (DEFEND STATION: 60 s charge). | HOUNDs out of the Outfall Slot, SKITTERs from the vents, the Core Portal PICKETs that wake with the power. | **KILN** (ENEMIES C4 and the map's 8.4): it walks the steam during vents and goes for the panel when the power comes on; its fuel-rod sleeves can be hit from the gallery above. | Intel: "LISLE DEEP". First clear: a frame part. The CASK VAULT KEY (optional: the vault's stores). | 18-20 min |
| 2-3 | **LAST CAR OUT** (the map's C) | The Uplink needs a capacitor bank to beam a whole squad with its salvage. Ride the **Overland Tram** out to Redmesa and escort its cabin back **in** with the bank (a driven mover: it moves while a frame stands in it and the line is powered). Unload at the Overland Terminal, cross the gorge by the Gorge Tram, and take the bank up the Chimney or the Mesa Road to the Uplink. Fit it and defend the long charge; power dips mid-charge, so a squad member resets the breakers at the pylons. | **M5 the Overland Tram** (driven, inbound); **M3 the Gorge Tram**; **M6** (the breakers trip); **X1 the Uplink** (DEFEND STATION, long). | LOOKOUTs on the cable, a TRESTLE on the Shelf, LONGSIGHTs on the mesas, SKITTER swarms at the Uplink. | None | Chapter end: a gun unlock (proposal). | 15-18 min |

**The three clashes the map doc lists, settled in the map's favour:**
1. **Where the Outfall Slot leads:** to the Core Hall's galleries, as the map has it (2-1 changed; the Dam Crest is
   2-2's route).
2. **The Overland Tram's direction:** it runs east from the Shelf to Redmesa, and the Uplink is on the West Mesa, so
   the capacitor comes **in** by the Overland Tram and crosses by the Gorge Tram (2-3, as the map's LAST CAR OUT
   proposes). 2-1 now drops at the Lift Head and rides the Cliff Lift down, which the map allows.
3. **The vent's timing:** the map's (60 s warning, 20 s steam, flood to 65 s, dry window 10-100 s), not this doc's first
   draft (5 s and 8 s). Section 6.5 is changed to match.

#### Chapter 3: THE LODESTONE (RIMEWELL, Calve)

The map is **RIMEWELL** (decided, DL 52; `design/maps/ice_station/MAP.md`). Its decided lore is the chapter's spine:
halo cores are grown from **rime glass** in the deep ice, and station power wakes turrets that shoot everyone. The map
doc's three missions (its section 12: COLD START, DEEP CORE, DOWN THE WELL) are used almost as they are, with the
Lodestone threaded through them: the drill broke into the Lodestone's chamber at the end of the last season, and the
crew went down the well in the Hush. DL 52 dropped chill, slower open-sky extracts in a storm and visible pod trails;
nothing here uses them.

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 3-1 | **COLD START** (the map's) | PELL lost contact with a scout team of splinters sent ahead to Rimewell. Drop in, throw the station breaker to FULL in the Power Plant, climb the Radar Knoll and use the radar console to find the team's wrecks in the Crevasse field. A whiteout hits on the way (forced by the mission): follow the hand lines. Recover their link logs and Dr. Brandt's first log; extract at the Radar Dome (X4: FULL power and a 60 s warm-up). | The whiteout (triggered here); the breaker and the radar console (switches); M4 the dish; the snowcat train (an optional ride across the snow); thin ice. | Plough dogs (HOUNDs), survey drones (LOOKOUTs) that land in the whiteout, station turrets (PICKETs) that wake on FULL power and shoot everyone. | None (**SNOWBLIND**, the Unlinked sniper that ENEMIES C7 called RIME, watches from the radio mast with its spotters: a threat to avoid, not a target) | Intel: the scouts' logs; Brandt's logs (1 of 3). | 15 min |
| 3-2 | **DEEP CORE** (the map's) | Start a core pull at the drill console and hold the Drill Floor for its 90 s against waves and the boss rising up the shaft. The core comes up from deeper than any season before it: **rime glass** so pure it rings on PELL's sensors, grown in rings around something below. PELL: "That's our lattice. Why is our lattice in their ice?" Carry the **deep core** (heavy: no jetpack) up the derrick's stair to the uplink at its top (X3, open 150 s after the pull). | The core pull (switch) with its steam vents; M2 the man-rider lift; X3. | Plough dogs, survey drones, a TRESTLE at the Plane. | **KELVIN** (the map's own boss, its MAP.md 10, and the canonical raid boss here: the drill's maintenance walker, with two plough dogs and two spotter drones). | Intel: Brandt's logs (2 of 3). First clear: a scope. | 20 min |
| 3-3 | **DOWN THE WELL** (the map's) | Follow storm lamps that someone has re-lit along the hand lines (someone comes up here!), into the ice caves and down the Corkscrew to the Brine Hall. Beside the well: an empty submersible dock and a tether cut clean; the tether log's last line: "Below the line. Safe." And in the Brine Hall's ice, the **Lodestone**: download its archive (UPLINK). The data rides in the carrier's link pocket, so a death still beams it up. Out by the Sea Cave Relay (X5: a RELAY FUSE from Comms in the Stilts is a CARRY). | Ice curtains and thin ice (break once); the serac (falls once, mid-mission); the whiteout; the Lodestone (uplink); X5. | SKITTERs, LONGSIGHT in the dark; few, but close. The caves are a no-drop zone (reboots only). | None | Chapter end: the Lodestone's archive (story). Link level +1 (proposal). | 18 min |

#### Chapter 4: LONG PATIENCE (HULLFALL, Hesper)

The map is **HULLFALL** (`design/maps/colony_wreck/MAP.md`, its option C): the colony bulk hauler **_Long Patience_**
came down over a forest valley and broke in four along a 650 m scar. It was carrying a link relay of the players' own
civilisation found in a high orbit; the relay woke on re-entry and scrambled the hauler's guidance. The map doc calls
the relay **the Lantern**; since the user named the underwater city LANTERN REEF, this document calls it **the
Listener** (proposed, CANON.md 8), and its key the LISTENER KEY.
The map's three campaign hooks (its section 12) are this chapter's three missions, nearly as written. The campaign's
additions: the Listener is the relay the hive's ark, the _Far Errand_, left in orbit 139 years ago, the pattern of every
beam station; the hauler was one of CAIRN's unmanned freight runs, sent up in year 138 to bring the hive's ear down and
silence it, and the relay woke because the first hive tugs were already calling it (lore bible 3, 8). The Castaway, the map's boss, is the ark's
hive keeper, a splinter left in the relay to watch the seed.

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 4-1 | **BLACK BOX** (the map's M1) | Down the scar to the Bow and recover the hauler's **flight recorder** from its bridge, then out through any extract. The mission starts at 12:00 on the raid clock, so the Bow is one **Settle** from losing its stern entry. The recorder is 1 × 2 and will not fit the link pocket (CARRY). The recorder's last minutes: "the object from the high orbit" woke, and the guidance went wrong. | **MV1 the Settle** (on the clock, as in raids: the Bow slides and tips at 14:00 and 20:00); **MV3 the salvage crawler** (moving cover across the scar; ride its deck); **MV4 the Ember Field fires** (a 90 s cycle; the two fuel valves). | The Bow pair and the Hold pair (the map's groups), a drone pair on the scar; HOUNDs and SKITTERs in the pines. | **THE SHEPHERD** (ENEMIES C6, as a mission boss) roams the woods on the way in and herds the machines at you; its horn is the target. | Intel: the flight recorder; the Recovery Camp's abandoned site office (a Claimant salvage crew's, whose borrowed colony machines turned on it). | 15 min |
| 4-2 | **LISTENER LIGHT** (the map's M2, LANTERN LIGHT) | Wake the Listener: the Tail breaker (SW1a, 5 s), then the junction on Hold Fore's south flank (SW1b) within 4 minutes, which a squad splits for or one player runs; 60 s spin-up while every machine within 150 m comes to the crater, then **hold the crater** through the 90 s window and go up through it. The Listener answers the frames' link: PELL: "It knows our handshake." | **SW1** (breaker, junction, the cable's lights running down the scar); **SW3 the spine ramp**; **SW2 the bulkheads**; the Settle and the crawler as in 4-1. | Both Listener waves, doubled; the turrets on the holds' rims cover the scar floor while you run the cable; PICKETs at the crater. | None | Intel: the relay's outer log (hive glyphs). Optional: open a fuel valve to burn a wave out of the Ember Field. | 18 min |
| 4-3 | **THE CASTAWAY** (the map's M3) | Hunt the Castaway (100 % here, starting at the Bow's bridge), take the **LISTENER KEY**, open the vault, and read what is stored in it: the ark's orders, "Seed held for recovery", and the seed's plan: a crystal to find and a relay pattern to copy, so the seed builds its own harvest net. **Twist 1.** Then the map's choice: **uplink** the keeper's copy through the Listener (it learns it is a copy and goes home with all it knows) or **leave** it running the Listener. Out by any extract. | The Castaway's own use of the map: it **closes bulkheads** (SW2) behind the squad and **opens a fuel valve** (MV4) to burn them out of the Ember Field; it **re-links** at the spindle at 40 % health (8 s; an EMP or 150 damage breaks it off). | The Castaway's two **Hollows** (older frames of its pattern) and two re-flagged salvage dogs; TRESTLE and LOOKOUTs in the holds. | **THE CASTAWAY** (the map's own, its MAP.md 8.4): an old hive frame, pearl-white gone chalky, one mint lens; "Get off my ship." Its frame pattern matches the player's. | Chapter end: the LISTENER KEY's vault caches; a frame cosmetic (its lens). Flag `castaway_uplinked` or `castaway_left` (proposal: uplinked, the hive learns the seed is ripe a chapter sooner and 6-3 gets one more _Tithe_ squad; left, the Castaway stays the map's raid boss). | 20-25 min |

#### Chapter 5: LISTING (OPALINE, Lisle)

The map is the liner **MS _Opaline_** (`design/maps/cruise_liner/MAP.md`; its proposed card OPALINE REEF, here
**OPALINE**, because LANTERN REEF is also on Lisle: CANON.md 3). She lies grounded on a reef at the mouth of her home
lagoon, and **the list** drives every raid: lurches at 8:00, 15:00 and 21:00, the sea climbing the starboard side, the
port lifeboats jamming at 5 degrees. Her system **STEWARD** still runs the hotel. The map's lore hook is the chapter's
mystery: **4,112 people boarded and none got off.** The map's three campaign hooks (its section 12) are the three
missions. The atrium's glass top, which the map doc calls "the Lantern", is **the Opal Dome** here (CANON.md 8).

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 5-1 | **THE MANIFEST** (the map's 1) | Board from the tender platforms. Download the passenger manifest at the purser's desk (hold 20 s while the lobby wakes), climb to the bridge and pull the voyage recorder, and read STEWARD's last log entry: "Disembarkation complete. 4,112." The ship never docked. Out on the next tender. | **7.1 the list and the tide** (the lurches as hazards); **7.4 the glass lifts**; **7.7 the tender** (the timed extract). | Deck dogs (HOUND), gull drones (LOOKOUT), the bollard turrets (PICKET); Unlinked stowaways. | None | Intel: the manifest (every name); STEWARD's log. | 15 min |
| 5-2 | **KEEP HER ON THE REEF** (the map's 2) | The rising tide will float the holed ship off the reef and sink her with STEWARD's **routing cores** in the forward stores. Switch the power to **PUMPS** and hold the ECR for 4 minutes while the Spine floods; close the watertight doors at the right moments to keep the stores dry; carry the three cores (heavy, two hands, wading) up to the helipad and beam them up on **BEAM**. The cores' routing: a receiver aboard that is on no plan, sending to "LOWHAVEN INTAKE". | **7.3 the power switch** (HOTEL, PUMPS, BEAM); **7.2 flooding and the watertight doors** (the dogs can't open them: the doors are the players' tool); the list slowed on PUMPS; **X1 the Helipad Beam**. | Waves of deck dogs through the Spine; gulls down stair B; SKITTERs (the liner's "bellhop" variant) in the cabin corridors. | None | First clear: a cosmetic. | 18-20 min |
| 5-3 | **THE CAPTAIN'S TABLE** (the map's 3) | STEWARD's security frame keeps the ship's master key. Bait **THE COMMODORE** off the bridge by switching the power (it walks to the ECR to put it back), fight it in the ECR, the theatre or the lobby, and take the **Master Key** and its **Receiver Coil** (rime glass). Open the **Citadel**: inside, the receiver that is on no plan, where 4,112 people stepped onto a pad and were gone. Its route log leads under the sea. SPARE, on the maintenance band: "I've been down there." Out by the **Funnel Uplink** with the Commodore's coil, before the _Tithe_'s scouts (the first Tallage frames, bot players) reach the funnel. | **7.3 the power switch** as bait; the Commodore's **general alarm** (every WT door and fire door shuts, turrets wake); **X4 the Funnel Uplink** (coil and BEAM). | The Commodore's two **Bosuns** (plated HOUNDs) and its LOOKOUT; turrets; the _Tithe_'s scouts. | **THE COMMODORE** (the map's own boss, its MAP.md 9): STEWARD's anti-piracy walker, its horn, "goes down with the ship" below 25 %. | Chapter end: the hidden receiver's route log (story). | 18-20 min |

#### Chapter 6: LOWHAVEN (LANTERN REEF, Lisle)

The map is **LANTERN REEF** (decided, DL 52; `design/maps/deep_city/MAP.md`): a bright farm-and-water city on a shallow
shelf, 36 m down, run by its caretaker **KEEL**, empty, still farming, with a supply sub (**the Mule**) that runs to an
empty surface depot. Its rules: a beam can't reach through the water, but a **pod can fall into the sea**, so frames
drop outside and walk in; every extract is a dry receiver. The user's answers (DL 52) apply: some glass panels crack,
players can't seal pressure doors (the seals close only for the breach and the boss), the surface buoy is scenery,
and the user's own idea is in: **M13 the Breach**, a street that floods and lets in a wave of LAMPREY eels. Its section
12 proposes three missions (Seed Run, Dry Out, The Last Mule); this chapter uses all three, with the breach in the
finale.

How it fits the story: Lantern Reef is **not** where the colonists hide. It is what feeds them. KEEL is CAIRN's hand in
the city. The Mule's "empty surface depot" is BERTH 0 at Lisle Port (chapter 1); between runs it dives off the shelf's
edge to **Lowhaven**, deeper and darker, off every map. The colonists are there: thirty thousand awake, and nearly fifty
million held asleep in the beam (section 1.4). Odile Sarr and SPARE speak for them on the screen in 6-2, with the Held's
lights behind them, one for each person.

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 6-1 | **SEED RUN** (the map's) | Drop into the sea on the reef, find a way in through a wet porch, reach the Archive as the seed vault opens, take three SEED CASSETTES, ride the Glass Lift out. On the way, signs that somebody is fed from here: the farms grow ten times what an empty city needs, and the Archive's KEEL logs list "deliveries: LOWHAVEN". | M6 the vault door (its window); M1 the Glass Lift (the extract: a ride); M5 the Greenhouse carousels; M4 the ballast flood. | HOUNDs in KEEL's white and teal (the map's RATTER), rail-mounted PICKETs (its LIMPET), PLOWs at the stairs (its BULKHEAD), and in the water SKATEs (a proposed aquatic drone, CANON.md 5) and a LAMPREY. | None | Intel: KEEL's delivery log. | 18 min |
| 6-2 | **DRY OUT** (the map's) | UNDERTOW holds the Dry Dock. Make noise to lure it in, reach the pump room, drain the dock while it is inside (M10: beached, it is stunned for 20 s), and take its **TRIM KEY**. Then KEEL opens a line: on the Wet Dock's screen, Odile Sarr of the Charter, and beside her SPARE, a repaired scrap robot. Twists 2 and 3. | M10 the Dry Dock drain (a switch); M11 the seals (UNDERTOW's SEAL slams them behind you: players can't close them, DL 52); M7 the Ventworks purge; the cracking panels. | Many machines, then none: KEEL calls them off when SPARE speaks for you. | **UNDERTOW** (ENEMIES C9 and the map's section 9; also a PvP raid boss, DL 52). Optional: leave it beached and alive instead of finishing it (`Flag("undertow_spared")`); the colonists remember. | Intel: the colonists' message. | 20 min |
| 6-3 | **THE LAST MULE** (the map's) | The _Tithe_ is in orbit and its frames pod into the sea to find the way down. They **breach the Pipe Road** to get in (M13, forced by the mission): the street floods and LAMPREY eels come through in two pulses; fit the **patch rig** at the hole (12 s under attack) to drain it, or lose the route between the docks. With the trim key, call the Mule for one long docking and hold the Wet Dock while the dock crane loads the seed stock (the cassettes from 6-1 among it) back aboard for Lowhaven. KEEL's machines **fight beside you**. Then ride the Glass Lift up to the buoy station before the _Tithe_ finds the Mule's real route. | **M13 the Breach** (a wave objective: patch it); M2 the Mule (a triggered long docking); M3 the dock crane (its loads); M1 the Glass Lift. | The _Tithe_'s frames (bot players, VETERAN), coming up the spokes and through the moon pool; LAMPREYs from the breach; KEEL's machines on your side for this mission. | **THE ASSESSOR's second**: a heavy _Tithe_ frame with a squad (a lead frame under ENEMIES' boss rules). | Chapter end: allied machines in later missions (proposal). | 18 min |

#### Chapter 7: THE CLIMB (PLUMB LINE, Hesper)

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
The map is **PLUMB LINE** (`design/maps/tether_base/MAP.md`): the Line, a tether on the Tamber Plateau, built by the
colony's **Ascent Authority**; its climber cars are powered by light from the **Lamp House**; one reinforcing ribbon
parted in a dust storm (**the Parting**) and brought **Car Six** down across the worker town of **Spindle**. The map's
three campaign hooks (its section 12) are this chapter's missions, with the _Tithe_ added. Everything on the map keys
off the climber's **timetable** (departures every 600 s; the map's section 5), and so do these missions: the departure
boards are the mission clock. The orbital top is **the Crown**, the map's own name (CANON.md 8): the hub of the beam
network and its master lock.

| # | Mission | Goal | Set pieces | Enemies | Boss | Rewards | Length |
|---|---|---|---|---|---|---|---|
| 7-1 | **DEAD TIMETABLE** (the map's hook 1) | The _Tithe_ has landed on the Plateau. Drop by the Freight Gate, push through the Marshalling Yards and Spindle to the **Dispatch Tower**, boot the departure board at the **dispatch console** (I3, 6 s) and hold the ops deck while it reads the Crown's last message: the Line still answers to the top. Waves come up the stairs and over the skybridge, the linemen last. Then take the **DISPATCH KEY** from the Dispatcher. | **M4 the Skyline ropeway** (Spindle's market to the tower's +18 deck: a ride and a moving perch); **M3 the freight shuttle** (a moving wall across the yards; ride its roof); **M5 the freight lifts**; **M7 the dust fronts** (sight closes to 140 m). | The Line's own machines: HOUNDs and drones, the platform sentries, the **linemen** (the map's Authority maintenance robots; the shotgun one carries a tension plate). The _Tithe_'s pickets in the yards (bot players, VETERAN). | **THE DISPATCHER** (the map's own boss, its MAP.md 10.4; always there in the campaign): a signal-mast machine with three stacked lamps (green, amber, red), a rail carbine and a ribbon shear; his weak point is the cable reel on his back. He keeps the timetable: at T-120 he walks to the platform; using the console brings him back to the tower. | The DISPATCH KEY; intel: Car Six's wreck in Spindle, the Parting's log. | 18 min |
| 7-2 | **SLACK** (the map's hook 2) | The _Tithe_ has jammed the counterweights to strand the climber and the Line is going slack. Work the **four sledge levers** in the Tension Hall in order (each a hold-to-use under fire), with ribbon crawlers coming down the Line and through the roof. Then open the **Spool Room** (I4) with the DISPATCH KEY and set the Crown's override, so the next car does not stop at the lock but climbs all the way. Failing a lever: a map-wide alarm and the Line starts to sway (a harder phase, not a fail). | **M2 the counterweight sledges** (the hall's cover moves; riders ride them); **I2 the slack lever** (holds the car docked 45 s longer); **M6 the Pod Works crane bridge** (moving cover on the way); the Spool Room's vault sentries. | Ribbon crawlers (the map's); the _Tithe_'s frames (bot players, VETERAN and ELITE) and the LOOKOUTs they brought. | **THE ASSESSOR** (campaign only): the Tallage hive's command frame with a squad of _Tithe_ frames, in the last phase. Haunts: the Tension Hall, the Power Plant, the Pod Works. | First clear: a top-tier gun part; the Spool Room's stores. | 20 min |
| 7-3 | **ASCENT** (the map's hook 3) | The finale. Power the Lamp House (**I1**, both lamps: the ascent runs express and the teal beam shows the whole map), hold the platform through one boarding window (the gates T-75 to T-5) against the _Tithe_ and a crawler swarm, then **ride the car all the way up**. The ride is its own small arena: the car, the ribbon and a sky that falls away, with drones and crawlers coming down the Line and jet-packing _Tithe_ frames trying to board. Halfway up, CAIRN's **ASCENDER** comes down the cable to meet the car. At the top, the Crown: a short fight, then the choice (SILENCE or RECOVER). Beam out from the Crown, the biggest receiver in the system. | **M1 the climber** (the map's 16 × 16 m two-deck car: the drive block as hard cover, the cargo pods on the way up); the shuttle, the weather and the plateau seen shrinking below; the Crown's ring (rotating platforms). | The _Tithe_'s frames; ribbon crawlers and HOUNDs from the ASCENDER's bays; at the Crown, the Assessor's last frames. | **ASCENDER** (ENEMIES C5), fought on the cable: its rollers are exposed as it clamps beside the car. | The ending. Link level +1. The campaign's closing cosmetic. | 20-25 min |

**Totals:** 22 missions (1 + 3 × 7). About 6.5 hours for a first run, played straight.

## 3. Co-op

- **1 to 4 players** (proposal). Four is a squad; it keeps the enemy count readable and the host's upload low next to
  the deathmatch modes (enemies cost bandwidth too: section 7.8). It is one data value
  (`campaign.ron` `players.max`), so 5-6 can be tried.
- **Host and join as today:** the host picks CAMPAIGN in HOST GAME, picks a mission, and the lobby (its own full screen,
  DL 15) shows the mission card, the squad and the gear choice. Friends join through the friends list (DL 22). The
  listen server is unchanged: the host is server and player at once.
- **Which missions the host can start:** those its own save has unlocked (section 7.5). Anyone can join any mission.
- **Drop-in:** a friend who joins a mission in progress drops by pod near the squad (near the living player closest
  to the current objective, on open ground, with the battle royale's landing rules; on Lantern Reef, into the open sea
  outside, as its map does). While the whole squad is inside a no-drop zone (section 4.3) the joiner drops at the
  zone's way in (the cave mouth, a wet porch) and walks in, shown on the death screen as a marker.
- **Drop-out:** a player who leaves has their frame beamed up as the "last burst" (the safe pocket only; the rest
  becomes their wreck, section 4.1). The mission goes on. If the host leaves, the mission ends for everyone (no host
  migration, as today); everyone keeps their safe pocket and their intel.
- **Credit:** every player who is in the squad when the mission is won gets the mission's completion on their own save,
  even if their own save had not reached it (it unlocks the next mission for them, too). First-clear rewards are paid
  once per save.
- **Scaling:** enemy counts per wave scale with the squad (data: `1 + 0.5 × (players - 1)`, so 4 players face 2.5×).
  Health does not scale: a hound dies to the same shots whatever the squad. Bosses get more guards, not more health.
- **Friendly fire:** off (proposal). Explosives still hurt their thrower.

## 4. How the campaign ties to the extraction economy

The extraction economy (`design/systems/INVENTORY.md`) is designed but its stash is not built yet. The campaign is
designed to plug into it, and the first slice does not need it (section 7.7).

### 4.1 Gear: a loaner kit or your own

At the briefing each player picks one:

| | **LOANER** (the hive's kit) | **OWN KIT** (from your stash) |
|---|---|---|
| What you drop with | The mission's set kit (data per mission: a gun, magazines, a halo tier, heals). Like the deathmatch loadout, with no points to spend. | Anything from your stash, equipped as in extraction (INVENTORY.md 10). |
| What is at risk | Nothing of yours. | What you carry, under the **wreck rule** below. |
| What comes home on extract | The loot you found and the mission rewards. The loaner kit goes back. | Everything on the frame, as in extraction. |
| Rewards | The mission's rewards. | The same, plus a bonus roll (proposal: one more reward crate). |

**The wreck rule (OWN KIT):** a frame that dies leaves its **wreck** where it fell, as in extraction (everything but
the link pocket, which beams up at once). The next frame drops with the player's **reserve kit** (a kit picked before
the mission; a LOANER kit if none). The wreck stays for the whole mission. Reach it and take your gear back. Whatever
is still in wrecks when the mission ends (won or failed) is lost. Wrecks inside no-drop zones can still be reached by
the squad.

**The safe pocket** works as always: what is in it beams up on death. Some missions carry their objective in it on
purpose (the Lodestone's data in 3-3): a death sends it up, so a wipe after the download still counts.

**A failed mission:** the loot found is lost, apart from the safe pockets. Intel found stays found.

### 4.2 What the campaign gives

| Reward | Where from | Notes |
|---|---|---|
| **Intel** | 2-4 per mission, picked up in the world | The ship's log: the story, readable any time. Optional, never needed to finish. |
| **Loot** | Containers on the mission maps, using the inventory's loot engine (`loot_boxes.ron`) | Comes home on extract (both gear choices). |
| **Reward crates** | The debrief: one per objective done, one per optional objective | A new box type, `campaign_reward`, in `loot_boxes.ron`: the ticket engine already does what it needs. |
| **First-clear rewards** | Each mission, once per save | Named items: gun parts, scopes, halo core stacks, cosmetics. |
| **Frame parts** | Missions with salvage (the prologue, 2-2, others) | Salvage for the frame constructor (LORE). |
| **Link level** | Chapter ends (1, 3, 7: proposal) | +1 link level each, on top of the extract count (INVENTORY.md 8). The lore's "the bandwidth can grow later". |
| **Frames and cosmetics** | Chapter ends | New things only (the Castaway's lens from ch 4, screen-face glyphs from CAIRN's signs). The campaign never locks what multiplayer already has (proposal). |
| **Allied machines** | After 6-3 | Only in campaign replays after the ending (proposal; costly, see risks). |

**Repeats:** every mission can be replayed. First-clear rewards are paid once; reward crates and loot every time.
Missions are a PvE way to fill the stash next to extraction raids.

### 4.3 Death and respawn: frame reserves

Death in the lore costs the frame and what it carried, not the mind. So a dead player can be sent a new frame.

- **Respawn = a new drop pod** from the ship's constructor, after a wait (`respawn_s`, 15 s at STANDARD), next to a
  living squad member on open ground (the battle royale's landing rules: not under a roof, not on water).
- **No-drop zones** (the ice caves, inside Lantern Reef's domes, deep in the wreck, the liner's lower decks): no pod can
  get there. A dead player drops at the zone's way in (a cave mouth, a wet porch: pods can fall into open sea) and
  walks back, or is **rebooted** (below). Zones and their ways in are mission data.
- **Reboot** (a co-op revive): a frame whose torso or head breaks does not die at once: its link holds for 20 s
  (`reboot_window_s`). A squad member holds F on it for 4 s and it comes back with its parts at a set health. Then it
  is a normal death. In the lore, the mind has not left yet.
- **Frame reserves:** how many frames each player may use in a mission (by difficulty, section 4.4). When nobody is
  standing and nobody can drop, the mission fails back to the last checkpoint.

### 4.4 Difficulty (proposal)

| | STANDARD | HARD | IRON |
|---|---|---|---|
| Frames per player | unlimited | 3 | 1 (no respawn; reboot only) |
| Respawn wait | 15 s | 25 s | - |
| Reboot window | 20 s | 12 s | 12 s |
| Enemy damage | ×1 | ×1.4 | ×1.4 |
| Enemy count | ×1 | ×1.25 | ×1.25 |
| A failed mission | back to the last checkpoint | back to the last checkpoint | the whole mission |
| Rewards | ×1 | +1 crate | +2 crates and a cosmetic per mission |

The numbers are in `campaign.ron` `difficulty`. IRON is for the extraction crowd: one frame, own kit, all at risk.

### 4.5 Rules that carry over

- **No exact ammo counters** (CLAUDE.md). Magazines and the mag check, as in extraction. The one allowed exception
  (DL 18) could be a host setting here too, off by default (an open question).
- **Armor is halo cores** in four body slots (DL 41). No halo above anyone (DL 42). The SCAN stays off (DL 45); no
  mission needs it. Players read shields from the hit flash.
- **Friend and foe:** squad members glow softly, as teammates do (DL 17). Machines have no glow. Allied machines in
  6-3 get the same soft glow.

## 5. Enemies the campaign needs

`design/systems/ENEMIES.md` (written in parallel, read when this was finished) owns the units, their stats, the AI,
the bosses and the spawn system. The campaign uses all of it as it stands and adds only what a story needs.

**How the enemy factions fit the story:**

| ENEMIES.md | In this story | Chapters |
|---|---|---|
| **The Caretakers** (the machines, B0) | CAIRN's machines. ENEMIES' "Caretaker net" (machines sharing contacts) is CAIRN. They are hostile to every frame because CAIRN told them to stop anything that arrives by line. | 1-7 (allies after 6-2, if built) |
| **The Unlinked** (rogue frames, C0) | Splinters (free-run copies) left on the planet, who lost what was left of their memories. Most are Claimant splinters; SPARE is the one CAIRN's machines found early and repaired, so it kept its memories. The prologue shows how a splinter is left behind. | 0-1, 3, 5 |
| **Bot players** (Part A) | **Claimants**: live shards of other hive tugs; late in the story the _Tithe_'s frames (VETERAN and ELITE skill). | 5-7 |

**The machines by chapter** (ENEMIES B2): HOUND and SKITTER first (decided, DL 52: they are built first), with
LOOKOUT and PICKET from chapter 1; CRADLE from chapter 2; TRESTLE, PLOW and LONGSIGHT from chapters 2-3; LAMPREY in
chapter 6. Each map's local names for machines are variants of these (CANON.md 5).

**The bosses**: one canonical raid boss per map (CANON.md 4, a proposal: where ENEMIES.md and a map doc disagreed, the
map's own boss is picked, because it is built from that map's systems), plus mission bosses the campaign places:

| Boss | Mission | From | How the campaign uses it |
|---|---|---|---|
| THE ROADCREW | 1-2 | ENEMIES C3 (Landfall Valley; 10 % on Harbour Front) | It works the street and hits the hijacked truck at the gate. Always there in this mission. |
| THE STEVEDORE | 1-3 | C2 | Its campaign haunts are the block's gantry beams, the STS sill beams and the ship's stern decks; it rides the cranes. |
| KILN | 2-2 | C4 and HOLLOW SUN's 8.4 (raid boss) | Goes for the BLACK START panel to reset it: standing between it and the panel is the objective. |
| SNOWBLIND | 3-1 | C7 (there named RIME; renamed, CANON.md 4) | A mission elite: on the radio mast during COLD START, a sniper threat to avoid, not a kill objective. |
| KELVIN | 3-2 | RIMEWELL's own (its MAP.md 10; raid boss) | The drill's maintenance walker rides up the shaft during the core pull, as the map has it. |
| THE SHEPHERD | 4-1 | C6 (a mission boss here, no longer HULLFALL's raid boss) | Roams the woods on the way in and herds the machines at you. |
| THE CASTAWAY | 4-3 | HULLFALL's own (its MAP.md 8.4; raid boss) | The Listener's keeper: an old hive frame run by a stored copy, with the bot-player brain and boss rules, its Hollows and dogs. The first sight of it is part of twist 1. |
| THE COMMODORE | 5-3 | OPALINE's own (its MAP.md 9; raid boss; replaces ENEMIES' PURSER there) | STEWARD's anti-piracy walker; baited by the power switch. |
| UNDERTOW | 6-2 | C9 and LANTERN REEF's own (its MAP.md 9; raid boss, in PvP too, DL 52) | Beached by draining the Dry Dock (the map's Dry Out); leaving it beached and alive is an optional, kinder way through. |
| THE DISPATCHER | 7-1 | PLUMB LINE's own (its MAP.md 10.4; raid boss) | The Line's dispatch unit; keeps the timetable; drops the DISPATCH KEY. Always there in the campaign, as the map says. |
| THE ASSESSOR | 7-2 | **campaign only** | The Tallage hive's command frame: an ELITE bot-player boss with a squad of _Tithe_ frames. |
| ASCENDER | 7-3 | C5 (a campaign finale boss, no longer PLUMB LINE's raid boss) | Comes down the cable to meet the climber in the finale. |

In missions, boss spawn chances are 100 % and their haunts are mission data (a mission may override ENEMIES' spawn
points, as THE STEVEDORE's are here). Wave tables use ENEMIES' wave director (C10, "Waves"), which paces waves by
intensity; the mission lists what each wave may contain.

**What the campaign asks of ENEMIES.md and its tech plan:**
- A **docker foreman** for the first slice: today's bot with more health, a better gun and two guards that follow it
  (the lead-frame pattern; ENEMIES' boss rules cover it later).
- The map docs' own units, as variants of the roster or boss guards (CANON.md 5): the **Hollows** (HULLFALL), the
  **linemen** and **ribbon crawlers** (PLUMB LINE), the **Bosuns** (OPALINE), and a proposed aquatic drone, **SKATE**
  (LANTERN REEF).
- **Objective goals** for every unit: go to an objective (a zone, a carrier, a station, an escorted mover) and fight
  there; target a station or a payload with health.
- **Reinforcements in sight-safe places** (ENEMIES' reinforce zones and the Caretaker cargo drone) named per mission.
- **Bots on movers:** boarding the climber, riding a crane; and jets and ladders where the high ground matters.
- **Allied machines** (after 6-2): a machine's team can be the squad's. Costly; last in the build order.
- **NPC frames that take no player seat** (ENEMIES D11). Until then, the first slice's enemies are seat bots, which caps
  it at 4 players and 6 enemies alive.

## 6. The objective system

### 6.1 Principles

- **The host decides everything.** Every objective runs in the host's fixed tick, like FRONTLINE's capture meter.
  Clients draw it from a small replicated state and predict none of it, except where a mover's collision must agree
  (section 6.2).
- **Data, not code.** Each objective is an entry in a mission's RON file, built from a fixed catalogue. Its numbers
  have defaults in `objectives.ron`, which a mission may override.
- **One vocabulary.** A mission is stages; a stage is objectives plus **triggers** (when X, do Y) and **actions**
  (spawn, start a mover, play a line). No general scripting language: a small vocabulary can be tested completely.
- **Every objective has the same life:** `Hidden → Active → (InProgress ↔ Blocked) → Done | Failed`. Each type adds
  its own detail on top (a meter, a carrier, a position).
- **Every objective shows the same way:** a line in the tracker, a world marker, and a progress ring where it has one.

### 6.2 Movers: how moving set pieces run on the tick

Harbour Yard's crane is a **cycle**: its pose is a pure function of the match tick (`maps::scripted_at`,
`CollisionWorld::set_scripted`), so nothing is sent, the host and every client agree, rollback re-poses it at each
replayed tick, and a player standing on it rides it (`CollisionWorld::carry`). The campaign keeps that and adds two
kinds:

| Kind | Pose is a function of | What the host sends | Examples |
|---|---|---|---|
| **Cycle** | the match tick (plus a fixed phase per mission) | nothing (the phase once, in the mission state) | the yard crane's loop, trucks on their routes, coolant vents, the tide, whiteouts, the port's quay cranes |
| **Triggered** | the ticks since it was started: `tick - start_tick`, minus any time paused | one record when it starts, pauses, resumes or switches script: `{mover, script, start_tick, paused_ticks}` (a few bytes, on change) | a crane called to a stop, trams and ropeways, lifts, davits, the climber, the settling wreck, the liner's list, barrier arms |
| **Driven** | a position along a path that players' presence moves (`s` metres along the path) | `{mover, s, speed, at_tick}` when its speed changes (start, stop, slow); clients extrapolate `s + speed × (tick - at_tick)` | the hijacked truck, the drill's depth, the capacitor's cable car |

- **Scripts are data:** a mover's script is a list of legs, like the yard crane's `Leg` (seconds, from-to for each
  axis, what it carries, what it holds). A triggered mover plays one script from its start; a cycle loops one. A
  crane "called to a stop" plays the script for that stop.
- **Collision stays shared.** Every mover's pieces go through `CollisionWorld::set_scripted` each tick, from the
  tick and the mission's mover records, on the host and on every client. So prediction and rollback work as today for
  cycle and triggered movers, exactly. Driven movers can be off by a few centimetres for a round trip when their speed
  changes; they move slowly (1-3 m/s), so it is a short correction (risk, section 7.8).
- **Riding:** `CollisionWorld::carry` already carries players standing on a scripted brush. Long rides (the climber,
  trams, ropeways) need nothing more. Players on a mover that tilts (the liner, the wreck) need carry to rotate too
  (new; section 7.7 step 8).
- **Pushing:** a mover moving into a player pushes them out to the side, the work FRONTLINE already needs for its
  trucks. A mover can never crush: it stops (triggered, driven) or the player is moved out (cycle).
- **Doors** stay as they are (`LevelDoor`, replicated per door). A mission can lock, unlock, open or close a door
  by id.
- `maps::scripted_at(name, tick, hz)` becomes `scripted_at(name, tick, hz, &MoverRuns)`: the map's cycles plus the
  mission's runs. Outside the campaign `MoverRuns` is empty and every map behaves as today.

### 6.3 The catalogue

Each type below lists its trigger, its states, how it fails, what the player sees, and how it runs and replicates.
"Meter" means a progress value 0-1 the host steps each tick and sends quantised (one byte, at most 5 times a second
while it moves); clients smooth it at the known rate.

**1. REACH** (go to a place)
- Trigger: any (or all: a flag) living squad frame inside a zone (cylinder or box).
- States: Active → Done.
- Fails: never by itself (a stage's timer can fail it).
- UI: marker with distance; "REACH THE GATEHOUSE".
- Host: a point-in-zone check per tick. Sends only Done.

**2. HOLD** (hold a zone)
- Trigger: squad frames in the zone and no enemy inside (the FRONTLINE rule: contested freezes the meter).
- States: Active → Holding (meter up) ↔ Contested (frozen) ↔ Empty (meter decays after a delay) → Done.
- Fails: optional: a total time, or "the meter falls to 0 after it was started".
- UI: a ring at the zone's edge; the tracker's bar; "HOLDING", "CONTESTED", "LOSING" under the crosshair (FRONTLINE's
  lines).
- Host: FRONTLINE's meter math (`vetf_sim::frontline::CaptureRules`), reused with players-in-zone rates. Sends the
  meter.

**3. INTERACT** (power, hack, switch, open)
- Trigger: F on the objective's interactable (a new `interact::Target::Objective(id)` next to doors and pick-ups),
  held for `hold_s` (0 for a press).
- Options: interrupted by damage or by leaving reach (`interrupt`); **multi-key** (two switches within `window_s` of
  each other; solo gets a longer window or one key: data); **reverts** after `revert_s` unless guarded (a drone can
  re-hack it); **needs** another objective done (power before hack).
- States: Off → InProgress(player, started_tick) → On; On → Off if it reverts.
- Fails: optional: destroyed (it has health) or a timer.
- UI: the existing interact prompt ("F  Hack crane console" with a hold ring); the marker turns from grey to lit.
- Host: today's F press path (`InteractPressed` → host) with a new target kind. Sends the state and the progress.

**4. CARRY** (take an item somewhere)
- Trigger: F on the carry item (a pick-up of a new kind), then reaching its socket zone.
- Rules: the carrier moves at `carry_move_mult`, cannot jet (data switch), holds the item in both hands (no primary;
  sidearm only, by a data switch). Dropped on death or on G; a dropped item resets to its spawn after `reset_s` if
  nobody picks it up. Some carries can go into the **link pocket** (data, intel, keys): then they are not slowing, and
  a death beams them up instead of dropping them.
- States: AtSpawn → Carried(player) → Dropped(at, tick) → Delivered.
- Fails: optional: the item is destroyed (it has health), or a timer.
- UI: marker on the item or its carrier; on the carrier's HUD the socket's marker; "CARRYING: COOLANT CORE".
- Host: the item is a replicated pick-up (`WorldPickup` with a new kind) while on the ground; while carried, the carrier
  id is in the mission state.

**5. ESCORT** (move a payload along a path)
- Trigger: squad frames within `escort_radius` of a driven mover.
- Rules: it moves at `speed` with at least one squad frame near and no enemy near (or at a lower speed when
  contested: data); it stops at **checkpoints** on the path until a stage's other objectives are done (a gate to
  open). It can have health (enemies shoot it) and can pause for repairs (INTERACT on it).
- States: Waiting → Moving ↔ Stopped(reason) → Arrived; Destroyed.
- Fails: destroyed, or a timer.
- UI: a path line on the minimap; a marker with its health; "ESCORT THE TRUCK · 220 M".
- Host: a driven mover (section 6.2): sends `s` and `speed` on change.

**6. RIDE** (ride a mover)
- Trigger: a call (INTERACT on a call point), or when a set share of the living squad is on board, or at a time.
- Rules: a boarding countdown once someone is on board (`board_s`); then the mover runs its script. Enemies can be
  scripted to come at points along the ride (actions on the mover's progress). A player who falls off is not killed
  by it: they respawn at the ride's end (data), unless the fall kills.
- States: Waiting → Boarding(count) → Moving → Arrived.
- Fails: rarely; the climber can't fail, it can only be defended badly (its health, if any: data).
- UI: "BOARD THE CABLE CAR (2/4)"; a progress strip for long rides.
- Host: a triggered mover. Sends the start record.

**7. DEFEND STATION** (a beam station warms up; the extract)
- Trigger: INTERACT on the station's console (or the stage starts it).
- Rules: a warm-up meter that runs for `warm_s` while the station has power and at least one squad frame is within
  `radius` (else it pauses: data); the station has health and enemies target it; it can need repairs or power (breakers
  that trip during it: the INTERACT type, nested). Then a **beam window** of `window_s`: every frame on the pad beams
  up with all it carries (an extract). The mission is won when the last living frame beams up, or when the window
  closes with at least one frame beamed (data: some missions need everyone).
- States: Cold → Warming(meter) ↔ Paused(reason) → Ready(window) → Fired; Destroyed.
- Fails: the station is destroyed; or nobody beamed in the window (it can be re-warmed: data).
- UI: a big ring around the pad with the meter, the station's health, "WARMING UP", "NO POWER", "BEAM READY · STEP ON
  THE PAD 0:12".
- Host: a meter plus the station's health. On Fired it runs the extract (INVENTORY.md 10's step 4) for each frame on
  the pad.

**8. RETRIEVE** (find something and bring it out)
- A composite, written as two objectives in one stage: **FIND** (a set of candidate containers; the item is in one of
  them, chosen by the mission seed; container search as in INVENTORY.md 9) and then CARRY or link pocket to a station.
- Host: the candidate is rolled at mission start and kept host-side (as loot is: DL 40, against ESP).

**9. KILL** (a target or a count)
- Trigger: enemies with a tag die (`boss`, `guard`, `wave_3`), or N of a role.
- Bosses: a **boss spawn** picks one of its spawn points (by the mission seed), places its guards around it, and leaves
  it **dormant** until a player comes within its alert radius or the mission wakes it (an action). Its loot drops in
  its wreck.
- States: Dormant → Alerted → Engaged → Dead.
- Fails: optional: a boss that escapes (it reaches its exit point; rare, data).
- UI: the boss's name and health bar at the top once Engaged; the tracker's count.
- Host: counts deaths by tag. Sends the boss's health (a byte) while Engaged.

**10. SURVIVE** (a holdout)
- Trigger: the stage starts.
- Rules: waves (each a list of spawns with delays), until a time or a wave count. Often together with DEFEND or HOLD.
- Host: the wave timer and spawner. Sends the wave number and the time left.
- Also the base for the "zombie wave mode" the user once mentioned (DL 34): the same waves on a loop.

**11. UPLINK** (download)
- Like HOLD, but bound to a terminal: the meter runs while a squad frame is within `radius` of it. The result is a
  carry item that goes straight into a frame's link pocket (or is shared to the squad: data).

**12. DESTROY**
- Trigger: a target with health (a jammer, a relay, a gate) reaches 0; or a charge is planted (INTERACT) and goes off
  after `fuse_s` (it can be defused by machines: data).
- Host: target health; a planted charge is a triggered timer.

**13. ESCAPE** (beat a hazard)
- Trigger: the stage starts a hazard that closes in (the tide rising, a whiteout coming, the wreck settling).
- Rules: REACH under a timer, with the hazard's damage behind it.

**Optional objectives:** any objective can be `optional: true`. It shows in grey, never fails the mission, and pays a
reward crate. Examples: "Save the station's turret", "Find all three of Brandt's logs", "Send UNDERTOW back to sleep
instead of killing it".

### 6.4 Triggers and actions (the mission vocabulary)

**Triggers** (each starts a list of actions): `OnStageStart`, `OnStageDone`, `OnObjective(id, state)` (Active, Done,
Failed, `Progress(0.5)`), `OnZoneEnter(zone, who)`, `OnKilled(tag, count)`, `OnMover(id, Arrived | Progress(0.6) |
Leg(n))`, `OnTimer(seconds since stage start)`, `OnHazard(id, phase)`, `OnFlag(name)`, `OnSquadDown` (everyone down).

**Actions:** `Radio(line)`, `Banner(text)`, `Spawn(wave)`, `Despawn(tag)`, `WakeBoss(id)`, `StartMover(id, script)`,
`PauseMover(id)`, `ResumeMover(id)`, `Door(id, Open | Close | Lock | Unlock)`, `Hazard(id, On | Off | Phase(n))`,
`Marker(id, Show | Hide)`, `Objective(id, Activate | Complete | Fail)`, `Checkpoint`, `Intel(id)`, `Give(item, who)`,
`SetFlag(name)`, `NoDrop(zone, On | Off)`, `LinkWeak(zone, On | Off)`, `Music(cue)`, `EndMission(Won | Failed)`.

A stage ends when all its non-optional objectives are Done (or `any: true`: when one is). Branching is limited to
flags: an objective or a stage can have `when: Flag("undertow_spared")`. That is enough for the few choices in the
campaign (6-2's boss, 7-3's ending).

### 6.5 Hazard cycles

Map-wide timed events: pure functions of the tick (cycles) unless a mission starts them (triggered). Each has phases
with their own effects, written in the map's data and drawn by the map's art.

| Hazard | Map | Phases | Effect |
|---|---|---|---|
| The vent clock | HOLLOW SUN | the map's M1, every 360 s: warning (60 s, horn and lamps) → steam (20 s) → flood (to 65 s) → surge (to 45 s) → high water and the dry window (10-100 s) → quiet | Steam blocks sight and burns in the jets; the galleries flood; the Ford and the Drain Adit close; the intake tunnel opens. A mission can force one vent with the same phases. |
| Whiteout | RIMEWELL | the map's own cycle (its MAP.md 7.1; every 7-9 min) | Sight drops to a few metres; the hand lines and their storm lamps are the way. A mission can force one (`Hazard("whiteout", Phase(...))`). No chill (dropped, DL 52). |
| The list and the tide | OPALINE | the map's 7.1: a curve over the raid with lurches at 8:00, 15:00, 21:00; slowed on PUMPS | The sea climbs the starboard side, decks flood, port lifeboats jam, props slide. |
| Ballast flood, purge, the Breach | LANTERN REEF | the map's cycles (M4, M7); M13 once a raid or forced by a mission | As the map has them; missions read their phase or force the breach. |
| The Bow settles | HULLFALL | on the raid clock, one way | The Bow slides 4 m and tips 4° each time (MV1). |
| Link weak | the ice caves, the Crown | zones on or off | FRONTLINE's LINK WEAK, softened: aim drift and HUD noise, no damage (data). |
| Trucks and cranes | Harbour Front | cycles | As the layout doc says: push, never hurt. |

### 6.6 Moving and interactable set pieces per map

What each map needs to offer the campaign. The names come from each map's `MAP.md` (its movers, switches and
extracts), which decides the details. Most maps already plan their movers on the host tick,
as cycles for multiplayer; the campaign plays some of them as **triggered** instead (a mission starts them), which is
one data switch per mover (`movers` in the mission file). Where a map does not have a piece, the missions change to
fit.

| Map | Set piece | Mover kind (campaign) | Used as | Mission |
|---|---|---|---|---|
| **Harbour Yard** | The yard crane | cycle today; **triggered** in the campaign (it waits until called; its legs per stop become scripts) | INTERACT to call it, RIDE the gantry to the beams, the box it moves holds the objective | 0-1, 1-1 |
| | A beam pad on the quay (new prop, mission-only) | static | DEFEND STATION | 0-1, 1-1 |
| | A crane console in the north-west gatehouse (new interactable) | static | INTERACT | 1-1 |
| **Harbour Front** | Trucks on their routes | cycle | cover that moves; one hijacked truck becomes **driven** (ESCORT) | 1-2 |
| | The port gate's barrier arms | triggered | open by INTERACT at a booth | 1-2 |
| | The block's two yellow gantries | cycle, one triggered | RIDE the trolley to a stack top | 1-3 |
| | The STS cranes' spreaders | cycle, one triggered | move the objective box to the ship | 1-3 |
| | BERTH 0 (new: a covered pen at the quay's end with a lift into the water) | triggered | the box goes down into the sea (story) | 1-3 |
| **HOLLOW SUN** (MAP.md 6) | M1 the vent clock (the Outfall Slot's surge, the galleries' flood, the Ford, the dry window) | cycle hazard; one vent can be forced | timing crossings | 2-1, 2-2 |
| | M4 the Cliff Lift | triggered (down) | RIDE | 2-1 |
| | M7 the intake tunnel (dry 10-100 s), PURGE | cycle; switch | a timed route; flush a nest | 2-1 |
| | M6 BLACK START and the pylon lamps | switch (KILN resets it) | INTERACT, then HOLD the panel | 2-2, 2-3 |
| | M2 the crest gantry, M3 the Gorge Tram | cycles | RIDE or cross under fire; carry the log or the bank across | 2-2, 2-3 |
| | M5 the Overland Tram | **driven** inbound in 2-3; the timed extract in raids | ESCORT | 2-3 |
| | X1 the Uplink (power-gated, 60 s charge) | static | DEFEND STATION | 2-2, 2-3 |
| **RIMEWELL** (MAP.md 7) | Whiteout (map-wide, every 7-9 min) | cycle hazard; forced once in 3-1 | timing, the hand lines | 3-1 to 3-3 |
| | The station breaker, the radar console | switches | INTERACT; X4 needs FULL power | 3-1 |
| | M1 the snowcat train | cycle | optional RIDE, moving cover | 3-1 |
| | The core pull (90 s, two a raid) | switch | DEFEND (HOLD the floor), then CARRY the deep core to X3 | 3-2 |
| | M2 the man-rider lift in the shaft (54 s) | cycle | RIDE; KELVIN comes up it | 3-2 |
| | The serac (falls once) | triggered by the mission instead of the clock | a set piece that changes a route | 3-3 |
| | M4 the radar dish | cycle | moving cover | 3-1 |
| | Thin ice, ice curtains | switches (break once; thin ice refreezes) | ESCAPE, new routes | 3-1, 3-3 |
| | X5 Sea Cave Relay (needs a RELAY FUSE) | static | CARRY the fuse, then DEFEND STATION | 3-3 |
| | The Lodestone (new: in the Brine Hall's ice) | static | UPLINK | 3-3 |
| **HULLFALL** (MAP.md 7) | MV1 the Settle (the Bow slides and tips at 07:00, 14:00, 20:00) | cycle on the raid clock; one way | routes and the Bow's extract change mid-mission (4-1 starts at 12:00 so it comes soon) | 4-1, 4-2, 4-3 |
| | MV2 the hold trolley (a 2 min loop) | cycle | moving cover on Hold Fore's mezzanine | 4-2, 4-3 |
| | MV3 the salvage crawler (an 8 min loop) | cycle | moving cover; ride its deck across the scar | 4-1, 4-2 |
| | MV4 the Ember Field fires (90 s) and fuel valves V1, V2 | cycle hazard; switches | timing; burn a wave out (the Castaway uses them too) | 4-1, 4-3 |
| | SW1 wake the Listener (the map's "Lantern": breaker, junction within 4 min, 60 s spin-up, open 90 s) | switches | INTERACT x2, then DEFEND STATION | 4-2 |
| | SW2 bulkheads, SW3 the spine ramp | doors and a switch | open and close paths (the Castaway shuts them on you) | 4-2, 4-3 |
| | The vault (the LISTENER KEY) | static | RETRIEVE; the choice (uplink or leave the keeper) | 4-3 |
| **OPALINE** (MAP.md 7) | 7.1 the list and the tide | cycle (slowed on PUMPS) | the clock of every mission | 5-1 to 5-3 |
| | 7.3 the power switch (HOTEL, PUMPS, BEAM) | switch | INTERACT; PUMPS to hold her on the reef; BEAM for the extracts; bait for the Commodore | 5-2, 5-3 |
| | 7.2 flooding and the watertight doors | doors | close at the right moment (the dogs can't open them) | 5-2 |
| | 7.4 the glass lifts, 7.6 the lifeboats, 7.7 the tender | cycles; triggered launches | RIDE; the tender and lifeboats as extracts | 5-1 |
| | The purser's desk, the bridge's voyage recorder | static | INTERACT (hold 20 s), RETRIEVE | 5-1 |
| | The Citadel and the hidden receiver (new: a dressed room, not an extract) | static | the story's reveal | 5-3 |
| | X1 Helipad Beam, X4 Funnel Uplink (coil and BEAM) | static | DEFEND STATION | 5-2, 5-3 |
| **LANTERN REEF** (MAP.md 7) | M1 the Glass Lift (a 100 s loop; X1) | cycle | RIDE as the extract | 6-1, 6-3 |
| | M2 the Mule (docks every 6 min; X2) | cycle; **triggered** long docking in 6-3 | HOLD the dock while it loads | 6-3 |
| | M3 the dock crane (tied to the Mule) | cycle | moving cover; its loads are the 6-3 objective | 6-3 |
| | M4 the ballast flood, M5 the carousels, M7 the purge | cycles | routes and cover that change | 6-1, 6-2 |
| | M6 the Archive vault door (opens for 90 s) | cycle | a timed window (the seed cassettes) | 6-1 |
| | M10 the Dry Dock drain | switch | beaches UNDERTOW (the boss objective) | 6-2 |
| | M11 the seals (closed only by UNDERTOW and the breach, DL 52) | city events | the boss's SEAL cuts off retreats | 6-2 |
| | M13 the Breach (a flooded street, a LAMPREY wave, the patch rig) | forced once in 6-3 | a wave objective: patch it | 6-3 |
| **PLUMB LINE** (MAP.md 8) | M1 the climber (the timetable: docks T-90, departs T, lock T+50) | cycle in raids; **triggered** all the way up in 7-3 | HOLD the platform, then RIDE + defend (the finale) | 7-1 (seen), 7-3 |
| | M2 counterweight sledges | cycle on the timetable | moving cover; the levers are 7-2's objective | 7-2 |
| | M3 the freight shuttle, M4 the Skyline ropeway, M5 freight lifts | cycles | moving walls; RIDE | 7-1 |
| | M6 the Pod Works crane bridge | cycle | moving cover | 7-2 |
| | M7 dust fronts | cycle on a seed | sight closes to 140 m | 7-1, 7-3 |
| | I3 dispatch console, I2 slack lever, I4 Spool Room, I1 lamp power | switches | INTERACT; HOLD while it reads; the key opens I4 | 7-1 (I3), 7-2 (I2, I4), 7-3 (I1) |
| | The Crown (new: a small arena at the top, or a film) | its ring as a cycle | the last fight | 7-3 |

### 6.7 HUD

All in the existing HUD's style (the per-zone health stays where it is):

- **The tracker** (top left, under the minimap): the chapter and mission ("1-1 · NIGHT SHIFT"), the stage's
  objectives with a box each, their bars, optional ones in grey, a stage timer when there is one.
- **World markers:** a diamond with a short label and the distance, riding the screen edge when off screen (the
  marker FRONTLINE also needs: build it once).
- **The radio** (bottom left, above the chat): the speaker's glyph (PELL: the ship's mark; SPARE: a scratched scrap
  face; CAIRN: the colony's crest; the Assessor: the Tallage hive's seal), the name, the line as a subtitle. Lines queue
  by priority, and a combat bark never cuts a story line. Text first; voice later (risks).
- **Banners:** OBJECTIVE COMPLETE, CHECKPOINT, BOSS NAME (on its first sight), MISSION FAILED · BACK TO CHECKPOINT.
- **Boss bar** (top centre) while a boss is engaged.
- **The minimap:** objectives through `MinimapObjectives` (the hook FRONTLINE uses), escort paths, no-drop zones
  hatched.
- **The death screen:** the respawn timer, or "NO DROP HERE: WAITING FOR OPEN SKY", or "REBOOT IN 0:14 · A SQUAD
  MEMBER CAN BRING YOU BACK"; the reserve kit.
- **The debrief:** objectives and optional objectives, time, deaths, intel, what came home, reward crates opened one
  by one.

## 7. Technical plan

### 7.1 A campaign mode next to the others

- **`Mode::Campaign`** in `vetf_sim::data` (the protocol's `MatchMode`), with a protocol bump. `has_teams`: the squad is
  team A and enemies are team B for every team check (friend and foe, glow, shots), so it is true; `is_deathmatch`:
  false (no points, no streaks, no kill refill); `has_lobby`: true. Every `match` on `Mode` gets an arm.
- **`rules.ron` `campaign`**: players, respawn and reboot defaults, kill refill (none), throwables per kit.
- **The lobby** (DL 15): HOST GAME gets a CAMPAIGN card (DL 28's cards). It opens the **mission select**: chapters as
  rows of map cards, missions locked and unlocked from the host's save, the difficulty, the squad size. The lobby then
  shows the mission's briefing card, the gear choice per player and READY.
- **A mission is a match**: the host loads the mission's map, lays its props and interactables, and runs it. When it
  ends, the debrief shows and everyone returns to the lobby (the battle royale's end board works the same way).
- **Map variants:** a mission names a map and may set its time of day (`lighting.ron` entry) and turn its cycles on
  or off. Mission-only props (the quay beam pad) come from the mission file, placed like build mode's placements.

### 7.2 Data files

All in `game/assets/data/campaign/`:

| File | Holds |
|---|---|
| `campaign.ron` | chapters (order, title, maps, missions), unlock rules, difficulty table, co-op numbers, reward rules |
| `objectives.ron` | the defaults of every objective type (hold rates, carry speed, reset times, warm-up rules, reboot) |
| `missions/<id>.ron` | one per mission: the map, drop zone, props, movers and their scripts, hazards, stages, objectives, triggers, waves, bosses, intel, rewards |
| `radio.ron` | every radio line: id, speaker, text, priority, (later) its voice file |
| `intel.ron` | every intel item: id, title, text, where it is found |
| `mover_scripts.ron` | reusable mover scripts per map (the yard crane's per-stop scripts, the trams, the climber) |

Enemy roles and waves name ids from ENEMIES.md's data. Items and reward boxes are `items.ron` and `loot_boxes.ron` ids.

A mission file (the first slice, shortened; positions in the design frame, metres):

```ron
// 1-1 NIGHT SHIFT (design/systems/CAMPAIGN.md 7.7). Harbour Yard.
(
    id: "c1_night_shift",
    map: "harbour_yard",
    title: "NIGHT SHIFT",
    lighting: Some("harbour_dusk"),
    players: (min: 1, max: 4),
    kit: Loaner("c1_loaner"),               // items.ron kits: the mission's LOANER kit
    drop: (zone: (2.0, 22.0, 11.0, 48.0)),  // the west spawn strip
    props: [
        (id: "quay_pad", prop: "beam_pad", at: (88.0, 56.0, 0.0), yaw: 0.0),
        (id: "crane_console", prop: "console", at: (6.0, 57.0, 0.0), yaw: 90.0),
    ],
    movers: {
        // The yard crane waits at the middle stop until called (its cycle is off in this mission).
        "yard_crane": (cycle: false, rest: "middle_high"),
    },
    stages: [
        (
            id: "console",
            objectives: [
                (id: "reach", kind: Reach(zone: Circle((6.0, 57.0), 5.0))),
                (id: "hack", kind: Interact(target: "crane_console", hold_s: 6.0, interrupt: Damage), needs: ["reach"]),
            ],
            on: [
                (OnStageStart, [Radio("pell_c1_drop"), Spawn("yard_frames")]),
                (OnObjective("hack", Progress(0.5)), [Radio("spare_c1_hello")]),
            ],
        ),
        (
            id: "crane",
            objectives: [
                (id: "call", kind: Ride(mover: "yard_crane", script: "middle_shift", start: Call("crane_console"))),
                (id: "hold", kind: Hold(zone: Circle((52.5, 43.0), 6.0), until: Mover("yard_crane", Arrived))),
            ],
            on: [
                (OnObjective("call", Active), [Spawn("wave_1"), Marker("orange_box", Show)]),
                (OnMover("yard_crane", Progress(0.5)), [Spawn("wave_2")]),
                (OnStageDone, [Checkpoint, Door("orange_box_doors", Open)]),
            ],
        ),
        (
            id: "manifest",
            objectives: [
                (id: "take", kind: Carry(item: "berth_manifest", from: "orange_box", to: "quay_pad", pocket: false)),
                (id: "logs", kind: Intel(ids: ["c1_bill_of_lading", "c1_crane_log"]), optional: true),
            ],
            on: [(OnObjective("take", Done), [Radio("pell_c1_berth0"), Checkpoint])],
        ),
        (
            id: "extract",
            objectives: [
                (id: "pad", kind: DefendStation(station: "quay_pad", warm_s: 60.0, window_s: 20.0)),
            ],
            on: [
                (OnStageStart, [Spawn("wave_3")]),
                (OnObjective("pad", Progress(0.6)), [Spawn("lead_wave"), Radio("pell_c1_lead")]),
            ],
        ),
    ],
    waves: {
        // Roles name ENEMIES.md units; until its NPC frames exist, "unlinked_docker" is a seat bot (bots.ron).
        "yard_frames": (spawns: [(role: "unlinked_docker", count: 3, at: ["east_strip"], behaviour: Guard)]),
        "wave_1": (spawns: [(role: "unlinked_docker", count: 2, at: ["east_strip", "warehouse_east"], behaviour: Attack("hold"))]),
        "wave_2": (spawns: [(role: "unlinked_docker", count: 3, at: ["quay_east"], behaviour: Attack("hold"))]),
        "wave_3": (spawns: [(role: "unlinked_docker", count: 3, at: ["east_strip"], behaviour: Attack("pad"))]),
        "lead_wave": (spawns: [
            (role: "docker_foreman", count: 1, at: ["warehouse_east"], behaviour: Attack("pad"), tag: "lead"),
            (role: "unlinked_docker", count: 2, at: ["warehouse_east"], behaviour: Guard("lead")),
        ]),
    },
    rewards: (crates_per_objective: 1, first_clear: [("t2_comp_556", 1)]),
)
```

**The data check** (a test, as the loot check does) refuses: an unknown map, prop, item, role, radio line, intel or
mover id; a stage with no non-optional objective; an objective that `needs` a later one; a mission with no extract
(DEFEND STATION or the finale's flag); any position outside the map's bounds or not on floor (as the battle royale's
loot-spot test does); a wave spawn point that can see the drop zone.

### 7.3 Code: engine-free rules, a thin game layer

| Where | What |
|---|---|
| `vetf_sim::campaign` (new, engine-free, unit-tested) | `CampaignFile`, `MissionFile` (the RON shapes); `MissionRun`: the stage and objective state machine; `MissionRun::tick(&MissionInputs) -> Vec<MissionEvent>`; each objective type's step function; `MoverRuns` and the mover script player; the data check |
| `vetf_sim::maps` | `scripted_at(name, tick, hz, &MoverRuns)`; Harbour Yard's crane split into per-stop scripts (its `legs()` already are) |
| `vetf_sim::interact` | `Target::Objective(id)` and hold-to-interact |
| `vetf_net` | `Mode::Campaign`, `MissionState` (on the match entity), `MissionEvent` messages (radio, banner, intel), `MissionResult` (to each client at the end) |
| `val_etf::campaign` (new) | `host.rs`: builds `MissionInputs` from the world each fixed tick (in `SimSystems::Resolve`, after interact), applies events (spawn, doors, movers, extract); `hud.rs`: tracker, markers, radio, banners, boss bar, debrief; `select.rs`: mission select and briefing; `save.rs`: `campaign.ron` |
| `val_etf::bots` | until ENEMIES.md's machines and NPC frames exist: seat bots as wave enemies (Unlinked dockers) with a behaviour (Guard, Attack(objective)) and legs from the battle royale's nav grid |

`MissionInputs` is plain data: each squad frame (id, position, alive, rebooting), enemies by tag and position, F
presses on objective targets, damage to objective things, mover progress, the tick. That keeps every rule testable
without Bevy.

### 7.4 Netcode

- **`MissionState`** (replicated on the match entity, sent on change): mission id, stage index, the mission seed, one
  compact entry per objective (`state: u8`, `meter: u8`, `holder: Option<PlayerId>`, `timer_end_tick: Option<u32>`),
  the mover runs (section 6.2), hazard phases, flags, the boss's health. A few dozen bytes; meters at most 5 times a
  second.
- **Events** (reliable messages, stamped with the tick): radio lines, banners, intel found, checkpoints. A player who
  joins late gets the full `MissionState` and the radio line now playing, not the history.
- **Movers:** cycles send nothing; triggered movers send their start record; driven movers send `s` and `speed` on change
  (section 6.2). All are posed on every client from the tick, so collision agrees.
- **Shots against movers:** the host traces a shot against movers as they were at the shooter's view tick (the same
  work FRONTLINE needs for its trucks).
- **Enemies:** ENEMIES.md and its tech plan decide how machines and NPC frames replicate, and set the caps (ENEMIES
  C10: 40 alive and 28 active for a campaign mission); the budget note is in the risks. Until NPC frames exist, enemy
  frames are seat bots (up to 10 seats in all), which caps the first slice at 4 players and 6 bots alive at once.
- **Authority and trust:** the host decides objectives, rewards and the end. Each client writes its own save from the
  host's `MissionResult`. Friends trust each other, as in the rest of the serverless design (ACCOUNTS.md).

### 7.5 Save progress

- **`campaign.ron`** in the config folder (next to `stash.ron`, `profile.ron`, `history.ron`), versioned, with
  `campaign.prev.ron` kept before each save (the stash's rule):

```ron
(
    version: 1,
    missions: {
        "c0_splinter": (done: true, first_clear_paid: true, best_s: Some(611.0), best_difficulty: Standard),
        "c1_night_shift": (done: true, first_clear_paid: true, best_s: Some(734.0), best_difficulty: Hard),
    },
    intel: ["c1_bill_of_lading", "c1_crane_log"],
    flags: ["met_spare_voice"],
    ending: None,               // Some(Silence) | Some(Recover)
    link_bonus: 1,              // link levels from chapter ends (INVENTORY.md 8 adds it)
)
```

- **No saves inside a mission** (they are 10-25 minutes). Checkpoints live only in the host's memory. Quitting a
  mission is quitting it (the safe pocket still comes home).
- **Unlocks:** a mission unlocks when the one before it is done; a chapter when the last mission of the one before it
  is done. Chapters 2-4 could be unlocked together after chapter 1 (an open question).
- **Rewards** go into the stash through its INCOMING strip once the stash exists; until then, first-clear rewards are
  recorded as owed (`owed: [...]`) and paid when it lands.
- **The account page** (ACCOUNTS.md 7) lists `campaign.ron`; EXPORT, TRANSFER and DELETE MY DATA include it.

### 7.6 Tests

- Objective math: HOLD rates by player count and the contested freeze; CARRY drop and reset timers; DEFEND's pause
  rules and window; INTERACT interrupts, multi-key windows and reverts; ESCORT speed and checkpoints; reboot windows.
- The mission machine: stages advance only when their required objectives are done; `needs` order; optional ones never
  fail a mission; checkpoints restore the right stage; flags branch.
- Movers: a triggered mover's pose depends only on `tick - start_tick` (host and client agree at every tick, with pauses);
  a driven mover's extrapolation matches the host's within a set error; no mover crushes (it stops or pushes out);
  every drawn piece stays inside its collision box (Harbour Yard's rule).
- Serialization: `MissionState`, the mover records and `campaign.ron` round-trip; old save versions load.
- The data check on every mission file (section 7.2), run in `cargo test`.

### 7.7 The order to build it in

Each step is playable or testable on its own. The first slice is steps 1-6.

| Step | What | Playable result |
|---|---|---|
| 1 | `vetf_sim::campaign`: the mission machine with REACH, INTERACT, HOLD, CARRY, DEFEND STATION, SURVIVE (waves); the RON shapes; the data check; tests | `cargo test` |
| 2 | Triggered movers: `MoverRuns`, `scripted_at` with runs; Harbour Yard's crane as per-stop scripts that wait until called; tests that host and client poses agree | The crane waits, then moves on a command (a dev key) |
| 3 | `Mode::Campaign`, protocol bump, `MissionState`; `val_etf::campaign::host`: drop by pod, props, `Target::Objective`, waves of bots with Guard/Attack behaviours and nav-grid legs on Harbour Yard | `--host harbour_yard --mode campaign --mission c1_night_shift` plays the mission end to end |
| 4 | The HUD: tracker, markers, radio subtitles, banners, the debrief | It reads as a mission |
| 5 | The mission select and the briefing in HOST GAME and the lobby; LOANER kits; `campaign.ron` | Pick and replay it from the menus |
| 6 | Tuning pass on NIGHT SHIFT from the user's playtest | **The first slice** |
| 7 | The prologue (SPLINTER) on the scrap robot; intel and the ship's log | Chapter 0 |
| 8 | Driven movers (ESCORT); pushing players; shots against movers at the view tick; carry on tilting movers | Ready for Harbour Front and the liner |
| 9 | ENEMIES.md's machines as wave and boss roles; boss spawns with guards; reboot and frame reserves; difficulty | Chapter 1 complete, once Harbour Front is built |
| 10 | OWN KIT and the wreck rule, once the stash exists | The economy link |
| 11 | Chapters 2-7, each when its map is done: its hazards, movers and missions in data | One chapter at a time |

**The first slice in detail: 1-1 NIGHT SHIFT on Harbour Yard (about 12 minutes).**
- **Why this one:** Harbour Yard is the one finished ink-and-cel map, and its crane is already a scripted mover with
  riding and collision. The slice proves the four new things the whole campaign stands on: a mission running from
  data, objectives on the host tick, a mover players start, and an extract at a beam station. Its enemies are today's
  bots as Unlinked dockers, so it does not wait for the machines. If ENEMIES.md's first step (the new aim model,
  senses and strafing on today's bots) lands first, the slice gets it for free.
- **The run:**
  1. **Drop** (pods on the west strip, dusk). PELL briefs: a quiet port, the hive wants its logs.
  2. **The console:** reach the north-west gatehouse and hack the crane console (6 s hold; damage interrupts). Three
     Unlinked dockers guard the yard (Guard). SPARE's first line, halfway through the hack: a scratchy voice on the
     port's band that knows the console's code.
  3. **The crane:** call it. It drives to the middle stop and shifts the orange box north of the tower so its doors
     face the alley (about 45 s, the box's existing leg). Hold the ground under it while two waves come at you from
     the east and the quay. Players can jet onto the gantry and ride it, as today.
  4. **The manifest:** open the box (its doors open on the checkpoint), take the manifest (CARRY: slow, sidearm only),
     and bring it to the beam pad on the quay's east end. Optional: two intel items (a bill of lading, the crane's
     log). PELL reads the manifest: "BERTH 0? There's no berth zero on any chart."
  5. **Extract:** the pad warms up for 60 s; a wave, then the docker foreman with two guards at 60 %. When the beam is
     ready, step on the pad. Debrief.
- **What it needs that does not exist:** steps 1-5 above, the beam pad and console props (ink-and-cel kit pieces, built
  by the local session), a dusk lighting entry, and a handful of radio lines.

### 7.8 Risks

| Risk | Why | What helps |
|---|---|---|
| **Maps are the long pole.** | Seven new maps, each a big build (ink and cel, collision, art inside its boxes). | Chapters ship one map at a time; chapters 2-4 can swap; the campaign is useful from chapter 1. |
| **Enemy count against bandwidth and CPU.** | The host already sends every player to every player; 20-30 machines at once is a new load. Bots take seats today (cap 10). | ENEMIES.md gives machines a lighter snapshot than players; the campaign caps live enemies per wave (`max_alive`, e.g. 16); spawners refill out of sight. |
| **Bot movement on tall, moving maps.** | Bots are ground-only today; the crane, the ship deck, the liner's tilt and the climber need jets, ladders and boarding. | Missions keep required routes on the ground at first; high ground is the players' advantage. Nav grids get "mover links" later. |
| **Driven movers and prediction.** | A truck that stops because of players is no longer a pure function of the tick. | Slow speeds, eased stops, the speed sent ahead of time where possible (a truck "brakes" over 1 s), and the rollback re-poses it. |
| **Tilting floors.** | The liner's list and the wreck's settling move the floor under players. | Steps, not a smooth roll; carry learns rotation; the first version can tilt only while nobody stands on the piece (data check). |
| **Content volume.** | 22 missions, a few hundred radio lines, intel, bosses. | Missions reuse the catalogue; radio is text first; intro and outro films from concept art with the local H3 model (DL 25 allows it). |
| **Voice.** | Radio lines read better voiced. | Subtitles with a per-speaker glyph sound (blips, a scratchy band for SPARE, a chime for CAIRN) first; voice later, an open question. |
| **The stash is not built.** | OWN KIT and stash rewards need it. | LOANER only until then; rewards owed in `campaign.ron`. |
| **Story spine changes late.** | A twist touches many missions. | Missions name places and objectives; story lives in `radio.ron` and `intel.ron`, so a spine change is mostly text. |
| **Scope creep in co-op.** | Revive, drop-in, scaling, difficulty, allies. | Build order puts each after the slice; allied machines are last and optional. |

## 8. What to watch in playtests

- NIGHT SHIFT: is calling the crane and holding under it fun, or a wait? Does the box move read as "the crane did
  something for us"?
- Are objectives clear without reading the tracker? Do players find the console, the box, the pad?
- Is the carry too slow or too punishing (sidearm only)?
- Is a 60 s warm-up the right length for a final fight?
- Solo against a squad of four: does the wave scaling hold?
- Do the radio lines get read during fights, or missed?

## 9. Open questions for the user

All of them, merged with the other design docs' questions and with those DIRECTION_LOG 52 answered taken out, are in
`design/systems/CANON.md`, section 10 ("Questions for the user"), each with answer options and a recommendation. The
campaign's own are there under "Story and lore" and "The campaign".
