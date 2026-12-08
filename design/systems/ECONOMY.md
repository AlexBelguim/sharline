# The economy: traders, barter, crafting and contracts with no wiki (design)

DIRECTION_LOG 57. The user (2026-12-08): "should you add a trading and crafting mechanic so we have some more barter
items or crafting items we could find in raid", and "could you make it so active missions are shown in the inventory
and their markers on the minimap so it isn't like other extraction shooters where you need the wiki on the other
screen".

**Status: decided (DIRECTION_LOG 59), not built.** The user answered section 12: everything as recommended, except that
contract markers default to EXACT (AREA stays a setting; the host can still cap to AREA ONLY). Every number is a
placeholder for data (`game/assets/data/economy/`), never code. The data sketches are in `design/systems/economy/data/`
and the mockups in `design/systems/economy/png/` (sources in `src/`, rendered with headless Chrome by `src/render.py`).

It builds on `INVENTORY.md` (the stash, raids, the link pocket, INCOMING, free runs), its section 18 "not in this
design" list (traders and money, crafting, the hideout, quest items, salvage), the loot engine (`loot_boxes.ron`,
`LOOT_SPAWNS.md`, `CONTAINERS.md`), the campaign's objective system (`CAMPAIGN.md` 6) and the canon
(`CANON.md`, `CAMPAIGN_LORE_BIBLE.md`). Names follow CANON.md; new names are marked *new* in section 11.

## 0. In short

- **Loot gets a purpose beyond your own kit.** 44 new raid items in six new categories (MATERIALS, SALVAGE, RIME,
  VALUABLES, KEEPSAKES, RECORDS), each with a role, a rarity, a size, real places it spawns and a line of flavour.
  Machines drop SALVAGE when killed clean (ENEMIES.md B1).
- **One currency, MARKS** (a number in the ship's ledger, not an item, so it is never lost in a raid), plus **barter**
  for the best things. Marks buy the basics; barters gate the strong gear, so found items always matter.
- **Boss lures** (DIRECTION_LOG 58, 2.7): one cheap item per raid boss (KELVIN, THE DISPATCHER, THE CASTAWAY, THE
  COMMODORE, THE BAILIFF), bought or crafted, used in the raid's first minute. It guarantees the boss, which the host
  spawns out of every player's sight between 40 % and 75 % of the raid. Without one, a boss is in about a third of raids.
- **Four traders at the start, a fifth to unlock**, all from the canon: **PELL** (your own ship's stores and the
  workshop), **TANG** of House Ferrule (guns and parts), **HASP** (an Unlinked fence on Lisle Port's open band),
  **THE FACTOR** of House Tallage (buys everything, sells halo cores dear), and later **KEEL** (Lantern Reef's caretaker,
  who wants its machines' parts back).
- **The workshop on the _Small Hours_:** seven modules you build and upgrade with found items (BENCH, PRESS, REPAIR
  BAY, GROW TANK, FABRICATOR, RACKS, UPLINK). Crafts take ship time (minutes to hours, running while you play or are
  away). Crafting fills holes in a kit; it never beats raiding (section 5.4).
- **Contracts** are missions from the traders: VISIT, USE, PLACE, FIND, COLLECT, EXTRACT WITH, KILL, SURVIVE and HAND
  IN, built on **the same objective engine as the campaign** (one engine, two owners). 14 example contracts across the
  seven extraction maps, at their real POIs.
- **No wiki, ever.** A CONTRACTS tab in the inventory; every item's tooltip lists **every use** (contracts, barters,
  crafts, upgrades) with how many you still need; needed items carry a NEED flag in the stash and in raid containers;
  every objective says where in the game's own words and shows it on the **minimap and the big map** (exact points for
  places, areas for finding and fighting, greyed when done); a compact HUD tracker for two pinned contracts. Where an
  item spawns is **computed from the loot data**, so the game can always show "found in" and "likely here".
- **Privacy:** each player's contracts go only between them and the host. Contract items exist only for their owner.
  Nobody learns another player's contracts from the wire or the world.
- **Modes:** extraction is the economy. Free runs feed it. The campaign shares the objective engine and its loot comes
  home; the battle royale, TDM, FFA, FRONTLINE and the range have no economy.

## 1. Principles

1. **Raids are the source.** Every good thing traces back to something found on a planet. Traders and the workshop
   turn found things into the things you want; they never replace the raid (5.4, 4.6).
2. **One look tells you what to keep.** A player in a raid, with a full bag, must be able to answer "do I need this?"
   from the tile alone (the NEED flag) and "for what?" from one hover (the USES list). Never from a website.
3. **The game knows where things are.** Spawn places, contract places and objective markers come from the map and loot
   data the host already uses. Nothing is written twice, so nothing goes stale.
4. **Finding is still a game.** Places you must reach are exact. Things you must find are shown as areas, so you search
   a room, not walk to a pin (3.4). Enemies are never markers (the minimap's rule).
5. **The friends-game trust model** (INVENTORY.md 15): the stash and the career live on each PC; the host checks shapes
   and trusts the rest. No server, no market between players.
6. **Every number is data:** prices, rates, stock, restock times, standing, craft times, contract rewards, marker radii.
7. **Original:** no trader, item, map or mechanic name is taken from another game. Real-world generic objects (a spring,
   a copper spool) have our own names and looks.

## 2. Items found in raids

### 2.1 Categories

Today's filters (INVENTORY.md 7) are GUNS, PARTS, MAGS, ROUNDS, MEDS, THROW, GEAR, KEYS. The economy adds one filter,
**LOOT**, with six categories under it (a second row of chips when LOOT is on):

| Category | What | Mostly for | Tile band |
|---|---|---|---|
| **MATERIALS** | Colony hardware: fasteners, springs, wire, polymer, boards, cells, propellant, putty | Crafts, barters with TANG and PELL | concrete grey |
| **SALVAGE** | Machine parts taken clean (ENEMIES.md B1), and scrap plate from broken ones | Workshop upgrades, high crafts, KEEL | safety orange |
| **RIME** | Rime glass and link hardware: shards, coil fragments, link capacitors | Halo cores, map keys, the top modules | pale lilac (`Shell`) |
| **VALUABLES** | Things the colony prized: casino chips, jewellery, medals, seed tins, gold contacts | Selling (the FACTOR) and a few barters | crane yellow |
| **KEEPSAKES** | Personal things left behind: prints, toys, crew tags, diaries | HASP's barters and contracts; a little lore each | coral |
| **RECORDS** | Data: drives, manifests, survey logs, schematics | The FACTOR, contracts; SCHEMATICS teach recipes | sea teal |

**Tags** sit under the category and are what recipes and barters can ask for: `metal`, `electrical`, `optical`,
`chemical`, `fuel`, `polymer`, `crystal`, `machine`, `paper`. A recipe can ask for "ANY 2 ELECTRICAL" instead of one
named item, and the tooltip says "COUNTS AS: ELECTRICAL". This keeps recipes forgiving and makes the tooltip, not a
wiki, the place you learn it.

**CONTRACT** items (2.5) are a seventh category that never appears in the LOOT filter's grid of found things: they show
under the contract that owns them.

### 2.2 FOUND (in raid) or not

**Recommendation: yes, a FOUND mark, and it matters for one thing only: contract hand-ins.**

- An item is **FOUND** when it comes home from a raid (extract, the link pocket's last burst, or a free run) and it was
  not in the kit you brought. The host knows which uids came in with the kit (`RaidKit`), so it marks the rest in the
  `RaidReceipt` (8.3).
- It loses the mark when it is bought, crafted, or traded. Splitting a FOUND stack keeps the mark; merging a FOUND
  stack with an unmarked one makes the merge unmarked (the screen asks first: "MERGE: LOSES FOUND").
- **HAND IN** objectives take FOUND items only. Barters, crafts, upgrades and selling take anything, at the same price.
- On the tile: a small ink diamond in the top-left corner. In the tooltip: "FOUND ON CALVE · RIMEWELL" (the body and
  map it came from, which is also lore).
- **Why only hand-ins:** it stops a player buying their way through contracts from the FACTOR, without making every
  stash decision a FOUND puzzle.

### 2.3 The new items

Sizes are cells (w × h); stacks; value is the base value in marks (4.3). "Where" names maps (CANON.md cards), POIs from
each map's MAP.md, and containers from CONTAINERS.md. A **(G)** in where means "and every map's general set" (tool
chests, e-waste cages, filing cabinets, lockers, desks). The full data is `economy/data/items.ron`.

**MATERIALS (14)**

| Item | Rarity | Size · stack | Value | Where | Role | Flavour |
|---|---|---|---|---|---|---|
| FASTENER TIN | Common | 1×1 · 5 | 40 | (G) tool chests, reefer lockers, tether kits | Most bench and press recipes; TANG barters; RACKS | Bolts, nuts and washers, sorted by a tidier robot than you. |
| SPRING SET | Common | 1×1 · 5 | 50 | (G) tool chests, weapon cases; Landfall Gas Station back office | Magazines; TANG barters | Coil springs in a paper sleeve. Magazines eat them. |
| COPPER SPOOL | Uncommon | 1×1 · 3 | 120 | e-waste cages; Landfall Substation, Container Park e-waste shed; RIMEWELL Power Plant | Shield patches, RELAY FUSE, UPLINK | Forty metres of bright copper on a plastic drum. |
| SOLDER REEL | Common | 1×1 · 3 | 60 | desks, PC cases, filing cabinets | Repair kits, boards | Smells of pine when it melts. Frames have no noses; you remember anyway. |
| POLYMER PELLETS | Common | 1×1 · 10 | 30 | Landfall Showhome (Sage, Clay) and the Worksite material yard; PLUMB LINE Pod Works | Fabricator (grips, rigs, key copies, smoke) | Printer feed. The colony printed its houses from this. |
| BATTERY PACK | Uncommon | 1×2 · 1 | 220 | Landfall Highway car boots, Gas Station; e-waste cages | Flashlights, EMP, FUEL CELL | A car's spare module. Still holds a charge, mostly. |
| CONTROL BOARD | Uncommon | 1×1 · 3 | 260 | PC cases, control rooms: Landfall Water Treatment Plant, HOLLOW SUN Control gallery, OPALINE ECR | Optics, repair kits, upgrades | Green, square, and the reason the trams still run. |
| LENS BLANK | Rare | 1×1 · 2 | 480 | HOLLOW SUN survey cases (the Spire's best); RIMEWELL Lab; OPALINE Arcade | Holo, thermal, 3× crafts | Ground glass, unpolished, wrapped in a survey map. |
| COOLANT CELL | Uncommon | 1×2 · 1 | 300 | HOLLOW SUN coolant racks (Core Hall, Turbine Hall, Galleries); reefer lockers | GROW TANK, FUEL CELL, contracts | Blue gel in a steel jacket, cold through a frame's glove. |
| PROPELLANT TUB | Uncommon | 1×1 · 3 | 150 | ammo boxes, blasting boxes (HOLLOW SUN), ship's stores drums | The PRESS (every round), frags, smoke | Grey flakes in a screw-top tub. Keep it dry. |
| PENETRATOR RODS | Rare | 1×1 · 4 | 420 | HOLLOW SUN blasting boxes; PLUMB LINE tether kits; seized cargo crates | AP II and AP III rounds | Hardened slugs cut from a drill bit. |
| HULL PUTTY | Common | 1×1 · 4 | 140 | LANTERN REEF dive lockers, the Wet Dock; OPALINE Engine Room; capsule lockers | SEALANT, REPAIR PATCH, suppressors | Two-part putty that cures under water. |
| PRINT HEAD | Epic | 1×1 · 1 | 900 | Landfall Showhome moving truck, Worksite site office; PLUMB LINE Pod Works | FABRICATOR 1 and 3 | The nozzle of a house printer, the colony's most copied tool. |
| GOLD CONTACT STRIP | Rare | 1×1 · 4 | 520 | e-waste cages, PC cases, server rooms (Landfall WTP server room) | Optics, UPLINK; sells well | A comb of gold fingers. The FACTOR weighs them. |

**SALVAGE (9)** (dropped by machines whose part was not broken; ENEMIES.md B1 "clean kills pay")

| Item | Rarity | Size · stack | Value | From | Role | Flavour |
|---|---|---|---|---|---|---|
| SCRAP PLATE | Common | 1×1 · 10 | 15 | any machine's broken part; debris strays (HULLFALL) | Casings, frags, RACKS, cheap barters | Bone-white shell, bent past saving. |
| HOUND SERVO | Uncommon | 2×1 · 1 | 350 | a HOUND's intact leg (each of four) | BENCH 3, FABRICATOR 3, KEEL | A knee that still flexes when you rock it. |
| HOUND BATTERY | Rare | 2×2 · 1 | 900 | a HOUND's intact battery hump | SHIELD CELL, LINE CELL, GROW TANK 3 | Warm. It is always warm. |
| SENSOR HEAD | Rare | 1×1 · 1 | 700 | a HOUND's or LOOKOUT's intact sensor | Thermal optic, contracts | Its lens tracks you for a second after it is cut loose. |
| SKITTER LEGS | Common | 1×1 · 6 | 60 | a SKITTER's legs | AP I rounds, PRESS | A bundle of thin alloy legs, still twitching. |
| SKITTER SPARK | Uncommon | 1×1 · 3 | 220 | a SKITTER's core, if it did not burst | EMP | A thumb-sized capacitor that bites. |
| LOOKOUT LAMP | Uncommon | 1×1 · 1 | 280 | a LOOKOUT's searchlight | Flashlight, laser | The beam that found you, now in your bag. |
| PICKET BARREL | Rare | 2×1 · 1 | 800 | a PICKET's gun, intact | Suppressors, the WARDEN barter | A turret barrel with half the turret still on it. |
| LAMPREY COIL | Rare | 1×2 · 1 | 650 | a LAMPREY eel (LANTERN REEF, the Breach) | KEEL, SHIELD PATCH | Coiled tight; it hums under water. |

**RIME (4)**

| Item | Rarity | Size · stack | Value | Where | Role | Flavour |
|---|---|---|---|---|---|---|
| RIME SHARD | Rare | 1×1 · 8 | 450 | RIMEWELL core racks (core store, Lab, Brine Hall, ice caves), specimen freezers, the CORE BARREL; HOLLOW SUN fuel casks | GROW TANK (halo cores), SHIELD PATCH, RELAY FUSE | Pale crystal that rings when a link passes near it. |
| COIL FRAGMENT | Epic | 1×2 · 1 | 2 400 | dead beam stations: HOLLOW SUN Uplink, RIMEWELL Radar Dome, OPALINE Funnel Uplink, PLUMB LINE Lamp House; boss wrecks | RECEIVER COIL, GROW TANK 2-3, UPLINK 2 | A wedge of a receiver's ring. Every station has one like it. |
| LINK CAPACITOR | Rare | 1×1 · 2 | 650 | frame caches, drop caches, Unlinked wrecks, the Listener's ark caches (HULLFALL) | SHIELD CELL, GROW TANK 3 | A frame's last-burst capacitor. Someone's didn't fire. |
| RIME SEED | Legendary | 1×1 · 1 | 6 000 | the Brine Hall's sample vault (WELL KEY), KELVIN's wreck | GROW TANK 3 (doubles a batch); the FACTOR buys it at any price | It is warm, and it should not be. |

**VALUABLES (7)**

| Item | Rarity | Size · stack | Value | Where | Role | Flavour |
|---|---|---|---|---|---|---|
| CASINO CHIPS | Common | 1×1 · 50 | 25 each | OPALINE casino cash carts, the Cage Vault, luggage | Selling; contract 12 | Opaline house chips. The colony is gone; the house still wins. |
| POCKET SLATE | Uncommon | 1×1 · 1 | 180 | (G) desks, lockers; luggage; dorms (RIMEWELL Stilts) | Selling; HASP | A colony phone, cracked, set to an alarm nobody hears. |
| OPALINE RESERVE | Uncommon | 1×2 · 1 | 400 | OPALINE Main Dining Room; LANTERN REEF the Snug bar | Selling | A bottle from the liner's own cellar. Frames can't drink it. Somebody will want it. |
| CHARTER MEDAL | Rare | 1×1 · 1 | 750 | OPALINE captain's quarters; Landfall Chapel Crossroads; PLUMB LINE Visitor Centre | HASP barters | Struck for the hundredth year of the Landfall. |
| SEED TIN | Rare | 1×1 · 3 | 900 | LANTERN REEF Archive seed drawers; HULLFALL seed vault; RIMEWELL Lab | KEEL, the FACTOR (who pays oddly well) | Sealed seeds, labelled in a careful hand. Why would a House want seeds? |
| JEWELLER'S TRAY | Epic | 2×1 · 1 | 3 200 | OPALINE Arcade jeweller (L4 safe); purser's safes | Selling; a HASP barter | Velvet slots, most of them full. |
| CAPTAIN'S CHRONOMETER | Epic | 1×1 · 1 | 2 600 | OPALINE Bridge (captain's safe); RIMEWELL the Ship's bridge | Selling; contract reward | Keeps the liner's home time, to the second, still. |

**KEEPSAKES (6)**

| Item | Rarity | Size · stack | Value | Where | Role | Flavour |
|---|---|---|---|---|---|---|
| FAMILY PRINT | Common | 1×1 · 3 | 60 | homes (Landfall Showhome, farms), cabins (OPALINE Cabin Deck), dorms | HASP; contract 4 (PLACE) | Four people on a pier, squinting into two suns. |
| CREW TAG | Common | 1×1 · 10 | 35 | crew lockers: HULLFALL the Bow, the Lifeboat; PLUMB LINE Dispatch Tower, Crew Camp; RIMEWELL Stilts dorms | HASP; contracts 9 and 11 | Name, crew, blood group. Frames don't have blood groups. |
| WIND-UP CRAB | Uncommon | 1×1 · 1 | 240 | OPALINE cabins, the Arcade; LANTERN REEF the Bubbles; Landfall Showhome | HASP | Tin and paint; it still walks sideways off the table. |
| POCKET DIARY | Uncommon | 1×1 · 1 | 160 | desks, dorms, cabins | HASP; each holds one line of lore (READ in the tooltip) | The last page is dated the night of the Hush. |
| MUSIC BOX | Rare | 1×1 · 1 | 1 400 | OPALINE Theatre; LANTERN REEF the B6 penthouse | HASP's best barters | Plays four bars of a song nobody on the ship knows. |
| SCHOOL BADGE | Uncommon | 1×1 · 4 | 90 | Landfall farms and Market Garden; PLUMB LINE Spindle; HOLLOW SUN Staff Village | HASP | "Redmesa Primary. Reach for the Line." |

**RECORDS (4)**

| Item | Rarity | Size · stack | Value | Where | Role | Flavour |
|---|---|---|---|---|---|---|
| CARGO MANIFEST | Common | 1×1 · 5 | 70 | filing cabinets; PLUMB LINE Marshalling Yards; HULLFALL holds; Landfall Container Park | The FACTOR; RECORDS barters | Paper, stamped, every line ticked. Many say BERTH 0. |
| DATA DRIVE | Uncommon | 1×1 · 1 | 380 | control rooms, server rooms; PLUMB LINE Dispatch Tower; LANTERN REEF Ventworks | The FACTOR; TANG barters | Somebody's work, unencrypted. Somebody trusted the world. |
| SURVEY LOG | Rare | 1×1 · 1 | 600 | RIMEWELL Lab, Radar Knoll; HOLLOW SUN Overlook, Comms Array | The FACTOR; contracts | Ice depths and crystal yields, in tidy columns. |
| SCHEMATIC | Epic | 1×1 · 1 | – | one per recipe that is not taught by standing: placed in data at a real spot (the Pod Works' office, the Water Treatment Plant server room, ...) | **READ** it in the stash to learn its recipe; it is used up | A printed drawing with a House mark in the corner that is not yours. |

**Count: 44 items** (14 materials, 9 salvage, 4 rime, 7 valuables, 6 keepsakes, 4 records), plus the contract items
(2.5), plus the map keys that already exist in the map docs (2.4).

### 2.4 Map keys and the economy

The map docs already have map keys that open extracts and vaults (CANON.md question 40: RELAY FUSE, FUEL CELL, LINE
CELL, Receiver Coil, CASK VAULT KEY, LISTENER KEY, DISPATCH KEY, Master Key, Citadel Key, WELL KEY, TRIM KEY). This
design recommends the small "map key" item kind (question 40's recommendation) and ties three groups to the economy:

| Kind | Keys | Economy |
|---|---|---|
| **Consumable extract keys** | RELAY FUSE (RIMEWELL X5), FUEL CELL (HULLFALL E2), LINE CELL (PLUMB LINE X4) | Found as the map docs say, **and** crafted (FABRICATOR, GROW TANK) and sold by HASP at standing 2-3. A player can plan an exit. |
| **Rare locks** | Citadel Key, Receiver Coil | Citadel Key: a HASP barter at standing 3. Receiver Coil: crafted at GROW TANK 3 from 2 COIL FRAGMENTS (6 h). |
| **Boss keys** | CASK VAULT KEY, LISTENER KEY, DISPATCH KEY, Master Key, WELL KEY, TRIM KEY | **Never** sold or crafted. They come from the boss or the map's own rule (a dry window, a console). Bosses stay the way in. |

Door keys (`loot.ron` keys: the self-storage units and the like) can be **copied** at FABRICATOR 3: the key and 2
POLYMER PELLETS make a PRINTED KEY that breaks after 3 uses (5.3).

### 2.5 Contract items (personal)

Some contracts need a thing that exists only for the player who holds the contract: "the cask tally", "TANG's test
barrel", "the count ledger". These are **contract items**:

- **Defined by the contract** (5 lines of data: name, size, icon, flavour, the spots it can be in). Not in any loot pool.
- **Personal:** the host places one per raid for each player holding the contract (and their squad, when shared, 6.6),
  at one of the objective's candidate spots, drawn from the raid seed and the player id. It is sent only to that player
  (8.2). Another player opening the same container never sees it.
- **Lost on death** unless it is in the link pocket. It is never lost for good: the next raid places a new one. Most
  are 1×1 or 1×2 so they fit the link pocket and compete with your valuables for it. A few are deliberately bigger
  (the 3×1 TEST BARREL in contract 3) so that one contract is about getting out.
- **Can't be sold, dropped for a non-holder, or taken by another player.** Dropping it in a raid leaves it on the ground
  for you and your sharing squad only.
- **Given items:** some contracts hand items over when you accept them (the FACTOR's CLAIM STAKES). They arrive in the
  stash's INCOMING strip and vanish if the contract is abandoned.

### 2.6 Where the loot engine gets them

The loot engine (`loot_boxes.ron`, DIRECTION_LOG 40) rolls a ticket's **type**, then the **rarity** top down for that
type, then the **item** in that type and rarity. The economy adds:

1. **Six new item types** (`Material`, `Salvage`, `Rime`, `Valuable`, `Keepsake`, `Record`) with their own rarity
   chances in `types`.
2. **Ticket weights** for them, in the extraction tickets only (`plain`, `good`, `secure`, `parts`, `frame`, `desk`,
   `shelf` and four new profiles: `hardware`, `valuables`, `personal`, `records`). The `br_` tickets are untouched, so
   the battle royale never drops economy items (section 7).
3. **Two optional filters on a pool entry:** `maps: [...]` (only on these maps) and `boxes: [...]` (only from these box
   types). A filtered entry that does not apply to this roll is skipped; if that empties a rarity, the rarity falls to
   the next one down, as today. So map-only items never shift any odds on other maps.
4. **Machines** get a `salvage` table per part in ENEMIES.md's data: an intact part rolls its salvage item; a broken part
   rolls SCRAP PLATE (1-3).

This is the key to the no-wiki rule: **the same filters that roll an item are what the game reads to say where it is
found** (3.3). There is no second hand-written list.

Example ticket weights (extraction; the BR's are separate):

```ron
"plain":     (types: {Weapon: 2, Ammo: 4, Magazine: 2, Meds: 3, Core: 1, Gear: 1, Attachment: 2, Throwable: 1,
                      Material: 4, Valuable: 1, Keepsake: 2, Record: 1}),
"hardware":  (types: {Material: 6, Attachment: 1, Salvage: 1}),            // tool chests, e-waste, reefer lockers
"valuables": (types: {Valuable: 4, Keepsake: 1}, raise: (rare: 0.15)),       // cash carts, safes, the jeweller
"personal":  (types: {Keepsake: 4, Valuable: 1, Meds: 1}),                  // homes, cabins, dorms, crew lockers
"records":   (types: {Record: 3, Material: 1}),                              // filing cabinets, control rooms
```

### 2.7 Boss lures (DIRECTION_LOG 58)

The user (2026-12-08): a lure item per map that makes its raid boss come, crafted or bought and "not super expensive".
It is used **at the very start of a raid** and then **guarantees the boss in the middle or late part of the raid**,
spawning where no player can see it. Without a lure, a boss is in about a third of raids (ENEMIES.md C1: 30-40 %).

**The five lures** (*new*; a GEAR item with the tag `lure`, 1 × 1, no stack, Rare band; shown under GEAR · LURES, not
under LOOT, because you bring it in rather than find it). Each is a thing from that boss's own story, so the lure says
what the boss answers to:

| Lure | Map | Boss | What it is | Buy | Craft (one per craft) |
|---|---|---|---|---|---|
| **DRILL WORK ORDER** | RIMEWELL | KELVIN | A punched maintenance card. You post it at the drop; the drill walker comes to do the job. | TANG II · 650 mk | FABRICATOR 1 · CONTROL BOARD + 2 POLYMER PELLETS · 20 min |
| **SPECIAL TIMETABLE** | PLUMB LINE | THE DISPATCHER | An extra service slip in the Line's format. It schedules one more boarding, and the Dispatcher keeps every timetable. | TANG II · 700 mk | FABRICATOR 1 · CARGO MANIFEST + SOLDER REEL · 20 min |
| **HOUSE DISTRESS BEACON** | HULLFALL | THE CASTAWAY | A House-band distress call. The Castaway is a stored House frame: it comes to see who else is left. | HASP II · 700 mk | FABRICATOR 1 · BATTERY PACK + COPPER SPOOL · 30 min |
| **MARINE SIGNAL FLARE** | OPALINE | THE COMMODORE | A red deck flare. Fired off the side, it tells the ship there are passengers to see to. | HASP I · 600 mk | PRESS 1 · PROPELLANT TUB + 2 SCRAP PLATE · 15 min |
| **CURFEW WRIT** | CHARTER CROSS (`charter_cross`) | THE BAILIFF | A writ in your own name for breaking the curfew. The Bailiff serves its writs in person. | THE FACTOR II · 800 mk | FABRICATOR 1 · DATA DRIVE + POCKET SLATE · 30 min |

- **Not super expensive:** 600-800 mk is about one good raid's loose loot, and well under what a boss's signature loot
  sells for. The crafts take common-to-uncommon inputs. Stock: 3 per restock at the trader (`traders.ron`).
- **Other bosses:** KILN and UNDERTOW are always there (asleep) and THE STEVEDORE and THE ROADCREW are on maps outside
  this list; they can get a lure later with the same data (question 24).
- **Not for missions:** campaign missions set their own bosses; a lure there shows "NO RAID BOSS HERE" and can't be used.
  No economy items in the BR, TDM, FFA or FRONTLINE (section 7), so no lures there either.

**Using it.**

- **When:** in the **first 60 s after your own deploy**, and only while the raid clock is in its **first 5 minutes**
  (so a late joiner can't call a boss into a raid that is nearly over). After that the lure greys out ("TOO LATE TO
  CALL") and is an ordinary item: it can go home, or be lost on death.
- **Where:** anywhere on its map. From the inventory or a quick-use ring: hold **F** for 2 s (post the card, fire the
  flare, key the beacon). It is used up.
- **What you see:** a short toast for you only: "SIGNAL SENT · SOMETHING WILL ANSWER". The act itself is in the world
  (a flare is a flare: anyone who looks up sees it; the others are quiet). No HUD message to anyone else, no boss
  marker ever (the minimap's rule: no enemy is ever a marker).
- **The deploy screen:** the loadout's DEPLOY step shows the map's lure if it is in your kit, with **CALL AT DEPLOY**
  (a toggle): the lure is used the moment your frame lands. This is the easy path and the default when you carry one.

**How the host rolls the late spawn** (`vetf_sim::director`, ENEMIES.md C10's raid roll):

1. **Raid start (as today):** the director rolls the boss with its C1 chance (seeded by the raid). If it is in, it
   spawns at raid start as now.
2. **A lure is used (host-checked):** the item is in that player's inventory, this is its map, and both windows are
   open. The host removes the item and sets `lure_called` in the director (never sent to clients).
   - If the boss is already in the raid, nothing more happens: it is already guaranteed. The lure is still used up and
     the toast is the same, so a lure never tells you whether the boss was there.
   - Two or more lures in one raid still bring **one** boss; every lure is used up.
3. **The time:** the host draws the arrival time **T** once, seeded by the raid seed and the first lure's tick, uniformly
   between **40 % and 75 % of the raid's length** (`spawn_window: (0.40, 0.75)`): in a 30-minute raid, between 12:00 and
   22:30. That leaves time to find it, fight it and still extract.
4. **The place, at T:** the boss's own spawn points (its `Boss` zone, ENEMIES.md C10), filtered like reinforcements: no
   frame within **120 m** (`lure_min_player_m`, double the reinforce rule's 60) and in no frame's sight (the same line-of-
   sight test). The host takes the best-weighted point that passes. If none passes, it tries again every 10 s for up to
   120 s; then it uses the boss's **hidden entry** (each boss gets one in its map data: KELVIN the shaft lift under the
   Drill, THE DISPATCHER a car on the next boarding, THE CASTAWAY the relay's rack, THE COMMODORE the crew deck's
   bulkhead, THE BAILIFF the Watch house's garage), which is out of sight by design and plays the map's own arrival
   tell (the lift's klaxon, the boarding bell).
5. **Then it is a normal boss:** its guards come with it, it never despawns while alive (C10), and it starts its own
   behaviour where it is (THE DISPATCHER at the next boarding, KELVIN on its drill round, THE COMMODORE at the power
   switch). Its loot is the same as a start-of-raid boss's.

**Data** (`game/assets/data/economy/lures.ron`, sketch in `economy/data/lures.ron`): per lure the item, the map, the
boss, the windows (`use_after_deploy_s: 60`, `raid_open_s: 300`), `spawn_window`, `lure_min_player_m`, `retry_s: 10`,
`give_up_s: 120`, and the hidden entry's id. **Tests** (vetf_sim): the draw is inside the window for every seed; a lure
outside its windows is refused; two lures give one boss; a boss already in leaves the roll unchanged; the place picker
never returns a point within 120 m or in sight of a frame.

## 3. No wiki: the tooltip, the NEED flag and "found in"

### 3.1 The item tooltip shows every use

Mockup `png/02_item_uses.png`. Hovering any item (stash, raid container, bag, trader) shows the tooltip of the ink-and-cel
kit, with these blocks, each hidden when empty:

1. **The band:** name, rarity chip, category and tags ("MATERIAL · COUNTS AS: FUEL, CHEMICAL"), FOUND mark and where it
   was found.
2. **NEEDED** (crane yellow, only when something you have taken on wants it): "NEED 3 MORE" and the sum of what you
   have: "YOU HAVE 1 · FOUND 1".
3. **USES**, one line each, grouped, the active ones first:
   - **CONTRACTS** (active): "FACTOR · CASK COUNT · hand in 2 (FOUND) · 1 / 2". Contracts not yet taken that want it
     show dimmed, with their giver and standing ("TANG II").
   - **WORKSHOP**: module upgrades: "GROW TANK 1 · 2 · you have 1".
   - **CRAFTS**: "GROW TANK · FUEL CELL ← this + BATTERY PACK · 1 h". Recipes you have not learned show their source
     ("SCHEMATIC, PLUMB LINE" or "TANG III").
   - **BARTERS**: "TANG II · DM-4 HERON ← 2 HOUND SERVO + SENSOR HEAD + 3 SPRING SET".
   - Long lists collapse to the first five with "+4 MORE · ALT".
4. **SELL:** the best price today and who pays it: "FACTOR 180 mk · PELL 90 mk".
5. **FOUND IN** (computed, 3.3): "HOLLOW SUN: coolant racks (Core Hall, Turbine Hall, Galleries) · reefer lockers ·
   SOLD BY: none · CRAFTED: no".
6. Flavour, in italics, last.

**ALT** on a hovered item opens the full **USES** panel (a side card with every line and a map thumbnail of FOUND IN).
**Right-click → TRACK** pins the item, so it gets a NEED flag even when no contract wants it (a WANT, 3.2).

### 3.2 NEED and WANT flags

- **NEED** (a crane-yellow corner flag with a count, "NEED 2"): the item is wanted by an **active contract** or by the
  **next level of a module you have marked** (the workshop's TRACK UPGRADE, one per module).
- **WANT** (an outlined flag): an item you tracked yourself, or an input of a barter or recipe you starred.
- The flags show on tiles in the stash, your bags, **raid containers** (as soon as the search sweep reveals the item),
  wrecks and the ground's NEARBY list. A container's header counts them: "REEFER LOCKER · 2 NEEDED".
- **Counts are live:** a stack of 3 FASTENER TINs when you need 4 shows "NEED 1 MORE" on the tile you hover, and the
  flag drops away once the count is met.
- **FOUND matters:** for a hand-in, an unmarked stack shows "NEED · FOUND ONLY" until a FOUND one is picked up.
- **Settings > HUD & ACCESSIBILITY > NEED FLAGS:** CONTRACTS AND UPGRADES (default) · ALSO TRACKED · OFF.

### 3.3 "Found in" and "likely here", computed

`vetf_sim::economy::where_found(item)` reads the loot data: every pool entry that can give the item (its type, rarity,
`maps` and `boxes` filters), every box type whose tickets can reach that entry, and every map's loot spots that use
those box types. Each spot belongs to a **place** (the map's `places.ron` zone it stands in, 6.1). The result, per map:
the places, the containers, and a weight (expected count per raid). Machines add their salvage. Traders and recipes add
"SOLD BY" and "CRAFTED AT".

- The tooltip lists the top places by weight ("most often: Core Hall").
- The big map's **LIKELY HERE** layer (3.4) draws the top three places for an item a COLLECT objective wants.
- A data test fails if any economy item is wanted by a contract, recipe or barter but can be found nowhere on a map that
  exists (no dead ends).

### 3.4 Markers: exact, area, likely

Mockups `png/05_big_map.png`, `png/06_hud.png`. Contract markers use the minimap's objective hook (`MinimapObjectives`,
`minimap/markers.rs`) and the HUD's world pins (`hud_pieces/pins.rs`), which draw only what the snapshot holds: **no
enemy is ever marked**.

| Objective kind | AREA setting | EXACT setting (default, DL 59) | Done |
|---|---|---|---|
| **VISIT, USE, PLACE** | Exact: a diamond on the spot, with a world pin and distance | the same | greyed diamond with a tick |
| **FIND** (a contract item at one of n candidate spots) | An **area ring** that covers the candidates (the place's zone from `places.ron`, or the smallest circle round the candidates plus a margin, `area_margin_m`, 12). The ring never centres on the item. | The same ring, plus a small pip on each **candidate** container when you are within `pip_reveal_m` (35 m). A searched candidate that was empty greys out. It still doesn't say which one. | the ring greys |
| **COLLECT** (any found item of a kind) | **LIKELY HERE**: the top three places from 3.3 as hatched areas, labelled with the item | the same, plus pips on the matching containers within `pip_reveal_m` | (no area: the count finishes it) |
| **KILL, SURVIVE** | The **zone** where it counts, as a dashed ring or box (its edge is the rule: a kill outside doesn't count). Never where the enemies are. | the same | greyed zone |
| **EXTRACT WITH** | The extracts that qualify get a crane ring on the extract icon | the same | |
| **HAND IN** | No marker (it is done at the trader); the tracker reads "HAND IN AT TANG" | | |
| An objective on **another map** | Not shown on this map. The tracker shows "NOT ON THIS MAP" in grey. | | |

- **The setting:** Settings > HUD & ACCESSIBILITY > CONTRACT MARKERS: AREA · EXACT, **EXACT by default** (DL 59). The
  host can cap it for the match
  (lobby: CONTRACT MARKERS: PLAYERS CHOOSE · AREA ONLY). The cap is in the host's match settings, like the exact-ammo
  setting (DL 18).
- **Timed and conditional places** say so on the marker: the Cask Vault ring reads "OPEN IN THE DRY WINDOW" and its pin
  shows the vent clock; the Breach (contract 13) shows all three possible sites as dim areas until it happens, then the
  live one lights up.
- **Colours:** contract markers are **crane yellow** diamonds and rings (the call-to-action colour); campaign objectives
  keep their own; extracts stay green; done is `--ink-4` grey with a tick.
- **The full map** (M) lists the pinned contracts in its legend, with a toggle per contract (eye) and a toggle for the
  LIKELY HERE layer.

### 3.5 Contract text: where, in the game's own words

Every objective has a `where` line written for the player, naming places that are labelled on the big map:

- "In HOLLOW SUN, in the Cask Vault under the Core Hall. The vault opens on its own in the dry window after a vent
  (about 10 to 100 seconds after the steam stops), or with a CASK VAULT KEY."
- "On RIMEWELL's shelf, between the Cat Barn and the Power Plant. Plough dogs patrol the Traverse Road."

The rules for writing them (and a data test that checks names):
- Every place named must be a `places.ron` place of that map (the test fails on an unknown name), so it is on the map.
- Never "look it up", never a coordinate, never a direction that needs knowing the map ("go north from the spawn").
- If a place opens on a timer or needs a key, the line says how (the map's own rule, not a guess).
- The giver's voice goes in the **brief**, not the objective lines. The objective lines stay plain.

## 4. Traders and barter

### 4.1 The traders

All five are from or fit the canon (CANON.md 6, the lore bible 5). They talk over the line from orbit or from the
planet's open bands; none of them has a body the player meets. Mockup `png/03_trader.png`.

| Trader | Who | Sells | Buys (rate) | Wants (barter) | Contracts |
|---|---|---|---|---|---|
| **PELL** · the ship's stores | The _Small Hours_' ship mind, your quartermaster (lore bible 9). Warm, dry. Always open. | Basic kit for marks with no stock limit: Wren and Hornet, their magazines, STD rounds, SEALANT, REPAIR PATCH, smoke, the SATCHEL and SLING RIG | Anything, at a **reclaim** floor: 30 % ("I'll melt it down for the hull") | none | The introduction (1, 2) and the workshop's (8). A daily SHIP'S ERRAND (6.5). |
| **TANG** · _Spark Gap_ | *New:* a Claimant shard of **House Ferrule**, a smith House that makes and mends; its tug is in a nearby orbit. Terse, precise, hates waste. | Guns, parts, magazines, ammo up to AP III, by standing | Guns, parts, mags, rounds, MATERIALS, SALVAGE: 50 % | MATERIALS and SALVAGE | Gun and machine work: test, recover, salvage clean (3, 5, 7, 14) |
| **HASP** · the open band | *New:* an **Unlinked** splinter that never turned: it lost its House and its name and keeps a stall in a reefer box on Lisle Port, talking on the port's open band. Chatty, forgetful, kind. It collects what people left behind, "to remember what they were like". | Keys and map keys (2.4), rigs, backpacks, throwables | KEEPSAKES 70 %, VALUABLES 55 %, the rest 40 % | KEEPSAKES and VALUABLES | Places and people: visit, place, bring back (4, 9, 11, 13) |
| **THE FACTOR** · _Quittance_ | *New:* **House Tallage**'s buyer, on a tender that came long before the _Tithe_ (CAMPAIGN.md: Tallage collects what is owed). Courteous, unmoving, speaks of terms. | HALO CORES, SHIELD CELLS, REPAIR KITS, AP II rounds: dear | **Everything**: 60 %; VALUABLES and RECORDS 75 % | RECORDS, RIME, SEED TINS | Collections: inventories, claims, ledgers (6, 10, 12). It finds you after your third contract. |
| **KEEL** · Lantern Reef (unlocked) | CAIRN's hand at Lantern Reef (CANON.md 6). Polite, municipal. Unlocked by contract 13 (or the campaign's 6-2). It wants its machines' parts back to repair its Caretakers, which is the joke and the twist. | REPAIR KITS, SHIELD PATCHES, SEED TINS, RIME SHARDS, the HAULER | SALVAGE 80 % (the best price), the rest it refuses | SALVAGE | Later: repair jobs at Lantern Reef |

The voices: PELL's glyph is the ship's mark, TANG's a ferrule ring, HASP's a hasp and staple, THE FACTOR's Tallage's seal,
KEEL's a keel with a wave. Text with glyph sounds first, as the campaign's radio (CAMPAIGN.md 6.7).

### 4.2 Standing

Each trader but PELL has a **standing** of I to IV (`traders.ron` `standing`), shown as four pips under its name.

| Standing | Needs | Opens |
|---|---|---|
| I · NEW | the introduction (PELL's contract 2 introduces TANG and HASP; THE FACTOR after any three contracts) | the trader's level-I offers and first contract |
| II · KNOWN | 300 standing points | more offers, AP I, map keys at HASP |
| III · TRUSTED | 900 | the strong barters, the third contract tier |
| IV · INNER | 2 000, and the trader's last contract | the trader's best barters |

- **Points come from contracts** (100-400 each). Trading adds **1 point per 500 mk** of business, capped at 40 points a
  restock per trader, so trading helps but doesn't replace contracts.
- **Points never fall below a level once reached.** Abandoning a contract costs 25 points (never below the level's
  floor). There are no rival penalties (selling to the FACTOR doesn't anger HASP) in this version: question 12.
- **PELL has no standing:** it is your own ship. Its stock grows with the workshop instead (FABRICATOR level).

### 4.3 Money: MARKS

**Recommendation: one currency, MARKS (mk), plus barter.**

- **What it is:** a balance in the _Small Hours_' ledger, the House's unit for settling debts between ships. In the lore
  it is a promise, not a thing, so it doesn't beam up or down.
- **Not an item:** marks never take stash space, are never carried into a raid, and are never lost on death. Raids earn
  marks by bringing items home to sell. (Physical money would add raid risk but also a looting duplicate of
  VALUABLES; VALUABLES already play that role.)
- **The one in-raid use:** Landfall Valley's **X3 Sluice Boat** (its LAYOUT.md question 6, "currency and price") is paid
  from the ledger at the call post: **400 mk** (data). The ledger is debited by the host's receipt, so a death after
  paying still pays. This is the economy's answer to that open question.
- **Values:** every item in the game has a base `value` (`economy/data/items.ron` for the new items; a `values` table for
  guns, parts, rounds, meds, cores, gear). A buy price is value × the offer's markup (1.0 to 1.4); a sell price is
  value × the trader's rate (4.1), and falls with **drift** (4.5).
- **Barter** is an offer whose price is items (and sometimes marks too). The strongest items (Epic and up, AP III, the
  thermal optic, the Warden) are **barter only**, so the found item is always the key.

Why not barter only: a pure barter economy needs a wiki more than anything else (what does TANG want for X?). Marks
give every item a simple floor ("sell it") and every player a way to rebuild after a bad night. The alternative is
question 1.

### 4.4 The trader screen

Mockup `png/03_trader.png`. Reached from the main menu's INVENTORY (a TRADERS tab beside INVENTORY · PRESETS · FRAME),
the ESC console out of a raid, and the lobby (before READY). Never in a raid.

- **Left:** the traders as a column of cards (glyph, name, standing pips, "RESTOCK 0:41", a dot when it has a contract
  ready to hand in).
- **Middle:** the trader's tabs **BUY · BARTER · SELL · CONTRACTS**.
  - **BUY / BARTER:** offers as cards (the item tile, its price in marks or its items, the stock left this restock,
    the standing it needs). An offer you can't take yet shows why ("TANG III", "SOLD OUT · 0:41", "NEED 1 SENSOR HEAD").
    Barter inputs are tiles with **have / need** counts, each linked to its tooltip.
    Clicking an offer whose inputs you have shows the exact stash items it will take (FOUND ones last, so contract items
    are spared) and **TRADE**.
  - **SELL:** drag from the stash (right column) onto the SELL tray, or SHIFT+click; the tray shows each item's price and
    drift, and the total. **SELL** commits. Items with a NEED flag ask first ("CONTRACT ITEM: SELL ANYWAY?").
  - **CONTRACTS:** the trader's available, active and done contracts (section 6).
- **Right:** your stash, with the LOOT filter on.
- **BUY BACK:** for the rest of the restock, what you sold to this trader is listed at the price you got (undo a
  mistake); then it is gone.

### 4.5 What keeps the economy from breaking

| Lever | Rule | Data |
|---|---|---|
| **Stock per restock** | Each offer has a stock (1-10, by offer). PELL's basics are unlimited. | `offers[].stock` |
| **Restock clock** | Every trader restocks every **60 minutes of real time** (the PC clock, like the stash's trust). | `restock_min` |
| **Drift** | Selling the same item to the same trader in one restock lowers its price 8 % a unit, down to 50 % of the start; it recovers at restock. One player can't farm-sell a stack of the same thing at full price. | `drift_per_unit`, `drift_floor` |
| **Barters consume** | Every barter and craft destroys its inputs: found items leave the world. | – |
| **Sinks** | Workshop upgrades (marks plus items: about 60 000 mk across all modules), the X3 Sluice Boat, buying kit, buy-backs. Optional later: a PELL "rush" for crafts (question 13). | `workshop.ron`, `economy.ron` |
| **Faucets** | Selling (rates under value), contract rewards, PELL's reclaim floor. | |
| **Caps** | The stash's cells (INVENTORY.md 8) limit hoarding; contract slots (5); one craft running per module. | |
| **No player market** | Players give each other things only by dropping them in a raid (question 16). | |
| **Data checks** | A test fails if any offer sells an item for less than a trader buys it (no loop), or if a barter chain turns an item into more of itself. A balance test (`economy_flow`) simulates 200 raids with the loot odds and prints marks in and out per raid and the hours to each workshop level, for tuning. | `cargo test -p vetf_sim economy_` |

The target feel, for tuning: an average raid that extracts brings home 4 000-7 000 mk of sellable things; a standard
kit (a Mako with parts, four magazines, rounds, meds, a T2 halo) costs about 5 000 mk from traders; a death costs the
kit. Crafting a magazine saves about half its price; growing a halo core saves about a third, slowly.

### 4.6 Example offers

Full lists: `economy/data/traders.ron`.

| Trader | Standing | Offer | Price | Stock |
|---|---|---|---|---|
| PELL | – | FP-57 WREN | 450 mk | ∞ |
| PELL | – | 9 mm STD × 50 | 120 mk | ∞ |
| PELL | – | REPAIR PATCH | 220 mk | ∞ |
| TANG | I | AR-7 MAKO | 2 900 mk | 2 |
| TANG | I | MAG 30 | 260 mk | 6 |
| TANG | II | 5.56 AP I × 60 | 540 mk | 4 |
| TANG | II | DM-4 HERON | 2 HOUND SERVO + 1 SENSOR HEAD + 3 SPRING SET | 1 |
| TANG | III | 3× OPTIC | 1 LENS BLANK + 1 CONTROL BOARD + 1 GOLD CONTACT STRIP | 1 |
| TANG | III | SUPPRESSOR 5.56 | 1 PICKET BARREL + 2 FASTENER TIN + 600 mk | 1 |
| TANG | IV | VK-50 WARDEN | 1 PICKET BARREL + 2 SENSOR HEAD + 1 COIL FRAGMENT | 1 |
| TANG | IV | THERMAL OPTIC | 2 SENSOR HEAD + 1 LENS BLANK + 1 HOUND BATTERY | 1 |
| HASP | I | DAYPACK | 3 FAMILY PRINT + 1 WIND-UP CRAB | 2 |
| HASP | II | RELAY FUSE | 2 CREW TAG + 1 POCKET SLATE | 2 |
| HASP | II | FUEL CELL | 1 BATTERY PACK + 3 CREW TAG | 2 |
| HASP | III | CITADEL KEY | 1 MUSIC BOX + 1 CHARTER MEDAL | 1 |
| HASP | III | FIELD PACK | 4 POCKET DIARY + 2 SCHOOL BADGE + 800 mk | 1 |
| THE FACTOR | I | HALO CORE | 950 mk | 4 |
| THE FACTOR | II | SHIELD CELL | 1 500 mk | 2 |
| THE FACTOR | III | 4 HALO CORES | 1 SEED TIN + 1 DATA DRIVE | 1 |
| THE FACTOR | IV | HAULER | 1 RIME SEED | 1 |
| KEEL | I | 2 HALO CORES | 2 HOUND SERVO | 3 |
| KEEL | II | REPAIR KIT | 1 LAMPREY COIL | 3 |

## 5. The workshop (crafting)

### 5.1 Where it happens

On the **_Small Hours_**, in its workshop (DL 22's "room kept for the hideout later: workbench, farms"; the lore's frame
constructor and uplink antenna). While the 3D ship hub is on hold (DL 27) the workshop is a 2D screen, **WORKSHOP**, a tab
next to TRADERS. If the hub comes back, each module is a station you walk to, with the same screen (DL 23's "one console
UI with two ways in"). Mockup `png/04_workshop.png`.

### 5.2 Modules

Each module has levels; building or upgrading one costs found items and marks and takes ship time. A module's level
unlocks its recipes. One craft runs per module at a time, with a queue of 3.

| Module | What it makes | Lv 1 | Lv 2 | Lv 3 |
|---|---|---|---|---|
| **REPAIR BAY** | Heals | built at the start: SEALANT, REPAIR PATCH | 2 HULL PUTTY + 1 CONTROL BOARD + 1 200 mk: SHIELD PATCH, REPAIR KIT | 1 HOUND BATTERY + 2 COOLANT CELL + 4 000 mk: SHIELD CELL |
| **BENCH** | Gun parts and magazines | contract 2 builds it: MAG 30, GRIP T1, pistol mags | 6 FASTENER TIN + 2 CONTROL BOARD + 1 500 mk: compensators, flashlight, laser | 2 HOUND SERVO + 1 LENS BLANK + 1 PRINT HEAD + 5 000 mk: HOLO, SUPPRESSOR 5.56, stocks T3 |
| **PRESS** | Rounds | 4 SCRAP PLATE + 2 FASTENER TIN + 600 mk: STD rounds | 4 SKITTER LEGS + 2 PROPELLANT TUB + 2 500 mk: AP I | 2 PENETRATOR RODS + 1 PICKET BARREL + 6 000 mk: AP II, AP III, SLUG |
| **GROW TANK** | Halo cores and rime work | contract 8's SCHEMATIC + 2 COOLANT CELL + 2 RIME SHARD + 2 000 mk: HALO CORE from shards, RELAY FUSE | 1 COIL FRAGMENT + 4 COPPER SPOOL + 6 000 mk: faster cores | 1 COIL FRAGMENT + 1 LINK CAPACITOR + 2 SENSOR HEAD + 12 000 mk: RECEIVER COIL; a RIME SEED doubles a batch |
| **FABRICATOR** | Printing: gear, throwables, map cells | 1 PRINT HEAD + 10 POLYMER + 1 500 mk: smoke, grips | 2 CONTROL BOARD + 2 BATTERY PACK + 4 000 mk: frags, EMP, FUEL CELL, LINE CELL; PELL stocks the DAYPACK | 1 PRINT HEAD + 2 HOUND SERVO + 9 000 mk: PATROL RIG, FIELD PACK, PRINTED KEY |
| **RACKS** | Stash space | 10 FASTENER TIN + 10 SCRAP PLATE + 1 000 mk: +10 rows | 4 HOUND SERVO + 3 000 mk: +10 rows | – |
| **UPLINK** | Contract slots (the antenna) | 3 COPPER SPOOL + 2 CONTROL BOARD + 2 000 mk: 5 → 6 slots | 1 COIL FRAGMENT + 2 GOLD CONTACT STRIP + 7 000 mk: 7 slots, a second daily errand | – |

- **RACKS and the decided stash growth:** INVENTORY.md 8 grows the stash every 10 extracts up to 10 × 80 (decided,
  DL 30). RACKS add on top of that, up to 10 × 100. Nothing decided is taken away (question 14).
- **The link pocket is not a module.** Its size comes from extracts (decided, DL 30) and the campaign's chapter ends.
- **TRACK UPGRADE** on a module's next level marks its inputs with NEED flags (3.2).
- **Frame constructor** (LORE): the salvage from free runs (INVENTORY.md 10) goes there later, for frames and
  cosmetics. Not designed here; the module's slot is kept on the screen as "LATER".

### 5.3 Recipes (examples)

Full list: `economy/data/workshop.ron`. Times are ship time.

| Module | Lv | Makes | From | Time |
|---|---|---|---|---|
| REPAIR BAY | 1 | SEALANT × 4 | 1 HULL PUTTY | 10 min |
| REPAIR BAY | 1 | REPAIR PATCH × 2 | 1 HULL PUTTY + 1 FASTENER TIN | 20 min |
| REPAIR BAY | 2 | SHIELD PATCH × 2 | 1 RIME SHARD + 1 COPPER SPOOL | 40 min |
| REPAIR BAY | 2 | REPAIR KIT | 2 REPAIR PATCH + 1 CONTROL BOARD + 1 SOLDER REEL | 1 h |
| REPAIR BAY | 3 | SHIELD CELL | 1 HOUND BATTERY + 1 LINK CAPACITOR | 2 h |
| BENCH | 1 | MAG 30 | 2 SPRING SET + 2 POLYMER PELLETS | 20 min |
| BENCH | 1 | GRIP T1 | 2 POLYMER PELLETS + 1 FASTENER TIN | 15 min |
| BENCH | 2 | COMPENSATOR 5.56 T1 | 3 SCRAP PLATE + 1 FASTENER TIN | 30 min |
| BENCH | 2 | FLASHLIGHT | 1 LOOKOUT LAMP + 1 BATTERY PACK | 25 min |
| BENCH | 3 | HOLO SIGHT | 1 LENS BLANK + ANY 1 ELECTRICAL | 1 h 30 |
| BENCH | 3 | SUPPRESSOR 5.56 | 1 PICKET BARREL + 2 FASTENER TIN + 1 HULL PUTTY | 2 h |
| PRESS | 1 | 5.56 STD × 60 | 1 PROPELLANT TUB + 4 SCRAP PLATE | 20 min |
| PRESS | 2 | 5.56 AP I × 40 | 1 PROPELLANT TUB + 2 SKITTER LEGS | 40 min |
| PRESS | 3 | 5.56 AP II × 40 | 1 PROPELLANT TUB + 1 PENETRATOR RODS | 1 h |
| GROW TANK | 1 | HALO CORE | 3 RIME SHARD | 3 h |
| GROW TANK | 1 | RELAY FUSE | 1 COPPER SPOOL + 1 RIME SHARD + 1 FASTENER TIN | 45 min |
| GROW TANK | 2 | HALO CORE × 2 | 4 RIME SHARD + 1 COOLANT CELL | 3 h |
| GROW TANK | 3 | RECEIVER COIL | 2 COIL FRAGMENT + 4 RIME SHARD | 6 h |
| FABRICATOR | 1 | SMOKE × 2 | 2 POLYMER PELLETS + 1 PROPELLANT TUB | 20 min |
| FABRICATOR | 2 | EMP | 2 SKITTER SPARK + 1 BATTERY PACK | 45 min |
| FABRICATOR | 2 | FUEL CELL | 1 BATTERY PACK + 1 COOLANT CELL | 1 h |
| FABRICATOR | 2 | LINE CELL | 1 HOUND BATTERY + 1 COPPER SPOOL | 1 h |
| FABRICATOR | 3 | PATROL RIG | 8 POLYMER PELLETS + 2 FASTENER TIN + 1 HOUND SERVO | 2 h |
| FABRICATOR | 3 | PRINTED KEY (3 uses) | a door key (not a map or boss key) + 2 POLYMER PELLETS; the key comes back | 30 min |

- **How a recipe is learned:** by the module's level (most), a trader's standing ("TANG III teaches the
  SUPPRESSOR"), or a **SCHEMATIC** found in a raid (READ it in the stash: it is used up and the recipe is learned).
  The tooltip and the recipe card always say which.
- **Crafting runs on ship time:** the PC clock, while you raid, play other modes or are away. The screen shows "READY
  IN 1:12". Done crafts wait in the module's output tray, then go to the stash (or INCOMING).
- **Crafted items are not FOUND.**

### 5.4 What crafting must not do

1. **Make raids pointless.** Every recipe above Common has at least one input **no trader sells** (data test). There is no
   recipe chain from marks alone to anything better than PELL's basics.
2. **Top the loot table.** Nothing crafted is Legendary. The best crafts (SHIELD CELL, RECEIVER COIL, AP III) are Epic and
   slow, and their inputs come from machines, bosses' maps and RIMEWELL.
3. **Be the fastest way.** Ship time makes a craft a plan for tomorrow's raid, not a tap. A good raid finds more than a
   night of crafting makes. The `economy_flow` test checks that crafting a halo core never costs less (in found-item
   value) than about two-thirds of buying it.
4. **Feed contracts.** Crafted items can't be handed in (not FOUND).
5. **Touch the decided numbers.** No crafted link pocket, no stash past 10 × 100, no armour tiers outside the halo cores
   (DL 41).

## 6. Contracts

### 6.1 Structure

A contract is data (`economy/data/contracts.ron`):

| Field | What |
|---|---|
| `id`, `giver`, `title` | `"tang_cold_hands"`, TANG, "COLD HANDS" |
| `brief` | The giver's lines (two or three), in their voice. |
| `needs` | Prerequisites: other contracts done, a trader standing, a map that exists in the PLAY list (`needs_map`), the campaign flag for KEEL. |
| `maps` | The maps it happens on (one, several, or ANY for hand-ins and collects). The CONTRACTS tab shows them as chips. |
| `objectives` | In order or in any order (`ordered: true/false`). Each: a kind (6.2), its `where` text (3.5), a place or zone id from the map's `places.ron`, its marker (3.4), counts, conditions. Some are `optional` (a bonus). |
| `items` | Its contract items (2.5) and given items. |
| `rewards` | Marks, items (into INCOMING), standing points, recipes learned, offers opened, a trader unlocked. |
| `flags` | `own_frame` (free runs don't count), `repeatable`, `share` (squad sharing allowed, default true). |

**A map's places** (`game/assets/maps/<map>/places.ron`, *new*, written by the map's builders and the LOOT BUILDER):

```ron
// RIMEWELL: the names the big map labels, as zones; and the points objectives point at.
(
    map_id: "rimewell",
    places: {
        "stilts_lab":   (name: "THE LAB", area: "THE STILTS", zone: Box((540.0, 520.0), (600.0, 560.0))),
        "brine_hall":   (name: "THE BRINE HALL", area: "THE DRILL", zone: Circle((590.0, 430.0), 30.0), below: true),
        "cat_barn":     (name: "CAT BARN", zone: Box((690.0, 330.0), (740.0, 380.0))),
        "shelf_east":   (name: "THE SHELF", zone: Poly([(420,260),(760,260),(760,400),(420,400)])),
    },
    points: {
        "brine_well_rail": (place: "brine_hall", at: (590.0, 432.0, -18.0)),
        "drill_console":   (place: "the_drill", at: (556.0, 452.0, 14.0), interact: "core_pull"),
    },
)
```

The big map's place names, the minimap's POIs, the contracts' places and the tooltip's "found in" all read this one file.
A loot spot's place is the zone it stands in (no new field on spots).

### 6.2 Objective kinds: one engine with the campaign

`CAMPAIGN.md` 6.3 already has a catalogue (REACH, HOLD, INTERACT, CARRY, RETRIEVE, KILL, SURVIVE, ...). **Contracts use
the same engine**, moved into its own module, `vetf_sim::objectives`, that both own:

- **The campaign** owns a **mission**: one shared state for the squad, stages, triggers and actions (CAMPAIGN.md 6.4).
- **A contract** is owned by **one player**: its objectives are per player, persist across raids (in the career save),
  have no triggers or actions, and are judged by the host only while that player is in a raid.

Both feed the same `ObjectiveView` (a line, a state, a count or meter, a place, a marker) to the HUD tracker, the
minimap's `MinimapObjectives` and the world pins. So there is one tracker, one marker style, one set of step functions.

| Contract objective | Campaign kind it reuses | Done when (host) | Survives death? |
|---|---|---|---|
| **VISIT** | REACH | the player is inside the zone (and `for_s` seconds, if set) | yes |
| **USE** | INTERACT | the player completes the map's interactable (the BLACK START hold, the core pull, the dispatch console); the interactable keeps its own rules | yes |
| **PLACE** *new kind* | CARRY's sibling | the player holds F at the point with the item in their inventory (a contract item, or a FOUND item of a kind, which is used up); `hold_s` | yes |
| **FIND** | RETRIEVE | the player picks up the contract item (it is placed at one candidate spot) | no: the item is lost; a new one is placed next raid |
| **COLLECT** *new kind* | – | counted at extract: FOUND items of a kind or tag carried out (they stay yours) | no (counts at extract) |
| **EXTRACT WITH** *new kind* | DEFEND STATION's end | the player extracts from the map (at a named extract, if set) carrying the item(s) | no |
| **KILL** | KILL | machines or Unlinked with a tag die from the player's damage inside the zone (with a condition, if set: a weapon class, a part left intact) | yes |
| **SURVIVE** | HOLD / SURVIVE | the player stays alive inside the zone for `s` seconds (in total, or in one go), or survives a map event (the Breach's wave) | yes |
| **HAND IN** *new kind* | – | out of a raid, at the trader: n FOUND items given up | – |

**Survives death?** In the lore the last burst carries the mind; **what you did comes home with it**, what you carried
doesn't (except the link pocket). So places reached, things used and placed, kills and holds count even if the frame
dies after; anything that needs an item out counts only on extract.

**Never players.** KILL objectives target machines and the Unlinked (ENEMIES.md tags), never human or bot players
(question 8). The extraction PvP stays a choice, not a chore.

### 6.3 The rules around contracts

- **Taking one:** at the trader's CONTRACTS tab or in the inventory's CONTRACTS tab (AVAILABLE). **5 active slots**
  (UPLINK raises it to 7). Any trader, any mix.
- **Abandoning:** any time out of a raid; its contract items vanish; 25 standing points lost (never below the level); it
  can be taken again after the trader's next restock.
- **Pinned:** up to 2 contracts are pinned for the HUD tracker. The two most recently taken are pinned by default.
- **Order:** objectives with `ordered: true` show the next one lit and the rest dimmed (their markers hidden until then).
- **Rewards** are paid when the last non-optional objective is done and the player is out of the raid: HAND IN ones at the
  trader; the rest at once on the post-raid card ("CONTRACT DONE · COLD HANDS · 1 500 mk · TANG +250").
- **Failing:** contracts don't fail. No timers in this version (a `limit_raids` field is in the data for later).
- **Maps not built yet:** a contract whose `needs_map` is not in the PLAY list is not offered. The 14 examples ship map
  by map.

### 6.4 The 14 example contracts

Map docs are proposals; the places below are their current names (with CANON.md's renames). Rewards are placeholders.
Full data: `economy/data/contracts.ron`.

**Landfall Valley** (the first extraction map, built first)

1. **PELL · FIRST LIGHT** (the introduction; needs nothing)
   - VISIT the Water Treatment Plant's control building.
   - USE the Substation's breaker (it opens X4's gate 60 s later).
   - EXTRACT at X4 Substation Gate.
   - Teaches: exact markers, an interactable, a named extract. Reward: 400 mk; opens REPAIR BAY's recipes and contract 2.
2. **PELL · STOCKING THE BAY** (after 1)
   - HAND IN 4 FASTENER TIN and 2 SPRING SET (FOUND).
   - Teaches: FOUND, NEED flags, LIKELY HERE (the Worksite's material yard and the Container Park's e-waste shed light up
     on the map). Reward: the BENCH (level 1) is built; 300 mk; **TANG and HASP get in touch** (their first contracts).
3. **TANG · SHOP FLOOR** (TANG I)
   - FIND TANG's TEST BARREL (a 3 × 1 contract item: it won't fit the link pocket) in the Worksite's site office
     compound: the site manager's lockbox, a filing cabinet in the office, or the gang box in the material yard. AREA:
     the compound's ring. EXACT: the three containers, as pips.
   - EXTRACT WITH it from Landfall Valley.
   - Reward: 900 mk, TANG +200, the MAG 30 offer at TANG I.
4. **HASP · OPEN HOUSE** (HASP I)
   - VISIT the show home Sage, upstairs.
   - PLACE one of your FAMILY PRINTs (FOUND) on the mantel in the show home Clay ("so the house has a family").
   - EXTRACT from Landfall Valley.
   - Reward: 500 mk, HASP +200, the DAYPACK barter.

**HOLLOW SUN**

5. **TANG · BLACK START** (after 3)
   - USE the BLACK START breaker in the Control gallery (hold 10 s; it wakes the Core Portal's PICKETs: the `where` line
     says so).
   - EXTRACT at X1 Uplink while it is powered.
   - Reward: 1 200 mk, TANG +250, and TANG's AP I rounds (the 5.56 AP I offer at TANG II).
6. **THE FACTOR · CASK COUNT** (FACTOR I)
   - FIND the CASK TALLY (1 × 1) in one of the two FUEL CASKs in the Cask Vault under the Core Hall. The `where` line:
     the vault opens by itself in the dry window after each vent, or with a CASK VAULT KEY (KILN drops one).
   - EXTRACT WITH it from HOLLOW SUN.
   - HAND IN 2 COOLANT CELL (FOUND; likely here: the Core Hall's, Turbine Hall's and Galleries' coolant racks).
   - Reward: 2 400 mk, 3 HALO CORES, FACTOR +300.

**RIMEWELL**

7. **TANG · COLD HANDS** (after 5)
   - KILL 3 HOUNDs ("plough dogs") on the shelf between the Cat Barn and the Power Plant (the zone is dashed on the map).
   - EXTRACT WITH 1 SENSOR HEAD from RIMEWELL (a HOUND's head comes off whole only if you don't shoot it: the brief and
     the tooltip say so).
   - Reward: 1 500 mk, TANG +300, the THERMAL OPTIC barter at TANG IV.
8. **PELL · CORE PULL** (after 2)
   - USE the drill console at the Drill (the core pull, from minute 5).
   - SURVIVE on the drill floor until X3 opens (150 s, in total).
   - EXTRACT at X3 Drill Floor.
   - Reward: the GROW TANK SCHEMATIC, 4 RIME SHARD, 600 mk.
9. **HASP · BELOW THE LINE** (after 4)
   - FIND the CREW ROSTER (1 × 1 contract item: the station crew's last duty sheet) in the Stilts: the Lab's lockers, the
     bunk room's desk, or the mess's notice box. AREA: the Stilts' ring. EXACT: the three containers, as pips.
   - PLACE a CREW TAG (FOUND) on the rail of the Brine Hall's well, under the Drill ("for the ones who went down"; KELVIN's
     hall: the `where` line warns that the keeper may be home).
   - EXTRACT WITH the roster from RIMEWELL.
   - Reward: HASP +300, the RELAY FUSE barter at HASP II (X5 Sea Cave Relay), 700 mk.

**HULLFALL**

10. **THE FACTOR · SALVAGE RIGHTS** (after 6)
    - PLACE a CLAIM STAKE (given, 3) at the Tail's cell bay, on the Bow's bridge, and on the Listener crater's rim. Any
      order. Exact markers.
    - EXTRACT from HULLFALL.
    - Reward: 3 000 mk, FACTOR +350. (In the lore, you are staking House Tallage's claim on your own House's relay. PELL
      has a dry line about it.)
11. **HASP · CREW TAGS** (after 9)
    - HAND IN 8 CREW TAG (FOUND; likely here: the Bow's crew lockers, the Lifeboat, Recovery Camp; PLUMB LINE's crew
      lockers too).
    - Reward: HASP +400, the FUEL CELL barter, 800 mk.

**OPALINE**

12. **THE FACTOR · THE HOUSE ALWAYS WINS** (after 10, FACTOR III)
    - FIND the COUNT LEDGER (1 × 2) in one of the Casino's three CAGE VAULTs. The `where` line: the Cage Vault opens at
      7:00 and 17:00 for 90 s, or with the Master Key (the Commodore carries it).
    - EXTRACT WITH it at X3 Tender.
    - HAND IN 40 CASINO CHIPS (FOUND).
    - Reward: 5 000 mk, the CAPTAIN'S CHRONOMETER, FACTOR +500 (FACTOR IV opens).

**LANTERN REEF**

13. **HASP · THE LEAK** (after 11; unlocks KEEL)
    - SURVIVE the Breach: be in the flooded street when it opens and live through the LAMPREY wave (one of three sites:
      the Pipe Road, the Greenhouse west aisle, the Bubbles' lower lane). Until it happens, all three show as dim areas;
      the live one lights up when it creaks.
    - USE the patch rig on the hole (the rig is in the Wet Dock's workshop: a second exact marker).
    - EXTRACT from LANTERN REEF.
    - Reward: **KEEL opens as a trader** ("This district thanks you for your patience."), HASP +400, 1 000 mk.

**PLUMB LINE**

14. **TANG · DEAD TIMETABLE** (after 7, TANG III)
    - USE the dispatch console on the Dispatch Tower's ops deck (MANIFEST).
    - FIND the RECORDER CARD in the CAR RECORDER, at Car Six in the Drop (one candidate: AREA shows the Drop, EXACT the
      recorder).
    - EXTRACT on the climber (X1).
    - Reward: 3 500 mk, TANG +500 (TANG IV opens), the WARDEN barter.

**Chains:** PELL 1 → 2 → (TANG 3 → 5 → 7 → 14) and (HASP 4 → 9 → 11 → 13 → KEEL). PELL 8 after 2. THE FACTOR finds you
after any three contracts: 6 → 10 → 12. Every map gets at least one contract; Landfall Valley, the first map, gets four.

### 6.5 PELL's SHIP'S ERRAND (repeatable)

One generated contract a day (real day, ship time): COLLECT n of a MATERIAL or SALVAGE the workshop needs next (it reads
your TRACK UPGRADE first), on any map. Pays marks. It keeps the slots busy between the hand-made ones and makes the
workshop's next step the natural goal. UPLINK 2 adds a second.

### 6.6 Squads

- **Sharing** (Settings: SHARE CONTRACTS WITH SQUAD, on by default): squad members see each other's pinned contracts in
  the tracker (under the owner's name, dimmed) and their markers on the map in a lighter yellow.
- **Shared progress:** a VISIT, USE, KILL or SURVIVE that counts for one squad member counts for every squad member
  **holding the same contract** (same id) and within 50 m (`share_radius_m`). FIND places one contract item for the
  squad (the first to pick it up carries it; on extract, each holder of the contract who extracts in the same raid gets
  the FIND and EXTRACT WITH done). HAND IN and COLLECT stay personal.
- No sharing between players who are not in one squad, ever.

### 6.7 The CONTRACTS tab

Mockup `png/01_contracts_tab.png`. The inventory's top tabs become **INVENTORY · CONTRACTS · MAP** in a raid (CONTRACTS
replaces the ink-and-cel mockup's OBJECTIVES; in a campaign mission it shows the mission first), and
**INVENTORY · CONTRACTS · TRADERS · WORKSHOP · PRESETS · FRAME** out of a raid.

- **Left: the list.** ACTIVE (5 slots, empty slots dashed), then AVAILABLE (by trader), then DONE (collapsed). Each card:
  the giver's glyph, the title, the map chips, a progress bar, a pin.
- **Middle: the contract.** The brief in the giver's voice; then the objectives, each with its state box, its line, its
  `where` text, a count or tick, and a small map chip ("RIMEWELL · THE SHELF"). Optional ones under a rule.
- **Under it, a map thumbnail** of the map with this contract's markers (the big map's style), and OPEN MAP.
- **Right: what it needs and pays.** NEEDS: each item as a tile with have / need and the FOUND rule ("FOUND ONLY"), linked
  to its tooltip; the contract items and where they are now ("IN YOUR LINK POCKET", "PLACED NEXT RAID"). REWARDS: marks,
  items, standing, unlocks. Then PIN, TRACK ITEMS (NEED flags on), ABANDON.
- **In a raid** the tab is read-only (no taking or abandoning), the objectives on this map come first, and the map chip
  reads "THIS MAP".

### 6.8 The HUD tracker

Mockup `png/06_hud.png`. The ink-and-cel HUD already has an objective tracker (top right, `hud_pieces/tracker.rs`,
`HudTracker` with `Step`s) and world pins. Contracts fill it when no mission does:

- One block per pinned contract (two at most): a paper title tab with the giver's glyph and the title, then only **this
  map's** objectives: a state box, the line, and a count ("2 / 3") or a distance ("38 M", for exact places) or "IN AREA"
  / "AREA 120 M" (for areas). Done lines strike through and fade after 5 s.
- Objectives on other maps collapse to one grey line: "2 MORE ON OTHER MAPS".
- A short **toast** when something counts: "COLD HANDS · HOUND 2 / 3", "PLACED · CREW TAG".
- In a campaign mission, the mission's block comes first and contracts are hidden (they don't count in missions,
  section 7).
- The compass (`hud_pieces/compass.rs`) shows the exact markers on its tape, and an area as a bracket.

## 7. How it fits the modes

| Mode | Economy | Why |
|---|---|---|
| **Extraction** | All of it: items drop, contracts count, FOUND is set, marks are spent at X3. | The core. |
| **Free runs** | Items found come home FOUND; contracts count, except objectives marked `own_frame` (a few EXTRACT WITH ones where the risk is the point). The scrap kit can't be sold (it isn't yours). | Free runs are the no-risk way back after a bad night; they should help, not replace raids (question 10). |
| **The campaign** | Shares `vetf_sim::objectives` (6.2). Loot found in a mission comes home FOUND (CAMPAIGN.md 4.2). Contracts don't count inside missions. Mission rewards may pay marks and items. Chapter 6-2 can unlock KEEL (as contract 13 does). | One engine, no double content, and co-op missions can't carry contracts. |
| **The battle royale** | None. No economy items drop (the `br_` tickets don't have the new types). The BR's own items (MAG EXTENDERS, DL 53) stay BR-only. Nothing goes to or comes from the stash. | Everyone starts equal; the BR is a fair test mode (DL 40). |
| **TDM, FFA, FRONTLINE, the range** | None. The armory as today. Machines as the third side (DL 52) drop no salvage there. | Nothing is at risk, so nothing is earned. |

## 8. Data and code plan

### 8.1 Data files (`game/assets/data/economy/`)

| File | Holds |
|---|---|
| `economy.ron` | Global numbers: the currency's name, the restock clock, drift, standing thresholds and points, contract slots, pins, FOUND rules, marker defaults (`area_margin_m`, `pip_reveal_m`, `share_radius_m`), the X3 price, the `values` table for every existing item. |
| `items.ron` | The 44 items: id, name, category, tags, rarity, size, stack, value, flavour, and **where** (pool entries with `maps` and `boxes` filters; machine salvage). Sketch: `design/systems/economy/data/items.ron`. |
| `traders.ron` | The five traders: name, glyph, voice lines, rates, standing levels, offers (buy, barter: price, stock, standing). Sketch: `data/traders.ron`. |
| `workshop.ron` | Modules, levels (costs, times), recipes (inputs by id or tag, outputs, times, how learned). Sketch: `data/workshop.ron`. |
| `contracts.ron` | The contracts (6.1), their contract items. Sketch: `data/contracts.ron`. |
| `lures.ron` | The boss lures (2.7): item, map, boss, use windows, the late-spawn window, the distance and sight rule, the hidden entry. Sketch: `data/lures.ron`. The director (ENEMIES.md C10) reads it. |
| `game/assets/maps/<map>/places.ron` | Per map: places (zones with names) and points (6.1). Shared with the big map, the minimap's POIs and the campaign. |
| `loot_boxes.ron` | Gains the six types, the new tickets and the pool filters (2.6). |

Every file has a data check in `cargo test` (as the loot check does): unknown ids, unknown places, a contract on a map
that has no `places.ron`, an item wanted somewhere and found nowhere, a recipe above Common with no raid-only input, a
buy-below-sell loop, a barter cycle.

### 8.2 Engine-free rules (`vetf_sim`)

| Module | What (all unit-tested, no Bevy) |
|---|---|
| `vetf_sim::objectives` *(new, shared)* | The objective catalogue and step functions, moved out of the campaign plan: `ObjectiveDef`, `ObjectiveState`, `step(&def, &mut state, &Inputs) -> Vec<Event>`; the per-kind rules (zone tests, hold timers, interact completion, kill tags and zones, carry and place). `ObjectiveView` for the HUD and minimap. `vetf_sim::campaign` builds missions on it; `vetf_sim::economy::contracts` builds contracts on it. |
| `vetf_sim::economy::items` | `EconItem`, categories and tags, `value_of(item)`, `matches(input, item)` (by id or tag, FOUND). |
| `vetf_sim::economy::where_found` | 3.3: from the loot data and `places.ron` to places, containers and weights per map; machine salvage; sold by, crafted at. |
| `vetf_sim::economy::uses` | The tooltip index: `uses_of(item, &Career, &Data) -> Vec<Use>` (contracts active and not, barters, recipes, upgrades, best sell); `needed(item, &Career) -> Need { count, found_only }`. |
| `vetf_sim::economy::trade` | Barter math: `price(offer, standing)`, `sell_price(item, trader, drift)`, `can_trade(offer, &stash, &career) -> Result<Plan, Why>` (which stash uids it takes, FOUND last), `apply(plan)`; restock (`restock_due(now, last)`); standing points and levels; buy-back. |
| `vetf_sim::economy::workshop` | `can_build(module, level)`, `can_craft(recipe, &stash, &career) -> Result<Plan, Why>`, `progress(craft, now)`, queues, learned recipes. |
| `vetf_sim::economy::contracts` | `Contract`, `available(&career)`, `take`, `abandon`, progress from raid events (`apply(&mut Career, &ContractDelta)`), rewards, squad sharing rules, contract item placement (`place_items(raid_seed, player, contracts, map) -> Vec<Placement>`). |
| `vetf_sim::economy::markers` | From a contract and `places.ron` to marker specs (exact, area with margin, likely here, zones, done), honouring the setting and the host's cap. Pure, so the minimap test style (`minimap/markers.rs`) applies. |
| `vetf_sim::economy::career` | The save shape (8.4), its versions and migration. |
| `vetf_sim::inventory` | `Item` gains `found: bool` (`#[serde(default)]`) and `ItemKind::Econ(String)` and `ItemKind::ContractItem { contract, item }`; `Category` gains `Loot(EconCategory)`; `fits_link` stays as is. |

**Tests (examples):** price and drift curves; a barter takes FOUND items last; a craft refuses without the module level;
restock at the clock edge; standing points cap per restock; `where_found` matches a hand-checked case for COOLANT CELL;
every contract's places exist; COLLECT counts only FOUND carried out; VISIT counts after a death, EXTRACT WITH doesn't;
contract items are never in another player's container view; markers: an area ring never centres on the true
candidate; the setting cap; squad sharing within the radius only; `economy_flow` (4.5); round trips of every new save
and message.

### 8.3 What goes over the wire

Protocol bump (`vetf_net`). All reliable, all rare.

| Message | Direction | What |
|---|---|---|
| `RaidKit` (extended) | client → host | Adds `contracts: Vec<ContractBrief>`: each active contract's id, objective progress, `share` flag. The host checks ids exist and shapes are sane (the trust model). |
| `ContractPatch { contract, objective, state, count }` | host → **owner** | Progress during the raid. |
| `ContractHint { contract, objective, spot }` | host → **owner** | EXACT setting only: when the owner is within `pip_reveal_m` of a candidate spot, so the pip appears. Never the true spot from afar. |
| `ContainerView` (changed) | host → viewer | A container's items **for this viewer**: the shared loot plus the viewer's own contract items (and their sharing squad's). |
| `WorldPickup` for contract items | host → owner (and sharing squad) | Relevance-filtered per player, like loose loot's `loot_relevance_m`, plus an owner mask. |
| `SquadContracts` | host → squad members | Only for owners who share: the pinned contracts' briefs and progress. |
| `PayExtract { extract }` / `PayAck` | client ↔ host | The X3 Sluice Boat: the host checks the claimed balance is at least the price (trust model) and debits it in the receipt. |
| `RaidReceipt` (extended) | host → owner | Adds `found: Vec<Uid>` (items carried out that did not come in the kit), `contracts: Vec<ContractDelta>` (what counted, including at death), `ledger: Vec<LedgerLine>` (the X3 payment). The client writes it into the career. |

**Privacy:**
- A player's contracts are known only to **them and the host** (and their squad if they share). No message to another
  player names a contract, an objective, a contract item or a contract marker.
- The host's own screen never shows other players' contracts: they live in host-only components that the host player's
  HUD never reads (a test checks the HUD snapshot has only the local player's contracts).
- Markers are built **on the client** from data (contract places are static); the only per-raid secret, which candidate
  holds a contract item, stays on the host until the owner is near (EXACT) or picks it up.
- World effects are not secret: a breaker someone threw, an extract someone opened. Nothing about them says "contract".

**What stays local** (never sent): marks, standing, offers bought, restock clocks, the workshop, learned recipes,
pins, settings, AVAILABLE and DONE contracts.

### 8.4 The save: one atomic file

The career (marks, standing, offers bought this restock, buy-backs, the workshop and its crafts, learned recipes,
contracts) goes **into `stash.ron`** as a `career` section, next to the items, the link level and the pending raid
record (INVENTORY.md 8).

- **Why one file:** a trade changes items and marks at once; a craft takes items and starts a timer; a receipt adds items
  and contract progress. One atomic write (`vetf_account::files::write_atomic`) means no half-trade after a crash.
- **`stash.prev.ron`** is kept before each write, as INVENTORY.md 8 already says.
- **The pending raid record** (written before the drop) gains the contracts brief sent to the host. With no receipt at the
  next start (a crash), the raid is settled as MIA: the link pocket comes home, the contract progress that the last
  `ContractPatch` messages confirmed is kept (they are appended to the pending record as they arrive), items are not.
- **Account files** (`vetf_account::files::MOVED`): `stash.ron` joins the list so the career moves with backup and
  transfer (ACCOUNTS.md), and DELETE MY DATA removes it.
- **Version:** `career.version: 1`; old stashes load with an empty career (0 mk, standings at 0, the workshop at its
  start, contract 1 available).

Sketch:

```ron
career: (
    version: 1,
    marks: 12450,
    standing: {"tang": 640, "hasp": 310, "factor": 120},
    restock: {"tang": (last: 1765212000, bought: {"tang_mag30": 2}, sold: {"fastener_tin": 3}, buyback: [...])},
    workshop: (
        modules: {"repair_bay": 2, "bench": 1, "press": 1, "grow_tank": 0, "fabricator": 0, "racks": 0, "uplink": 0},
        crafts: [(module: "repair_bay", recipe: "shield_patch_x2", started: 1765213100, queue: ["repair_patch_x2"])],
        tracked: ["grow_tank"],
        learned: ["grow_tank_schematic"],
    ),
    contracts: (
        active: {"tang_cold_hands": (taken: 1765100000, objectives: [(count: 2), (done: false)], pinned: true)},
        done: ["pell_first_light", "pell_stocking", "tang_shop_floor", "tang_black_start"],
        abandoned: {},
    ),
    tracked_items: ["lens_blank"],
),
```

### 8.5 The build order (each step playable)

**E0 (before the economy):** INVENTORY.md's rollout steps 3-4 (the stash screen, `stash.ron`, and the first extraction
raid on Landfall Valley). The economy needs a stash and a raid to stand on.

| Step | What | Playable result |
|---|---|---|
| **E1 · Loot** | The six types and 44 items in data, icons, pool filters, the new tickets; `found` on items and in the receipt; machine salvage tables; the LOOT filter; PELL's reclaim and a marks counter. | Raids on Landfall Valley drop barter items; sell them to PELL for marks. |
| **E2 · Tooltips** | `where_found`, `uses` (sell only so far), FOUND IN and the USES panel; TRACK and WANT flags; `places.ron` for Landfall Valley. | Every item explains itself. |
| **E3 · Traders** | The TRADERS screen; PELL, TANG, HASP, THE FACTOR with buy, sell, barter, stock, restock, drift, buy-back, standing I-II from trade; the X3 Sluice Boat paid in marks. | A full trade loop between raids. |
| **E4 · Contracts** | `vetf_sim::objectives` (shared with the campaign), `contracts.ron`, the CONTRACTS tab, VISIT, USE, EXTRACT WITH, COLLECT, HAND IN; progress in receipts and on death; NEED flags from contracts; the HUD tracker blocks; exact markers on the minimap, big map, compass and pins. Contracts 1 and 2. | The first contracts, no wiki. |
| **E5 · Finding** | Contract items (personal placement, filtered container views, `ContractHint`), FIND with area and EXACT pips, PLACE, KILL and SURVIVE zones (machines), LIKELY HERE; the marker setting and host cap; contracts 3 and 4. | Finding things is a game; the Landfall Valley set is complete. |
| **E6 · Workshop** | The WORKSHOP screen; REPAIR BAY, BENCH, PRESS; ship-time crafts, queues, TRACK UPGRADE; SCHEMATICS. | Crafting between raids. |
| **E7 · The rest of the ship** | GROW TANK, FABRICATOR, RACKS, UPLINK; map-key crafts; standing III-IV; PELL's errand. | The long goals. |
| **E8 · Map packs** | Each new map's `places.ron`, loot filters and contracts as the map lands (HOLLOW SUN 5-6, RIMEWELL 7-9, HULLFALL 10-11, OPALINE 12, LANTERN REEF 13 with KEEL, PLUMB LINE 14); squad sharing; **each map's boss lure** (2.7) once its boss exists: the item, its offer and recipe, the director's `lure_called` and late-spawn roll, the hidden entry, CALL AT DEPLOY. | One map at a time. |
| **E9 · Polish** | Sounds (trade, craft done, contract toasts), controller paths, tuning from `economy_flow` and the user's playtests. | |

Each step adds its tests (8.2) and keeps `cargo build` and `cargo test` green.

## 9. Mockups

All in `design/systems/economy/png/` (1920 × 1080, ink and cel, the kit of `design/ui/ink_cel/src/ink.css`):

| File | Shows |
|---|---|
| `01_contracts_tab.png` | The inventory's CONTRACTS tab on the ship: the list, COLD HANDS open with its objectives and `where` lines, its map thumbnail, NEEDS with have / need tiles, rewards. |
| `02_item_uses.png` | The stash with the LOOT filter, NEED and WANT flags and FOUND marks, and the COOLANT CELL tooltip listing every use and where it is found; a raid container on the right with NEED flags. |
| `03_trader.png` | TANG's BARTER tab: standing, restock, offers with have / need, a barter ready to trade, the stash beside it. |
| `04_workshop.png` | The WORKSHOP: the modules, the FABRICATOR's recipes (with four of the boss lures, 2.7), a lure craft running and one queued, FABRICATOR 2 tracked, every module's crafts. |
| `05_big_map.png` | RIMEWELL's big map with two pinned contracts and two more shown: exact diamonds, a FIND area (and an EXACT inset with candidate pips), a KILL and a SURVIVE zone, LIKELY HERE hatching, a done (grey) marker, a qualifying extract, the legend with per-contract toggles, the AREA · EXACT setting. |
| `06_hud.png` | In a RIMEWELL raid: the minimap with contract markers, the tracker with two pinned contracts, a world pin, and a progress toast. |

## 10. Risks

| Risk | Why | What helps |
|---|---|---|
| **Inflation** | Friends play a lot; marks pile up. | Drift, stock and restock; big workshop sinks; barter-only top items; `economy_flow` tuning. |
| **Hoarding paralysis** | 44 new items fill stashes. | NEED flags tell you what to keep; PELL's reclaim and TIDY clear the rest; RACKS. |
| **Too much UI** | Tooltips, flags, markers, tracker. | Every layer has a setting; the defaults show only what a taken contract or a tracked upgrade wants. |
| **Contract items and ESP** | A modded client could read which container holds it. | The host never sends it until the owner is near or opens the container (as loot already works, DL 40). |
| **The host sees everything** | A listen server's host has every player's contracts in memory. | Accepted in a friends game (as the inventory is); the host's UI never shows them. |
| **Maps are proposals** | Places and POIs may be renamed or moved. | Contracts point at `places.ron` ids, not coordinates; a rename is one line; the data check catches dead names. |
| **Ship-time crafts and clock tricks** | Changing the PC clock rushes crafts. | Trusted like the stash (INVENTORY.md 15); a clock that goes backwards pauses crafts rather than breaking them. |
| **The campaign and contracts drift apart** | Two teams could build two engines. | `vetf_sim::objectives` is step E4's first item and CAMPAIGN.md's step 1 builds on it (the campaign doc's step 1 should name it when the user approves). |

## 11. New names (for CANON.md, when approved)

| Name | What | Status |
|---|---|---|
| **marks** (mk) | The ledger currency of the Housefleets | proposed |
| **TANG**, **House Ferrule**, the _Spark Gap_ | The gunsmith trader, its smith House, its tug | proposed |
| **HASP** | The Unlinked fence on Lisle Port's open band | proposed |
| **THE FACTOR**, the _Quittance_ | House Tallage's buyer and its tender | proposed |
| **KEEL** as a trader | CANON.md's KEEL (Lantern Reef), unlocked | uses the canon |
| **the workshop**; **REPAIR BAY, BENCH, PRESS, GROW TANK, FABRICATOR, RACKS, UPLINK** | The ship's modules | proposed |
| **FOUND**, **NEED**, **WANT**, **LIKELY HERE** | UI words | proposed |
| **standing** I-IV (NEW, KNOWN, TRUSTED, INNER) | Trader levels | proposed |
| The 44 item names (2.3), CLAIM STAKE, CASK TALLY, TEST BARREL, COUNT LEDGER, RECORDER CARD, CREW ROSTER | Items | proposed |
| **lures**: DRILL WORK ORDER, SPECIAL TIMETABLE, HOUSE DISTRESS BEACON, MARINE SIGNAL FLARE, CURFEW WRIT | Boss lures (2.7) | DIRECTION_LOG 58 decided the mechanic; names proposed |

## 12. Decisions for the user

**Decided (DIRECTION_LOG 59):** the user accepted every recommendation below, except 7: contract markers default to
**EXACT**, with AREA as a setting and the host's AREA ONLY cap kept. The capital city is **CHARTER CROSS**
(`charter_cross`). The text below keeps each question as it was asked, with the answer marked.

1. **Money:** one currency, MARKS, a ledger number (not an item, never lost in a raid), plus barters for the best gear.
   *Recommended: yes.* Alternatives: barter only (more wiki-ish), or physical cash you carry and can lose.
2. **Traders:** four at the start (PELL, TANG, HASP, THE FACTOR) and KEEL unlocked by contract 13 or the campaign.
   *Recommended: yes, with these names and characters.* Alternatives: three (drop HASP, fold keys into TANG), or rename.
3. **Standing:** I-IV per trader, mostly from contracts, a little from trading (capped); never falls below a level.
   *Recommended: yes.*
4. **Restock:** every 60 minutes of real time (the PC clock), with stock per offer. *Recommended: yes.* Alternative:
   restock every 3 raids played.
5. **FOUND:** items brought home from a raid are marked FOUND, and only contract hand-ins need it. *Recommended: yes.*
   Alternative: no FOUND at all (anything can be handed in).
6. **Contract items and death:** lost on death unless in the link pocket, and placed again next raid; what you **did**
   (visit, use, place, kill, survive) counts even if you die after ("the last burst carries it"). *Recommended: yes.*
   Alternative: everything counts only on extract (harsher).
7. **Marker precision:** places exact; finding as an area (EXACT setting: candidate pips within 35 m); kill and survive
   zones; likely-here areas for collecting; the host can force AREA. Default AREA. *Recommended: yes.* **Decided (DL 59): default EXACT instead**; AREA stays a
   setting and the host cap stays. Alternatives:
   default EXACT; or no setting (area only).
8. **Kill objectives** target machines and the Unlinked only, never players. *Recommended: yes.*
9. **Contract slots:** 5 active (7 with the UPLINK), 2 pinned on the HUD. *Recommended: yes.*
10. **Free runs** count for contracts, except a few objectives marked OWN FRAME; their finds come home FOUND.
    *Recommended: yes.* Alternative: free runs don't count for contracts.
11. **Squad sharing:** on by default; shared VISIT, USE, KILL and SURVIVE count for every squad member holding the same
    contract within 50 m; FIND places one item for the squad. *Recommended: yes.*
12. **Rival standing** (selling to THE FACTOR annoys HASP, and so on): *Recommended: not now* (later, if the story wants
    it).
13. **Crafting time:** ship time on the PC clock, running while away; no paid "rush". *Recommended: yes, no rush for now.*
    Alternative: PELL rushes a craft for marks (a sink).
14. **RACKS:** the workshop's RACKS add +20 rows on top of the decided growth (every 10 extracts to 10 × 80), up to
    10 × 100. *Recommended: yes.* Alternative: RACKS replace the extract growth.
15. **Modes:** no economy in the battle royale, TDM, FFA, FRONTLINE or the range; the campaign shares the objective
    engine, its loot comes home FOUND, and contracts don't count inside missions. *Recommended: yes.*
16. **No player market:** players trade only by dropping things to each other in a raid. *Recommended: yes.*
17. **PELL's reclaim** buys anything at 30 % so no item is ever dead weight. *Recommended: yes.*
18. **X3 Sluice Boat** (Landfall Valley's paid extract) costs 400 mk from the ledger. *Recommended: yes.*
19. **Map keys:** consumable extract keys (RELAY FUSE, FUEL CELL, LINE CELL) are craftable and sold by HASP; the Citadel
    Key is a HASP barter; the Receiver Coil is a GROW TANK 3 craft; boss keys are never sold or crafted.
    *Recommended: yes* (this also answers CANON.md question 40 with "a small map key item kind").
20. **Door key copies** (PRINTED KEY, 3 uses) at FABRICATOR 3. *Recommended: yes.*
21. **The 14 contracts and their chains** (6.4), shipping map by map. *Recommended: yes; the user may cut or swap any.*
22. **Build order:** E1-E5 first (loot, tooltips, traders, contracts, finding) on Landfall Valley, the workshop after.
    *Recommended: yes.* Alternative: the workshop before contracts.
23. **One save file:** the career goes into `stash.ron` (one atomic write, `stash.prev.ron` kept), and `stash.ron` moves
    with the account. *Recommended: yes.*
24. **Boss lures** (DIRECTION_LOG 58 decided the mechanic; 2.7 has the details to confirm): the five names, 600-800 mk
    or a 15-30 min craft, usable in the first 60 s after your deploy while the raid is under 5 minutes old (or CALL AT
    DEPLOY), the boss arriving between 40 % and 75 % of the raid at least 120 m from and out of sight of every frame.
    *Recommended: yes.* Open: lures for THE STEVEDORE and THE ROADCREW too (*recommended: later, same data*).
25. **Does a lure tell anyone?** *Recommended:* only the world does (a flare can be seen; the others are quiet), and the
    caller gets the same toast whether or not the boss was already there. Alternative: a map-wide tell when the boss
    arrives (a horn, a klaxon) so everyone knows it came.
