# Canonical names (one name per thing)

**Status: a proposal, except where a row says "decided".** One table of every name the design docs use for maps,
bodies, bosses, machines, factions, characters, places and things, so all docs say the same. **Decided** means the user
chose it (`art/DIRECTION_LOG.md` item n). **Proposed** means a doc proposed it and it waits for the user (the questions
in section 10). **Retired** means a name that was used and is replaced. Where another doc disagrees with this file,
this file wins until the user answers.

The lore behind the names is `design/systems/CAMPAIGN_LORE_BIBLE.md` (a proposal; the user said the old lore can
change, so only DIRECTION_LOG is fixed). Second pass, 2026-12-07.

## 1. The game and the world

| Canonical | What | Status | Replaces / notes |
|---|---|---|---|
| **SHARD/LINE** | The game's title (the launcher's folder is SHARDLINE). In the lore, a **shard** is a mind sent down **the line**. | the title in use; the lore reading proposed | |
| **the Pair**: **Brand** and **Coal** | The twin suns, big white and small orange. | the suns decided (DL 23); names proposed | |
| **Hesper** | The Earth-like planet. | the planet decided (DL 22-23); name proposed | `maps.ron` "The big planet" |
| **Lisle** | The ocean moon. | moon decided (DL 23); name proposed | `maps.ron` "Ocean moon" |
| **Calve** | The ice moon. | moon decided (DL 35); name proposed | `maps.ron` "Ice moon"; an early draft's "Rime" (retired: rime glass) |
| **Ochre** | The desert moon. | moon decided (DL 23); name proposed | `maps.ron` "Desert moon" |
| the range moon | The old gun range's body. Outside the story. | as in `maps.ron` | |

## 2. Mechanics words

| Canonical | What | Status |
|---|---|---|
| **frame** | A robot body run from orbit through the link. | decided (DL 24, 29) |
| **link**; **the line** (lower case) | The connection ship to frame; "the line" is the shards' word. | link decided; "the line" proposed |
| **safe pocket** (link pocket), **the last burst** | What the link carries up when a frame dies. | decided (DL 30, 43) |
| **drop pod**, **beam station** (pad, receiver), **extract** | Down by pod, up by station. | decided (DL 43) |
| **halo**, **halo core** | Armour any frame wears, from cores in head, torso, arms, legs; shown as plates. | decided (DL 41-42, 51) |
| **rime glass** | The crystal halo cores are grown from, in deep ice. | decided (DL 52); "also every station's coil" proposed |
| **scrap robot**, **free run** | A half-broken robot run by a copy. | decided (DL 29-30) |
| **shard**, **splinter** | A mind on the line; a free-run copy that is not coming back. | proposed |
| **reboot**, **no-drop zone**, **intel** | Co-op revive; where pods can't land; story pick-ups. | proposed (CAMPAIGN.md) |

## 3. Maps

| Card name | Map id / folder | Body | Status | Old and placeholder names to retire |
|---|---|---|---|---|
| **Harbour Yard** | `harbour_yard` | Lisle | decided (DL 48) | |
| **Harbour Front** | `harbour_front` | Lisle | proposed (DL 49, FRONTLINE's map) | |
| **Landfall Valley** | `extraction` | Hesper | decided (DL 38) | |
| **Old Haven** | `wervik_town` | Hesper | decided (DL 38) | Wervik |
| **Model Row** | `showhome` | Lisle | in `maps.ron` | Showhome |
| **Fjord range** | `fjord_range` | Calve | decided (DL 35-37) | |
| **HOLLOW SUN** | `canyon_reactor` | Ochre | proposed (its MAP.md 2) | REDWALL REACTOR (UI mockup), SUNDER GORGE, REDLINE DAM, "Narrows Dam" (an early campaign draft) |
| **RIMEWELL** | `ice_station` | Calve | **decided (DL 52)** | RIME STATION (UI mockup), PARHELION SHELF, HOARLINE |
| **HULLFALL** | `colony_wreck` (code id proposed: `hullfall`) | Hesper | proposed (its MAP.md 2) | SHIPFALL (UI mockup), LANTERN SCAR (now clashes), LONG PATIENCE (kept as the hauler's name) |
| **OPALINE** | `cruise_liner` | Lisle | proposed here | GRAND MERIDIAN (UI mockup); OPALINE REEF (its MAP.md's pick: two "REEF" maps on Lisle would read alike, so the card drops "REEF"), THE LONG HOLIDAY, GILT SHOAL; _Bellwether_ (an early campaign draft) |
| **LANTERN REEF** | `deep_city` | Lisle | **decided (DL 52)** | DEEPWELL (UI mockup), TIDEGLASS, KELPHOLM |
| **PLUMB LINE** | `tether_base` | Hesper | proposed (its MAP.md 3) | TETHER ANCHOR (UI mockup), SKYFOOT, SPINDLE STATION |

## 4. Bosses

### 4.1 One raid boss per map (proposed: the user decides, questions 16-21)

| Map | Canonical raid boss | Kind | Raid chance (proposed) | Why this one |
|---|---|---|---|---|
| Harbour Front (and Harbour Yard's campaign) | **THE STEVEDORE** | Unlinked | 35 % | No clash (ENEMIES C2). |
| Landfall Valley | **THE ROADCREW** (FLAGMAN, TARMAC, CONE) | Unlinked | 25 % (10 % on Harbour Front) | No clash (ENEMIES C3). |
| HOLLOW SUN | **KILN** | Caretaker prime | 40 % (the map doc; ENEMIES says 100 % dormant) | Both docs agree on KILN (the map calls it "the reactor's keeper": a description, not a second name). Only the chance differs. |
| RIMEWELL | **KELVIN** | Caretaker prime | 35 % | The map's own: the drill's maintenance walker rides the shaft during a core pull and owns the Brine Hall arena, so it is built from the map's systems. ENEMIES' Unlinked sniper "RIME" also clashed with **rime glass** (DL 52). |
| HULLFALL | **THE CASTAWAY** | House frame (a stored copy) | 35 % | The map's own: it uses the bulkheads, the fuel valves and the relay, and it carries the campaign's twist (the House keeper). ENEMIES' SHEPHERD is a forest roamer that fits any woods. |
| OPALINE | **THE COMMODORE** | Caretaker prime | 35 % | The map's own: it is baited by the ship's power switch and drops the Receiver Coil the Funnel Uplink needs. ENEMIES' PURSER has no tie to the map's systems. |
| LANTERN REEF | **UNDERTOW** | Caretaker prime | 35 % (the map doc; ENEMIES says 100 % asleep) | Both docs agree. In PvP raids too (decided, DL 52). |
| PLUMB LINE | **THE DISPATCHER** | Caretaker prime (the Line's) | 40 % | The map's own: it keeps the timetable, holds the platform at each boarding, reacts to the slack lever and the console, and drops the DISPATCH KEY. ENEMIES' ASCENDER (down the cable as an event) becomes the finale's boss. |

### 4.2 Mission bosses and moved bosses (proposed)

| Name | Where now | Status |
|---|---|---|
| **ASCENDER** | CAMPAIGN 7-3, fought on the cable; a rare PLUMB LINE raid event later, if wanted | moved (was ENEMIES' tether boss) |
| **THE SHEPHERD** | CAMPAIGN 4-1 (HULLFALL's woods); free for a later forest map | moved (was ENEMIES' colony_wreck boss) |
| **SNOWBLIND** | CAMPAIGN 3-1, an Unlinked sniper elite on Rimewell's radio mast | renamed from **RIME** (retired) |
| **THE ASSESSOR** | CAMPAIGN 7-2, House Tallage's command frame | campaign only |
| **docker foreman** | CAMPAIGN 1-1, a lead frame (mini-boss) | campaign only |
| **THE PURSER** | none | **retired** (its bellhops stay as OPALINE's SKITTER variant) |
| **THE CUSTODIAL** | none | **retired** (an early campaign draft; THE CASTAWAY is the same idea) |
| **THE KEEPER** | none | not a name: HOLLOW SUN calls KILN "the reactor's keeper" |

Guards that keep a map's own name (boss guards, not roster units): **Hollows** (the Castaway's older House frames),
**linemen** (the Dispatcher's Authority robots; one carries a tension plate), **Bosuns** (the Commodore's plated
HOUNDs), **dockers** (THE STEVEDORE's), **spotters** (SNOWBLIND's).

## 5. Machines

**The roster** (ENEMIES.md B2, proposed; HOUND and SKITTER first, decided DL 52): **HOUND**, **SKITTER**, **LOOKOUT**,
**PICKET**, **TRESTLE**, **PLOW**, **LONGSIGHT**, **CRADLE**, **LAMPREY**. They are **the Caretakers**, CAIRN's machines.

A map's local name is a **variant** (a skin and small stat changes) of a roster unit, so the roster stays small:

| Map doc's name | Map | Canonical | Status |
|---|---|---|---|
| RATTER | LANTERN REEF | HOUND (KEEL's white and teal) | proposed |
| LIMPET | LANTERN REEF | PICKET on a rail | proposed |
| BULKHEAD | LANTERN REEF | PLOW | proposed |
| **SKATE** | LANTERN REEF | a new aquatic drone (no roster unit fits); later | proposed |
| MOWER, feeder drones | LANTERN REEF | ambient props, harmless, no tattling (decided, DL 52) | decided |
| deck dogs, Bosuns | OPALINE | HOUND; Bosuns are the Commodore's plated HOUNDs | proposed |
| gull drones | OPALINE | LOOKOUT | proposed |
| bollard turrets | OPALINE | PICKET | proposed |
| bellhops | OPALINE | SKITTER (ENEMIES C8's variant) | proposed |
| plough dogs, survey drones, station turrets, the walker | RIMEWELL | HOUND, LOOKOUT, PICKET (wake on station power and shoot everyone: decided, DL 52), TRESTLE | proposed |
| salvage dogs, deck turrets, cargo walker | HULLFALL | HOUND, PICKET, TRESTLE | proposed |
| ribbon crawlers | PLUMB LINE | SKITTER (on the Line) | proposed |
| sentries, spotter drone, hounds | PLUMB LINE | PICKET, LOOKOUT, HOUND | proposed |
| maintenance crawler | (the ark, an early draft) | retired | retired |

## 6. Factions and characters

| Canonical | What | Status |
|---|---|---|
| **the Housefleets**; **a House** | The player's civilisation of minds on ships; a family of ships. | proposed |
| **House Aumbry** | The player's House. | proposed |
| **_Small Hours_** | The player's tug (DL 23's lived-in explorer ship). | the ship's look decided; the name proposed |
| **PELL** | The _Small Hours_' ship mind; the voice in the player's ear. | proposed |
| **House Tallage**, **the _Tithe_**, **the Assessor** | The rival House, its ship, its officer. | proposed |
| **the Charter** | The colonists and their founding document. | proposed |
| **Odile Sarr** | Speaker of the Charter's council in Lowhaven. | proposed |
| **Dr. Ilse Brandt** | The Rimewell researcher who decoded the Lodestone. | proposed |
| **CAIRN** | The colony's caretaker system (once the ark's). | proposed |
| **KEEL**, **STEWARD**, **the Dispatcher** | CAIRN's local hands at LANTERN REEF, on the _Opaline_, on the Line. | proposed (the map docs' names) |
| **the Ascent Authority** | The colony body that built and ran the Line. | proposed (PLUMB LINE's) |
| **the Caretakers** | CAIRN's machines. | proposed (ENEMIES.md's) |
| **the Unlinked** | Splinters left on the planet that faded; rogue frames. | proposed (ENEMIES.md's) |
| **the Claimants** | Shards of other Houses; the other players in multiplayer. | proposed |
| **SPARE** | The player's own splinter from the prologue, kept alive below. | proposed |
| **the Castaway** | The ark's House keeper, a copy in the relay; HULLFALL's boss. | proposed (HULLFALL's) |

## 7. Places and things

| Canonical | What | Status | Replaces |
|---|---|---|---|
| **the _Far Errand_** | The House ark that brought the colonists (off-map). | proposed | the ark "_Long Patience_" of an early draft |
| **the Landfall** | The ark's landing, year 0. | proposed (DL 38 named Landfall Valley) | |
| **the _Long Patience_** | The colony hauler that fell carrying the relay: HULLFALL's wreck. | proposed (HULLFALL's) | |
| **the Listener** | The ark's House relay, in HULLFALL's crater; the pattern of every station; its key the **LISTENER KEY**. | proposed here | HULLFALL's "the Lantern", "LANTERN KEY" (clash with LANTERN REEF) |
| **the Lodestone** | The House seed marker in Calve's deep ice (RIMEWELL's Brine Hall). | proposed | |
| **the Crown** | The tether's counterweight station in orbit; the beam network's hub and master lock. | proposed (PLUMB LINE's) | "the Masthead" (an early campaign draft) |
| **the Line** (capital L) | The tether. | proposed (PLUMB LINE's) | "the Tether" |
| **the Anchor**, **Spindle**, **Car Six**, **the Parting**, **the Lamp House**, **the Tamber Plateau** | PLUMB LINE's places and history. | proposed (PLUMB LINE's) | |
| **the Hollow Sun** plant, **the Sunder**, **Redmesa**, **the Uplink** | HOLLOW SUN's plant, river, company town, beam station. | proposed (HOLLOW SUN's) | "Narrows Dam" |
| **Rimewell Station**, **the Brine Hall** | RIMEWELL's station and its deepest chamber. | decided name (DL 52); places proposed | |
| **MS _Opaline_**, **STEWARD**, **the Citadel**, **the Opal Dome** | OPALINE's ship, system, armoured room (the hidden receiver), atrium glass top. | proposed | _Bellwether_; the dome's "the Lantern" |
| **Lantern Reef** (the city), **KEEL**, **the Mule** | LANTERN REEF's city, caretaker, supply sub. | city name decided (DL 52); the rest proposed | Tideglass |
| **Lowhaven** | The colony's hiding place, a deep habitat off Lisle's shelf, off every map. | proposed | |
| **the Held**, **the Wakers** | The fifty million colonists kept asleep in the beam in Lowhaven; the thirty thousand who stay awake to look after them (lore bible 3.1). | the idea and the fifty million decided (2026-12-23); the names proposed | "forty thousand" as the whole colony; it is now only Lisle Port's town |
| **Lisle Port**, **BERTH 0** | The harbour maps' port; the Mule's covered pen at the quay's end. | proposed | "a lift shaft under bay 2" (an early draft) |
| **LISLE DEEP** | Where Hollow Sun's power goes (Lowhaven). | proposed | |
| **the Hush** | The night in year 128 when every colonist, all fifty million, vanished. | proposed | |
| **Old Haven**, **Landfall Valley** | The first town; the valley of the landfall. | decided (DL 38) | |

## 8. Clashes, and how they are settled (proposed)

| Clash | Settled as |
|---|---|
| **"Lantern" three times:** LANTERN REEF (the user's pick), HULLFALL's relay "the Lantern", OPALINE's atrium dome "the Lantern" | The city keeps it (decided). The relay becomes **the Listener** (it is the House's ear in orbit) and the dome **the Opal Dome**. |
| **Two "REEF" maps on Lisle:** LANTERN REEF and OPALINE REEF | The liner's card becomes **OPALINE**. |
| **RIME** (a boss) and **rime glass** (DL 52's crystal) | The boss is renamed **SNOWBLIND**; the ice moon is **Calve**, never "Rime". |
| **The tether's top:** "the Crown" (PLUMB LINE) and "the Masthead" (the campaign's first draft) | **the Crown**, the map's own name. LANTERN REEF's "Crown Walk" (a maintenance ring on a dome) and the armour's "crown" plate (DL 51) are ordinary words and can stay. |
| **_Long Patience_:** the campaign's ark and HULLFALL's hauler | The hauler keeps it; the ark is the **_Far Errand_**. |
| **Bosses:** KELVIN or RIME, DISPATCHER or ASCENDER, CASTAWAY or SHEPHERD, COMMODORE or PURSER | The map's own boss in each case (section 4). |
| **Who built the beam stations:** the colony (campaign), copies of the relay (HULLFALL), from the Line's hardware (PLUMB LINE: "the frames' ship's engineers"), "the orbiters" (RIMEWELL) | The colony, on the relay's pattern, with rime glass; the Line's Lamp House was the first big one. The two lines that say the player's people built them (PLUMB LINE section 2, RIMEWELL section 1) are left as they are and listed in section 9. |

## 9. Names still to swap in files this pass did not edit

| File | What to swap | When |
|---|---|---|
| `design/ui/ink_cel/src/01_play.html` (PLAY grid) and `design/ui/ink_cel/IMPLEMENTATION_PLAN.md` (its decision 5) | REDWALL REACTOR → **HOLLOW SUN**; TETHER ANCHOR → **PLUMB LINE**; SHIPFALL → **HULLFALL**; RIME STATION → **RIMEWELL**; GRAND MERIDIAN → **OPALINE**; DEEPWELL → **LANTERN REEF** | RIMEWELL and LANTERN REEF now (decided); the rest when the user answers questions 11-14 |
| `design/maps/colony_wreck/` (MAP.md, CONCEPT_PROMPTS.md, `src/layout.py`, the plan's labels) | "the Lantern" → the Listener; LANTERN KEY → LISTENER KEY; drop LANTERN SCAR from the name list | when the user answers question 7 |
| `design/maps/cruise_liner/` (MAP.md, `src/make_plans.py`, the data name `opaline_reef.ron`) | OPALINE REEF → OPALINE; the dome "the Lantern" → the Opal Dome | when the user answers questions 8 and 14 |
| `design/maps/deep_city/CONCEPT_PROMPTS.md`, `src/make_plan.py` (the plan's title) | TIDEGLASS → LANTERN REEF | now (decided); the PNGs need re-rendering |
| `design/systems/ENEMY_CONCEPT_PROMPTS.md` | RIME → SNOWBLIND; THE PURSER retired; ASCENDER and THE SHEPHERD as mission bosses; prompts for KELVIN, THE CASTAWAY, THE COMMODORE and THE DISPATCHER live in their map docs | when the user answers questions 16-19 |
| `design/maps/tether_base/MAP.md` section 2 | "the frames' ship's engineers built the first stations from Authority hardware" → the colony built them on the relay's pattern | if the user accepts the lore bible (question 4) |
| `design/maps/ice_station/MAP.md` section 1 | "the orbiters put beam stations here" → the colony did | same |
| `design/LORE.md` | rewritten from the lore bible | same |

---

## 10. Questions for the user

**Answered 2026-12-08 (questions 1-60): see `art/DIRECTION_LOG.md` 58.** The tether map is SKYFOOT, not PLUMB LINE. The
rows above still read "proposed" until the docs pass applies the answers.

Every open question of this design run's docs (the six new map docs, ENEMIES.md, CAMPAIGN.md and its lore bible, and
the ink-and-cel UI plan), with duplicates merged and the ones DIRECTION_LOG 52 answered taken out. Each has two to four
answers; **(rec)** marks the recommendation. Older docs' question lists (FRONTLINE, answered by DL 50; INVENTORY,
harbour_front, extraction, the fjord range) are not repeated here.

### A. Story and lore

1. **Which story spine?** (CAMPAIGN.md 1.2, 1.5)
   - **A. "The Quiet World"** (rec): the colony hides from the player's own people, who planted it to harvest it; every
     game system is part of the plot.
   - B. "The Machines Are the Colonists": darker; every enemy is a person.
   - C. "Salvage War": a rival House is the villain; no twist about your own side.
2. **SPARE, the player's own left-behind copy as a radio voice?**
   - **A late reveal** (rec).
   - The centre of the story.
   - Leave it out.
3. **The ending?**
   - **A choice at the Crown (SILENCE or RECOVER), with SILENCE as the canon** (rec).
   - A choice, with no canon.
   - One fixed ending: SILENCE.
   - One fixed ending: RECOVER.
4. **Rewrite `design/LORE.md` from the lore bible?** (DIRECTION_LOG stays as decided)
   - **Yes, all of it** (rec).
   - Yes, but keep some of today's LORE.md (say which).
   - Not yet.
5. **The story's names** (Hesper, Lisle, Calve, Ochre, the Pair; the Housefleets, House Aumbry, the _Small Hours_,
   PELL; the Charter, CAIRN, the Hush, Lowhaven, the _Far Errand_; shard, splinter, the line)?
   - **Keep them all** (rec).
   - Keep most; I'll rename a few.
   - I'll name them myself.
6. **The tether's top?**
   - **The Crown** (rec: the map's own name).
   - The Masthead.
7. **HULLFALL's relay** (its "Lantern" clashes with LANTERN REEF)?
   - **The Listener** (rec).
   - The Beacon.
   - Keep "the Lantern" anyway.
8. **OPALINE's atrium dome** (also "the Lantern")?
   - **The Opal Dome** (rec).
   - The Skylight.
   - Keep "the Lantern".
9. **What crashed at HULLFALL?**
   - **A colony hauler carrying a relay of the players' own people** (rec; the spine needs it).
   - A plain colony hauler (no twist).
   - A station module.
10. **The Castaway's choice at the end of mission 4-3** (send the keeper's copy home, or leave it)?
    - **Keep it, with a consequence later** (rec: sent home, the House learns sooner and 6-3 gets one more enemy squad;
      left, it stays HULLFALL's raid boss).
    - Keep it, cosmetic only.
    - Cut it.

### B. Map names (RIMEWELL and LANTERN REEF are decided)

11. **The canyon reactor?**
    - **HOLLOW SUN** (rec).
    - SUNDER GORGE.
    - REDLINE DAM.
12. **The tether?**
    - **PLUMB LINE** (rec).
    - SKYFOOT.
    - SPINDLE STATION.
13. **The crashed hauler?**
    - **HULLFALL** (rec).
    - LONG PATIENCE.
14. **The cruise liner?**
    - **OPALINE** (rec: two "REEF" maps on one moon would read alike).
    - OPALINE REEF.
    - THE LONG HOLIDAY.
    - GILT SHOAL.
15. **Where the new maps are:** HOLLOW SUN on the desert moon, OPALINE and LANTERN REEF on the ocean moon, HULLFALL and
    PLUMB LINE (on the equator) on the planet?
    - **Yes, as proposed** (rec).
    - Change some (say which).

### C. Bosses

16. **RIMEWELL's boss?**
    - **KELVIN as the raid boss, and the sniper (renamed SNOWBLIND) as a campaign elite** (rec).
    - The sniper as the raid boss.
    - KELVIN only; drop the sniper.
17. **PLUMB LINE's boss?**
    - **THE DISPATCHER as the raid boss; ASCENDER as the campaign finale's boss** (rec).
    - ASCENDER as the raid boss.
    - Both in raids: the Dispatcher, and ASCENDER as a rare event.
18. **HULLFALL's boss?**
    - **THE CASTAWAY; THE SHEPHERD as a campaign mission boss** (rec).
    - THE SHEPHERD as the raid boss.
    - THE CASTAWAY only; drop THE SHEPHERD.
19. **OPALINE's boss?**
    - **THE COMMODORE** (rec).
    - THE PURSER.
    - THE COMMODORE, with THE PURSER as a mini-boss.
20. **How often a boss is in a PvP raid?**
    - **About a third of raids, as the map docs propose (25-40 %)** (rec).
    - Every raid, asleep until woken (ENEMIES.md).
    - Rarer, about 20 %.
21. **Should the Dispatcher board the climber in PvP raids?**
    - **Only in the campaign** (rec).
    - In PvP too.

### D. Machines and bots

22. **After HOUND and SKITTER, which machines next?**
    - **LOOKOUT and PICKET** (rec: every new map uses them).
    - LAMPREY first (for LANTERN REEF's breach).
    - TRESTLE (the heavy walker).
23. **The map docs' local machines** (RATTER, deck dogs, gull drones, LIMPET, BULKHEAD, ribbon crawlers...)?
    - **Skins and small changes on the roster's units** (rec).
    - Some get their own type (say which).
    - Each map its own machines.
24. **SKATE, an aquatic drone for LANTERN REEF?**
    - **Later, after the roster** (rec).
    - Yes, with the map.
    - No.
25. **Bot skill?**
    - **REGULAR by default; the host picks one skill for all bots** (rec).
    - A MIXED setting (some of each).
    - The host picks per bot.
26. **Unlinked scavengers in raids and campaign waves that take no player seat** (a new "NPC frame")?
    - **Yes, build it** (rec).
    - No, keep using seat bots.

### E. The campaign

27. **Squad size?**
    - **Up to 4** (rec).
    - Up to 2.
    - Up to 6.
28. **Gear in the campaign?**
    - **A loaner kit, or your own kit, which you can lose** (rec).
    - No risk at all.
    - Risk only on the hardest difficulty.
29. **Difficulty levels?**
    - **STANDARD, HARD and IRON** (rec).
    - One level.
    - Two levels.
30. **Respawn?**
    - **A new frame by pod after a wait, squad reboots, no pods into caves, domes or deep interiors** (rec).
    - Squad reboots only.
    - Free respawns.
31. **Campaign rewards?**
    - **The link level +1 at the ends of chapters 1, 3 and 7, plus new cosmetics; it never locks what multiplayer has**
      (rec).
    - Cosmetics only.
    - No rewards.
32. **Chapter order?**
    - **Fixed, as listed** (rec: the reveals land in order).
    - Chapters 2-4 unlock together after chapter 1.
33. **The prologue as a free run on a scrap robot?** (It needs a scrap robot that carries a gun: SCRAP CLAW is melee.)
    - **Yes** (rec).
    - Start in a full frame.
34. **The first slice: NIGHT SHIFT on Harbour Yard, with today's bots as the enemy?**
    - **Yes** (rec).
    - Another mission first (say which).
35. **The exact-ammo setting (DL 18) as a campaign host setting, off by default?**
    - **Yes** (rec).
    - No.
36. **The finale at the Crown?**
    - **A short film after the ride first; a small arena later** (rec).
    - A small arena now.
    - The ride ends the campaign.
37. **Allied machines (CAIRN's fighting beside the squad)?**
    - **Only scripted, in mission 6-3** (rec).
    - In every mission after chapter 6.
    - Never.
38. **Voice?**
    - **Text with glyph sounds first, voice later** (rec).
    - Voice from the start.
39. **The campaign on the PLAY screen?**
    - **A wide card at the top of the map grid** (rec).
    - A mode tile beside TDM and FFA.

### F. New maps: shared rules

40. **Map key items** (RELAY FUSE, DISPATCH KEY, LINE CELL, CASK VAULT KEY, LISTENER KEY, FUEL CELL, Master Key,
    Receiver Coil)?
    - **A small "map key" item kind** (rec).
    - Fallbacks instead (halo cores as tokens, doors that open when the boss dies).
41. **Raid lengths** (player counts stay at today's cap of 10, DL 52)?
    - **As each map doc proposes (25-35 minutes)** (rec).
    - 25 minutes everywhere.
    - 30 minutes everywhere.
42. **Map sizes?**
    - **As proposed** (rec).
    - Shrink the biggest (HOLLOW SUN's east and west edges by about 100 m; PLUMB LINE smaller).
43. **Modes on the new maps?**
    - **Extraction and the campaign only, for now** (rec).
    - Add TDM cut-outs (RIMEWELL's drill pad, OPALINE's atrium).
    - Also the battle royale on some, later.
44. **Water?**
    - **Deep water shorts a frame (damage); waist-deep slows; LANTERN REEF's seabed is walked with floaty jumps and no
      jetpack; rivers are waded only at fords** (rec).
    - The same, plus a small water thruster later.
    - Frames can swim.
45. **Falling overboard on OPALINE?**
    - **You can climb back at the port landings** (rec).
    - It kills.
46. **Long falls?**
    - **Keep them as they are; every layer change needs a lift, ladder, zipline or ramp** (rec).
    - Add a jet brake.
47. **Bots filling raids?**
    - **Up to 4 bots fill a raid below the cap, some dropping in late** (rec).
    - Humans only.
    - A fixed number per map.

### G. New maps: their own systems

48. **HOLLOW SUN: can players cut the power again after BLACK START** (after a 120 s lock)?
    - **Yes** (rec).
    - Only KILN can.
49. **HOLLOW SUN: the vent every 6 minutes, with the flood and steam damage?**
    - **Yes** (rec).
    - Less often (every 8-10 minutes).
    - Milder.
50. **HOLLOW SUN: the optional haul trucks and the PURGE button?**
    - **Later** (rec).
    - Now.
    - Never.
51. **RIMEWELL: the whiteout (first at 6-8 min, then every 7-9 min, 75-105 s long)?**
    - **As proposed** (rec).
    - Less often.
    - No whiteout.
52. **RIMEWELL: thin ice?**
    - **Slush you wade out of, never lethal** (rec).
    - Lethal.
53. **HULLFALL: the Bow settles three times a raid (07:00, 14:00, 20:00), and its crew pad dies after the third?**
    - **Yes** (rec).
    - Fewer settles.
54. **HULLFALL: should leaving by the relay count as two extracts toward the link level?**
    - **No** (rec).
    - Yes.
55. **OPALINE: the list (the ship's tilt)?**
    - **It resets every raid** (rec).
    - It carries on from raid to raid.
56. **OPALINE: the power switch (HOTEL, PUMPS, BEAM) at the map's centre?**
    - **Keep it** (rec).
    - Simplify it.
57. **PLUMB LINE: the slack lever (delays a departure by 45 s, once a cycle)?**
    - **Keep it** (rec).
    - Campaign only.
    - Cut it.
58. **PLUMB LINE: the climber ride (beam lock 50 s after departure, 32 s when the Lamp House is powered; wrecks ride
    away with their loot)?**
    - **As proposed** (rec).
    - Shorter.
59. **PLUMB LINE: weather?**
    - **Dust fronts and gusts** (rec).
    - Only one of them.
    - Neither.
60. **Every remaining small map detail as its doc proposes** (timetables and call times, the trams and the tender,
    the salvage crawler that pushes but never hurts, the HULLFALL crew pad without backpacks, ziplines and the snowcat
    train, the Cask Vault on the vent clock, OPALINE grounded on a reef, times of day)?
    - **Yes** (rec).
    - I'll go through them.

### H. The ink-and-cel UI (`design/ui/ink_cel/IMPLEMENTATION_PLAN.md` 9)

61. **Menus and HUD?**
    - **Paper menus with an ink HUD, as the mockups show** (rec).
    - All ink.
62. **Crane yellow as the only call-to-action colour?**
    - **Yes, and move tier IV gold further off it** (rec).
    - Yes, and keep the two close.
63. **Corners?**
    - **Rounded 6 px everywhere** (rec).
    - Keep the cut corners.
64. **Download the Barlow Condensed 800/900 weights (OFL)?**
    - **Yes** (rec).
    - No.
65. **New settings UI OUTLINE (STANDARD, HEAVY) and HUD SURFACES (SOLID, SEE-THROUGH)?**
    - **Yes** (rec).
    - No.
66. **A switch back to the old skin at runtime?**
    - **No; git is the way back** (rec).
    - Yes.
67. **New HUD pieces for the first slice** (compass, objective tracker, uplink countdown, world pins)?
    - **All four** (rec).
    - Only the objective tracker and the uplink countdown.

The UI plan's question on map names is answered by section 3 and the swaps in section 9.

**Count: 67 questions.**
