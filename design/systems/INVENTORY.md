# Inventory, loadout and presets (design, phase A)

DIRECTION_LOG 29. The user (2026-10-11): the loadout "should be like not that much be abut the selection like this, with
like a way to go to the gun edits and ways to save gun pressets", with two screenshots of extraction-shooter inventory
screens. Those screenshots are mood only: nothing here copies their layout, icons or art.

This is a design for review. **Nothing is built until the user approves it.** The numbers here are proposals. Once
approved they go into data (`game/assets/data/inventory.ron`, new), not code. Mockups: `art/briefs/inventory/`.
Questions for the user: section 17.

## 0. In short

- **The LOADOUT screen becomes the INVENTORY screen.** It has three columns:
  - **the frame:** your robot on a service stand, with its gear **ports** around it;
  - **on the frame:** what you carry (rig pouches, the two quick rings, the bay, the link pocket and the backpack);
  - **the source:** your **stash** between raids, the **container** you opened in a raid, or the **armory** in team
    deathmatch, free-for-all and the gun range.
- **Every weapon port has an EDIT button.** It opens **GUN EDIT**, with the gun, its six part slots, the parts you
  own, live stats and the recoil shape.
- **Gun presets** save one gun's build under a name. You can load a preset, and fill it from the stash. A preset
  with parts missing lists what is missing.
- **Kits** are whole loadouts, kept apart from gun presets. Today's A / B / C presets become kits.
- **Extraction raids put what you bring at risk.** Death keeps only the **link pocket**, the safe pocket the link's
  bandwidth carries home (`design/LORE.md`). Extracting puts everything into the stash.
- **Team deathmatch and free-for-all keep today's free loadout,** with points and nothing at risk, on the same screen.
  **Free runs** hand you a random scrap-robot kit, so nothing of yours is at risk.
- **The host owns the raid inventory.** Your stash lives on your PC.
- **The genre rule stays:** no magazine or gun ever shows an exact round count. Magazines show the mag check's
  estimate. The one exception is MAG CHECK: EXACT, which still exists only in team deathmatch, free-for-all and the
  range.

## 1. Principles

1. **One screen, three sources.** The stash, a container and the armory all appear in the same right-hand column, so
   players learn one screen.
2. **What you see is what the wheels show.** The rig's magazine pouches are the reload wheel (1-6). Its MED ring is the
   heal ring (B), and its THROW ring is the throwable wheel (4). They are drawn as rings in the same order the
   in-game wheels use.
3. **The gun is one click away.** Every gun, in a port or a grid, opens GUN EDIT (EDIT, a double-click, or the right-click
   menu).
4. **Our rules:**
   - Armour is the halo, which any frame wears. The halo decides the weight class, and everyone reads that class from
     the halo.
   - No exact ammo counts on guns or magazines.
   - Frames are bodies, not classes.
5. **Every number is data.** That covers sizes, stacks, slot counts, timings, link levels and stash growth.
6. **Original look.**
   - We use the Night hangar style (B) with the picked frame's accent colour (from C).
   - Gear sits as **ports around the robot**, joined to its body by thin leader lines.
   - The quick slots are **rings**, because our game uses wheels.

## 2. The screen

Top bar:
- **INVENTORY**, then the tabs INVENTORY · PRESETS · FRAME.
- The **kit** picker (`KIT  A · RIFLE ▾`), which loads a kit, plus SAVE KIT.
- The mode tag:
  - `EXTRACTION · STASH`;
  - `IN RAID · SELF-STORAGE · 18:42`;
  - `TEAM DEATHMATCH · ARMORY · 7 / 8 PTS`.
- BACK (Esc), or TAB CLOSE in a raid.

| Column | What it holds |
|---|---|
| **Frame** (left) | The frame's render on its stand, in the frame's own colourway. The ports sit around it: HALO above the head, PRIMARY, PRIMARY 2, SIDEARM, KNIFE, RIG and BACKPACK. The **frame plate** goes underneath: name, body, passive, CHANGE FRAME. |
| **On the frame** (middle) | The **rig**: magazine pouches 1-6, the MED ring and the THROW ring, plus the rig's pouch grid if it has one. Then the **bay**, the **link pocket** and the **backpack** grid. |
| **Source** (right) | The **stash** (filters, search, TIDY, capacity), a **container** in a raid (its grid, the search sweep, and NEARBY with wrecks and things on the ground), or the **armory** (deathmatch and range: every offered item, with points). |

Bottom hint bar, as key caps:
- LMB drag;
- R rotate;
- SHIFT+click quick move;
- ALT+drag split;
- CTRL+click select;
- double-click equip, open or edit;
- RMB more.

Mockups (`art/briefs/inventory/`):
- `01_inventory_stash.jpg`
- `02_inventory_raid.jpg`
- `03_gun_edit.jpg`
- `04_presets.jpg`
- `05_inventory_armory_tdm.jpg`

## 3. Gear: the frame's ports

The frame is the body (`frames.ron`). It is not an item. You change it with CHANGE FRAME (the frame picker from the menu
redesign), and only outside a raid.

| Port | Holds | Notes |
|---|---|---|
| **HALO** | One halo item (an `armor.ron` preset with a core: Phase Runner, Mender Scout, Volt Line, Bulwark Assault, ...) | Drawn as a ring above the robot's head. It shows the core, the arc tiers and the **weight class** (Light / Medium / Heavy) everyone else reads from it. Empty = no halo (weight class None). |
| **PRIMARY** | A main gun (any gun whose `slot` is not `sidearm`) | Shows the gun picture, six part chips (lit when filled), the magazine estimate, the gun preset's name and **EDIT**. |
| **PRIMARY 2** | A second main gun | Only where the mode carries one (`rules.ron` `weapon_slots`: the range and extraction). |
| **SIDEARM** | A pistol (`slot: sidearm`) | Same chips and EDIT. |
| **KNIFE** | Throwing knives, a stack of up to `knife.carry_max` (2) | Melee (RMB slash) and the throw, as today. |
| **QUICK ACCESS** (`Port::Rig`) | One quick access upgrade (section 4) | Sets the magazine pouches, the MED and THROW sockets, and a small pouch grid (section 4). Empty = the frame's own hip kit. |
| **BACKPACK** | One backpack or one data module (the universal back port, section 5) | Its grid shows in the middle column. The X6 Dike Culvert extract only lets a frame through with this port empty. |

Every frame also has two built-in spaces, which are not ports:

- **BAY:** the frame's small internal data storage (user, 2026-12-22; that this is the bay is our reading): a 4 × 1 grid
  inside the chassis, for small things, like the pockets in other games. Size per frame in data
  (`frames.ron` `bay`, default (4, 1)).
  **WORKFRAME's is bigger** (user, 2026-12-22: "works can have bigger maybe", read as WORKFRAME). Proposal: **4 × 2**,
  twice the others', so it holds a few more small things but not a rifle of 5 × 2, and no frame replaces a pack.
- **LINK POCKET:** the safe pocket. Its size comes from your link level (section 8). Whatever is in it survives death.
  - In the UI it glows teal and shows the link level ("LINK 2 · 2 × 2").
  - **Guns, halos, rigs and backpacks never fit in it.** The link carries small things.

**No carry weight.** Weight class stays the halo's alone, as today (`armor.ron` `weight_effects`). Bag and rig sizes are
the only limit on what you carry. This is a proposal: carry weight can come later as its own system.

## 4. Quick access (the rig port): magazine pouches, the MED ring and the THROW ring

**The user, 2026-12-23:** rigs become a "quick access data storage upgrade" that says the storage size and "how much quick
access pockets you have for meds and throwables". The port, the ids (`rig_*`) and the rules stay; the cloth vests are
gone. "The rig" below is this upgrade. It is not the back port: that one takes a backpack or a data module (section 5).

The wheels already exist in the game: reload (hold R, magazines 1-6), heal (B, up to 8 items), throwables (4) and weapons
(Q). The rig decides what they can reach in a fight.

- **Magazine pouches 1..n are the reload wheel's slots 1..n.**
  - A tap of R takes the next pouch magazine that fits the gun in hand.
  - Holding R opens the wheel, which shows only the magazines that fit, each with its estimate (ABOUT HALF, ...).
  - A tactical reload puts the old magazine back in the pouch it came from. The fast reload (`reload_fast_drop_s`)
    drops it on the ground instead, as a pick-up.
- **MED sockets** hold healing items (`items.ron`). They appear on the **heal ring** in the same positions, clockwise
  from the top.
- **THROW sockets** hold throwables. They appear on the **throwable wheel**.
- Anything else you carry (the bay, the backpack, the rig's pouch grid, the link pocket) needs the inventory open.
- **Tube guns** (the BK-12 Bison) load shells one by one from loose shells in the magazine pouches (a shell stack fits a
  pouch). Their tube is a part (GUN EDIT), not a magazine you carry.

| Upgrade | Item size | Magazines | Heals | Throwables | Storage | Good at |
|---|---|---|---|---|---|---|
| none (built in, the hip kit) | - | 2 | 2 | 1 | - | |
| **STARTER CACHE** (`rig_sling`) | 2 × 2 | 3 | 3 | 2 | 1 × 2 | a bit of everything |
| **FIELD CACHE** (`rig_patrol`) | 3 × 2 | 4 | 4 | 3 | 2 × 2 | all round |
| **MEDIC CACHE** (`rig_medic`) | 2 × 2 | 3 | 6 | 2 | 2 × 2 | heals |
| **GRENADIER CACHE** (`rig_breach`) | 2 × 2 | 4 | 2 | 6 | 1 × 2 | throwables |
| **COURIER CACHE** (`rig_courier`) | 3 × 2 | 2 | 2 | 2 | 4 × 2 | room for loot |
| **LOADER CACHE** (`rig_assault`) | 3 × 3 | 6 | 5 | 3 | - | magazines |

- The numbers are a first proposal (`inventory.ron` `rigs`). Past the starter one, each is best at one thing and none
  beats another at everything (a test holds that). The screen has room for 8 heals and throwables together.
- Swapping one for another keeps what lies in its storage where the new one reaches it; otherwise the swap is refused.
- They turn up in the gear boxes (`loot_boxes.ron`). Each is a small white data cartridge with a real port on its face for
  everything it holds (`assets/items/src/build_caches.py`). It is not drawn on the body.
- A socket holds one stack (two smokes, one trauma kit, ...).
- A pouch holds one magazine or one stack of shells.

## 5. Backpacks and data modules

**The user, 2026-12-22:** every frame has a small internal data storage and "a big universal port on the back", in
different colours and styles, that takes "the normal backpack or data module". At an uplink station everything beams up;
a death saves the safe pocket only. "Maybe": some items the frame cannot turn into data itself, "only by the uplink and
it needs the backpack". The four sizes below serve for both. Nothing of this is in the game yet (it has backpacks only).

**Proposal: solid items.** Things a frame cannot turn into data go in a **backpack only**, never in the bay, a rig's
pouch grid or a data module:

- the three rare ship parts: control cores, beam coils and the boss part (`SHIP_WORKSHOP.md`);
- later, the raw material from planets, if that idea stays.

Everything else can be data: guns, gun parts, magazines, meds, throwables, halo cores, keys and common scrap.

**The safe pocket is the exception.** The user wants an upgraded pocket to be able to hold the best ship parts, so the
pocket press's upgrades are what let the pocket take solid items once they fit.

**Proposal: why pick one or the other**

| | Backpack | Data module |
|---|---|---|
| Solid items | yes | no |
| Biggest size | HAULER, 6 × 7 | one size less: FIELD PACK's 5 × 6 |
| Extracts that refuse a backpack | no | **yes**: the loot is data already, so a narrow link can send it |
| Your wreck | others take from it at once | others search it more slowly (it has to be decoded) |

So a backpack is for a rich run at the best parts, and a module is for getting out more ways with ordinary loot.


| Backpack | Item size (outside) | Grid (inside) | Where it turns up |
|---|---|---|---|
| **SATCHEL** | 2 × 3 | 4 × 3 | starter, L1 |
| **DAYPACK** | 3 × 3 | 5 × 4 | L2 |
| **FIELD PACK** | 4 × 4 | 5 × 6 | L3 |
| **HAULER** | 4 × 5 | 6 × 7 | L4 (rare) |

- **Only an empty bag goes inside another container.** A bag with things in it goes only in the stash or the
  BACKPACK port. The same goes for rigs with something in their pouches. There is one level of nesting, so there are no
  bag-in-bag tricks.
- The bag shows on the robot's back in a size class (small / medium / large). Others can see roughly how much you
  carry. This is a proposal, and it needs three bag models later. The mockups use the existing backpack prop.

## 6. Items, sizes and stacks

Every item is one of the game's own (`items.ron`, `weapons.ron`, `attachments.ron`, `armor.ron`, `ammo.ron`,
`throwables.ron`, `loot.ron` keys) or one of the new rigs and backpacks. The game refuses any other id, as the loot
check already does. A footprint is width × height in cells. **R rotates** an item while you drag it, and a rotated item
stays rotated.

R also turns the item under the mouse where it lies: on the same corner, else moved over just enough to fit. It never
pushes another item away (`turn_op` in `world_loot/screen.rs`). A dragged item shows the key beside it.

| Category | Items | Size | Stack |
|---|---|---|---|
| **Guns** | AR-7 Mako 5 × 2, VK-50 Warden 6 × 2, DM-4 Heron 5 × 2, BK-12 Bison 5 × 2, HX-9 Hornet 3 × 2, HC-50 Mastiff 2 × 2, FP-57 Wren 2 × 1 | per gun | 1 |
| | A suppressor adds +1 to the length. The drum and any extended magazine add +1 to the height. | | |
| **Optics** | red dot, holo, projector, pistol dot 1 × 1; 3×, 1-3×, 4×, thermal 2 × 1; 6-12× 3 × 1 | | 1 |
| **Stocks** | every stock 2 × 1 | | 1 |
| **Under rail** | rail grips T1-T3 1 × 1; UGL-40 2 × 1; bipod 2 × 1 (folded) | | 1 |
| **Side rail** | laser, flashlight 1 × 1 | | 1 |
| **Muzzle** | suppressors 2 × 1; compensators and chokes 1 × 1 | | 1 |
| **Magazines** | pistol and bolt-rifle magazines 1 × 1 (the Wren's 30 is 1 × 2); rifle and SMG magazines 1 × 2; the 60-round drum 2 × 2. The Bison's tubes are parts (2 × 1). | | 1 |
| **Rounds** | one stack per weapon class, type and tier, as `loot.ron` names rounds (`Ammo(assault_rifle, ArmorPiercing, 1)`) | 1 × 1 | rifle 60, DMR 40, SMG 60, pistol 50, hand cannon 24, bolt rifle 20, shotgun 24 |
| **Healing** | gauze 1 × 1, field dressing 1 × 1, arc patch 1 × 1, trauma kit 2 × 1, halo cell 1 × 2 | | gauze 4, dressing 2, arc patch 3, trauma kit 1, halo cell 1 |
| **Throwables** | smoke, frag grenade, EMP, gas 1 × 1; molotov 1 × 2; throwing knife 1 × 1 | | 2 (molotov 1) |
| **Halos** | every halo preset | 2 × 2 | 1 |
| **Rigs, backpacks** | section 4 and 5 | | 1 |
| **Keys** | the `loot.ron` keys | 1 × 1 | 1 |
| **Salvage** (later) | frame parts from free runs (section 10) | 1 × 1 - 2 × 2 | per item |

**Rounds and magazines: no exact count on a magazine, ever.**
- A **magazine** is an item that holds rounds of one ammo type. Its tile shows the ammo chip (STD, AP II, ...) and the
  mag check's estimate, as short words (FULL, NEAR FULL, >HALF, ~HALF, <HALF, LOW, EMPTY), with the magazine-window
  level beside it. This is the same `MagEstimate` the HUD uses.
- In team deathmatch, free-for-all and the range, MAG CHECK: EXACT also shows the count there (DIRECTION_LOG 18).
  Extraction never shows it.
- A **gun's** tile and port show the estimate of the magazine in it.
- **Loose rounds** are a stack:
  - **in the stash** it shows its exact count ("5.56 STD 60"). It is your storage on the ship, and you load magazines
    from it out of the raid;
  - **in a raid** it shows a rough count, to the nearest 10 ("~40", "<10"). Loading a magazine and checking the stack
    afterwards never tells you how full the magazine was.
  - Question 3 asks about this.
- **Loading:**
  - Drop a round stack on a magazine to load it. In the stash this is instant. In a raid it takes 0.3 s a round
    (`load_round_s`) while the inventory stays open, and the gun in hand is lowered.
  - Unloading works the same way (0.15 s a round).
  - Loading a different ammo type first unloads the rounds already in the magazine.
- **FILL MAGS** (stash only) tops up every magazine on the frame from your loose rounds. Each pouch keeps its ammo type.
  You set a pouch's type by right-clicking the pouch, like today's per-magazine ammo in the gun range.

## 7. Grids and controls

- **Grids:** cells from the top left. Items never overlap.
- **Dragging:** the target cells light **teal** where the item fits, **red** where it does not, and **amber** where it
  would merge into a stack or fit into a gun (a part onto a gun, rounds onto a magazine).
- **Stacking:** dropping a stack on a stack of the same item (and the same ammo type and tier) merges up to the stack's
  maximum. The rest stays in your hand.
- **In a raid the controls are** (user's yes to the drawings, 2026-12-23; `world_loot/screen.rs`): drag moves, R turns,
  Ctrl+click moves across, Alt+click equips, Ctrl+drag splits off half, Delete drops, and a right click opens a menu.
  Where the list below differs, this line wins.
- **Splitting:** ALT+drag takes half. ALT+click opens a small popover with a stepper and TAKE. In a raid, the popover
  for loose rounds shows "about half" instead of a number.
- **Quick move:** SHIFT+click sends an item to the best place on the other side.
  - From the stash or a container, it tries an empty matching port first, then the rig, then the backpack, then the
    bay.
  - From the frame, it goes to the stash or the open container.
- **Multi-select:** CTRL+click adds items to a selection. A drag or quick move then takes the whole selection, each item
  to its own first fit. CTRL+A selects everything in the hovered grid.
- **Double-click:** equips (into an empty matching port), opens (a bag, a container) or edits (a gun opens GUN EDIT).
- **Right-click menu:** INSPECT, EQUIP, EDIT GUN, LOAD ROUNDS, UNLOAD, SPLIT, SET AMMO TYPE (pouches), DROP (in a
  raid), DISCARD (the stash, with a confirm).
- **Hover card:** name, stats (a gun's DPS, recoil and handling; a part's deltas), which guns it fits, and which gun
  presets use it.
- **TIDY** (the stash and your own bags; containers can't be tidied):
  - It sorts by category (guns, parts, magazines, rounds, healing, throwables, gear, keys) and then by size.
  - It packs from the top left, merges stacks that can merge, and never rotates guns.
- **Filters** (the stash and the armory): ALL, GUNS, PARTS, MAGS, ROUNDS, MEDS, THROW, GEAR, KEYS, plus a search box.
  - A filter **dims** the items that do not match and leaves them in place, so your stash keeps its shape.
  - It also shows how many items match ("PARTS 14").
- **Capacity:** "212 / 400 cells" under the stash.
- **Keyboard and controller:** arrow keys or the D-pad move a cell cursor, A / Enter picks up or drops, Y rotates, X
  quick moves. This comes in the polish step (rollout 8).

## 8. The stash

- **Where it lives:** `stash.ron` in the config folder (`%APPDATA%\shardline\`, next to `loadouts.ron`, `profile.ron`
  and `history.ron`; `VETF_CONFIG_DIR` overrides it).
  - Before each save it keeps the previous file as `stash.prev.ron`.
  - It also holds what is on the frame between raids, the link level, the extract count and the raid journal
    (section 10).
- **Size:** 10 columns × 40 rows to start (400 cells), in one scrolling grid with no pages.
  - It grows by +10 rows a stash level, up to 10 × 80.
  - What raises the stash level is open (question 5). The proposal: the ship's storage racks, once the hideout comes
    back; until then, every 10 extracts.
- **INCOMING:** a 10 × 6 strip above the stash for loot that does not fit after an extract.
  - It must be emptied (moved or discarded) before the next raid. READY says why it is off.
  - Nothing is ever lost to a full stash.
- **The starter stash** (first launch, and a RESET STASH button in Settings, with a confirm): enough for two or three
  raids.
  - Guns: 2 Makos, 1 Hornet, 1 Wren, all on their default parts.
  - Magazines: 6 Mako 30s, 3 Hornet 30s, 3 Wren 20s.
  - Rounds: 5.56 STD 180, 9 mm STD 120, 5.7 STD 100.
  - Healing: gauze 8, dressings 4, arc patches 3.
  - Throwables: smoke 2, molotov 1.
  - A Mender Scout and a Phase Runner halo, a sling rig and a satchel.
  - Numbers in `inventory.ron` `starter`.
  - A player with nothing left can always do a free run (section 10).
- **The link level** (the link pocket's size) rises with successful extracts:

| Link level | Extracts | Link pocket |
|---|---|---|
| 1 | 0 | 1 × 2 |
| 2 | 5 | 2 × 2 |
| 3 | 15 | 3 × 2 |
| 4 | 40 | 3 × 3 |

## 9. Containers, wrecks and the ground (in a raid)

- **Opening a container:** F on a loot spot's container (an open one; DIRECTION_LOG 18: lootable means slightly open)
  opens the inventory with that container's grid in the right-hand column.
  - The header shows the container's name, its place and its tier: "WEAPON CASE · UNIT R3-E05 · L4".
  - **The search sweep.** The first time you open a container, its items show one by one, top left first. A thin scan
    line passes over the grid. Each item takes 0.5 s plus 0.1 s per cell (`search_s`, `search_per_cell_s`), so a gauze
    takes 0.6 s and a Mako 1.5 s. Cells not yet searched show a dim scan pattern.
  - Searching is per player. Taking is for everyone: the host serves moves in arrival order, and an item another
    player took vanishes with a short TAKEN flash.
  - Question 7 asks whether search should be instant instead.
- **Container grids,** by the loot containers' type ids (`art/briefs/showhome_rebuild/03_LOOT_CONTAINERS.md`). The
  grids are big enough for the largest thing their table can roll.

| Container | Grid | Container | Grid |
|---|---|---|---|
| backpack | 4 × 4 | duffel | 6 × 3 |
| weapon case | 6 × 3 | weapon crate | 7 × 4 |
| ammo box | 3 × 2 | ammo crate | 4 × 3 |
| metal crate | 6 × 4 | toolbox | 4 × 2 |
| tool chest | 5 × 4 | cabinet / locker | 4 × 5 |
| medical cabinet | 4 × 3 | PC case | 2 × 2 |
| electrical box | 2 × 3 | safe | 3 × 3 |
| barrel | 3 × 3 | hidden stash | 4 × 4 |
| key cabinet | 3 × 4 | | |

- **What spawns:** the container's `loot.ron` rolls (`LootFile` already rolls them from the raid seed and the spot id)
  become items, placed top-left first.
  - Rounds come as their rolled count.
  - Rolled magazines come empty or part-filled. The fill is a rolled estimate band, so it is never known exactly.
  - Rolled guns come on their default parts, with no magazine.
  - **The loot tables need filling first.** Today `loot.ron` never rolls 35 of the game's parts. Among them are most
    magazines (only the Mako's 30 and 45 and the Hornet's 45 drop), every gun-specific and T3 stock, the T3 grip, the
    UGL, four of the six suppressors, and the T2 and T3 compensators. Rollout step 4 adds them, plus the new rigs and
    backpacks.
- **Wrecks:** a frame that dies becomes a container, "WRECK · KESSLER". It holds that frame's ports (guns with their
  parts, the halo, the rig with its pouches and rings, the backpack, the knife) and its bay.
  - The link pocket is not there: it beamed up.
  - A wreck stays for the whole raid.
- **The ground:**
  - DROP (or dragging an item out of the window) lays it at your feet as a pick-up (the existing `WorldPickup`, which
    gains an item kind).
  - Things on the ground within reach, and wrecks within reach, show under the container in **NEARBY**. Clicking one
    opens it in the same column.
- **Moving with it open:** the inventory doesn't pause the world.
  - With it open you walk at 0.6× (`open_move_mult`), you can't aim or fire, and Tab or Esc closes it.
  - Taking damage doesn't close it. The hit marker and the halo flash still show around the edges.

## 10. The raid flow

**As built (2026-12-23, the first version):**
- The stash is a page of its own: the menu's Stash tab, and INVENTORY in a raid's lobby. It is the raid's inventory
  screen with the stash as the open container, by the same rules, and every move is saved at once.
- What is on the robot when the raid starts goes in and leaves `stash.ron` (`Stash::out` keeps what it was). It comes
  home on the robot, as it was carried out. A death, quitting or a crash leaves only the safe pocket.
- With nothing on the robot (the safe pocket does not count) the raid gives today's free kit, which stays behind.
- The host checks what a player brings (`inventory::kit::checked`); a kit that cannot be is refused, and they go in
  with the free one.
- Not built yet: kits, INCOMING, the 60 s a robot stands after a disconnect, and the card with what was lost.

**Extraction:**
1. **Before the raid,** in the lobby, the INVENTORY shows your stash. You equip the frame from it, by hand or with a
   kit. READY locks the kit.
2. **The drop:** the kit leaves the stash at once.
   - `stash.ron` is written with a **pending raid** record (the raid id and what is in the link pocket) before the drop
     pod launches, so a crash can never duplicate items.
   - Everything you carry is **at risk** from here on.
3. **In the raid,** the host owns your inventory (section 15). You loot containers, wrecks and the ground. You can
   refit parts on the move: drag a part onto a gun in a grid or a port, at 1 s a part (`fit_part_s`), with that gun
   lowered. The full GUN EDIT screen is only out of a raid (question 8).
4. **Extract:** everything on the frame goes into the stash (and INCOMING if it doesn't fit). The extract count
   goes up, and so may the link level. The post-raid card lists what came home.
5. **Death:**
   - The link pocket's contents go to the stash at once (the host's receipt).
   - Everything else stays in the world as your wreck.
   - The post-raid card shows what was lost and what the link kept.
6. **Disconnect or crash:**
   - The host keeps your frame standing where it was for 60 s, where it can be shot and looted. If you come back in
     time, you take it over again.
   - After that it counts as MIA, the same as a death.
   - On your PC, a pending raid with no receipt at the next start is settled as MIA: the link pocket is kept and the
     rest is gone.

**Team deathmatch and free-for-all:** today's free loadout, with nothing at risk.
- The same screen, with the **ARMORY** as the source: every offered gun, part, magazine type, ammo type and halo tier,
  with no counts.
- The points bar is as today (`rules.ron` `deathmatch_loadout`, with every pick's point cost always shown:
  DIRECTION_LOG 18).
- The rig column shows the mode's own kit (`items.ron` `kits.tdm`, `rules.ron` `throwables`) as locked sockets: the
  mode decides it.
- No backpack, no bay, no link pocket.
- Applying works exactly as today: CONFIRM, Esc within the points, RESPAWN over the death screen.

**The gun range:** the armory with no points, as today's range loadout (any core, a tier per arc, ammo per magazine).

**Free runs** (`design/LORE.md`; proposal, question 10):
- Your stash and your frame stay home. A copy of your mind links into a **scrap robot** that is already lying
  broken-down on the surface (Alex, 2026-12-22): no drop pod, and the ship gives you nothing. It still carries a random
  kit from `inventory.ron` `scrap_kits`:
  - an L1-L2 gun on default parts;
  - 2-3 magazines;
  - 2-4 healing items;
  - maybe a satchel;
  - usually no halo.
- Nothing of yours is at risk.
- **It does not level you** (Alex, 2026-12-22): the copy plays the run, not you. So a free run never counts toward the
  link level (section 8).
- Extract brings the loot home, plus 1-3 **salvage** frame parts from the scrap robot (the lore's "in part" proposal),
  for the frame constructor later.
- Dying loses the scrap kit. The link pocket still beams its contents up. The copy is never beamed back, so its link
  pocket is **one size bigger** than yours.

## 11. GUN EDIT

> **Built for extraction (23 December 2026) as the Gun parts page** (`world_loot/bench.rs`, drawing
> `art/mocks/ui_premium_inventory/14_gun_parts.png`). It opens from the Gun parts tab or a gun's right-click menu, for
> the guns on the robot, between raids and in one. A part goes on with `InvOp::Fit` and comes off an optional slot with
> `InvOp::TakeOff`. The list shows the part on the gun, the player's own, Nothing, then what is not found yet.
> Not built: parts on other guns, where a missing part turns up, and the page's look for the casual modes' GUN EDIT.

**Reached from:**
- EDIT on a weapon port;
- double-clicking any gun in a grid;
- right-click → EDIT GUN;
- the PRESETS screen.

It works on the gun you clicked, in the stash or on the frame, out of a raid. In the armory modes it edits the loadout's
gun, as the Loadout screen does today.

**Layout** (mockup `03_gun_edit.jpg`):
- **Top bar:** GUN EDIT, the crumb (`INVENTORY / PRIMARY / AR-7 MAKO`) and the **preset bar**:
  `PRESET  MAKO · CQB ▾ · SAVE · SAVE AS · RENAME`, with a dot when the build differs from the loaded preset. BACK
  returns to the inventory with the gun as it now is.
- **The stage:**
  - The gun's real model with its fitted parts (the existing render-to-texture preview, `loadout/gun_preview.rs`).
    Drag turns it.
  - Six **slot callouts** on the gun's sockets: OPTIC, STOCK, MAG, UNDER, SIDE, MUZZLE (the six `attachments.ron`
    categories), each with the fitted part's name.
  - Clicking a callout, or one of the six slot cards under the stage, picks that slot.
- **The parts list** (right) for the picked slot. It shows only what fits this gun (`fits`):
  - NONE, for optional slots (`attachments.ron` `optional`: under, side, muzzle; a pistol's optic too).
  - Each fitting part, with its picture, its name and its tier, and where it is:
    - `×2 IN STASH`;
    - `FITTED` (on this gun);
    - `ON MAKO #2` (fitted to another gun in the stash). TAKE moves it, with a confirm if that gun is on the frame;
    - `NOT OWNED`, dimmed, with where it turns up, taken from `loot.ron` (for example "tool chests, L2 and up").
  - In the armory modes every part is available, and each shows its points instead.
  - Hovering a part previews its stats on the gun.
- **Stats:**
  - The bars show the gun's base value (a ghost) and the current value, with green and red deltas.
  - Rows: ADS time, climb (`recoil_v`), sweep (`recoil_h`), hip spread, sway, move speed, sprint to fire, reload, zoom
    and magazine size (the type's capacity, not the rounds in it).
  - Damage, fire rate and range are the gun's own and stay fixed.
  - Then the part's **effects** (`attachments.ron` `effects`, with NOT YET where promised), and the points (armory
    modes only).
- **The recoil shape:** the gun's real pattern (`recoil_patterns.ron`) drawn as its first 30 kicks. The base T is a
  ghost, and the current T is scaled by the stocks (the climb) and the grips (the sweep). Players see what a part does
  to the T.

## 12. Gun presets

- **What a preset is:** a gun id and one part per category, with a name of up to 12 characters (the same characters as
  today's preset names). It holds no magazine contents and no ammo.
- **Where:** `gun_presets.ron` in the config folder. There can be any number per gun.
- **Migration:** today's `loadouts.ron` `attachments` (each gun's last parts) becomes each gun's first preset, named
  LAST.
- **SAVE** overwrites the loaded preset. **SAVE AS** makes a new one (names are unique per gun). RENAME and DELETE are on
  the PRESETS screen.
- **LOAD** (the preset bar's ▾, a port's PRESET ▾, or the PRESETS screen):
  - **Armory modes** (team deathmatch, free-for-all, the range): the gun takes the preset's parts at once, within the
    points.
  - **Stash** (extraction): the preset is **filled from the stash**.
    - Each part is taken from loose parts first.
    - If TAKE FROM OTHER GUNS is on (off by default), a part can also come from guns lying in the stash. Parts are
      never taken from guns on the frame.
    - If the gun in the slot is a different gun, LOAD first finds that gun in the stash.
  - **Missing parts:** a preset whose parts are not all there shows `MISSING 2`, and the missing parts appear as
    hatched red chips (`T2 RAIL GRIP`, `T2 COMPENSATOR 5.56`).
    - LOAD then fits what it can and leaves the other slots as they are. A required slot keeps its part, or takes the
      default if it has none.
    - The preset stays marked until you own the parts.
- **Status on every preset card:**
  - READY: everything is in the stash;
  - MISSING n;
  - IN USE: this build is on a gun on the frame;
  - in the armory modes, the points it costs instead.

## 13. Kits (whole loadouts)

- **Kits are kept apart from gun presets.** A kit holds:
  - the frame;
  - the halo;
  - each of the three guns, as a gun preset (by name) or a build of its own;
  - the knife count;
  - the rig and the backpack;
  - each magazine pouch's magazine type and ammo type;
  - the MED and THROW sockets' items.
- **Not in a kit:** the backpack's contents. That space is for loot.
- **One kit works in every mode.** Each mode takes what it uses:
  - team deathmatch and free-for-all take the frame, the halo as its nearest tier, the guns with their parts, and the
    first pouch's ammo type, exactly as `LoadoutChoice::shaped` does today;
  - the range takes the guns, the per-magazine ammo and the halo;
  - extraction takes everything.
- **Where:**
  - `kits.ron` in the config folder. It replaces the presets in `loadouts.ron`, which it reads once to migrate them.
  - Today's A · RIFLE, B · LONG and C · MEDIC become the first three kits.
  - There can be any number of kits. The first three keep the keys 1 / 2 / 3 on the screen.
- **SAVE KIT** saves the frame as it is now. **EQUIP KIT:**
  - in the armory modes, it loads the kit at once, as today;
  - in extraction, it pulls everything from the stash and lists what is missing, with EQUIP WHAT I HAVE.

## 14. Data and save files

**New `game/assets/data/inventory.ron`.** It holds every number above:
- the sizes and stacks per item (or per category, with item overrides);
- the gun growth rules;
- the rigs;
- the backpacks;
- the containers' grids by type id;
- the link levels;
- the stash size and its growth;
- INCOMING;
- the timings: `search_s`, `search_per_cell_s`, `load_round_s`, `unload_round_s`, `fit_part_s`, `open_move_mult`, the
  disconnect grace;
- the starter stash;
- the scrap kits.

The data check refuses an unknown id, as the loot check does.

**`vetf_sim::inventory`** (new, engine-free, unit-tested):
- `ItemDef`: kind (Gun, Part, Mag, Rounds, Heal, Throw, Halo, Rig, Bag, Key, Salvage), size, stack.
- `Item`: uid, def, count, rotated, and its contents:
  - a gun's parts and magazine;
  - a magazine's ammo type and rounds;
  - a container's grid.
- `Grid`: placing, rotating, merging, splitting and fit checks.
- `Port`: HALO, PRIMARY, PRIMARY 2, SIDEARM, KNIFE, RIG, BACKPACK.
- `Inventory`: ports, bay, link pocket, the rig's pouches and sockets.
- `InvOp`: the operations, each validated by one function shared by the host and the client.
- `Loadout::from_inventory`: the life's `Loadout` from the inventory.

**Save files** (config folder, RON, versioned):

| File | Holds |
|---|---|
| `stash.ron` | version, next uid, stash rows, the items with their positions, INCOMING, the frame's equipment between raids, the link level and extract count, the pending raid record |
| `gun_presets.ron` | the gun presets |
| `kits.ron` | the kits (it reads `loadouts.ron` once to migrate) |

## 15. Netcode

**Authority:** the host owns every player's **raid inventory**. It is a host-side component, with the inventory, the
rig, the open container and the revision.
- Clients **predict** their own moves. Each operation applies locally at once, and the host acks or rejects it.
- A reject sends the full state back, and the client replaces its copy. A one-frame snap is fine for an inventory.
- All rule checks are one function in `vetf_sim::inventory`, run on both sides.

**Trust:**
- The stash lives on each player's PC, and the host **trusts the kit a player brings**. This is a friends game with
  no server.
- The host still **validates its shape**:
  - known ids, and nothing hidden (the Skink);
  - everything fits its grids and stacks;
  - parts fit their guns (`fits`);
  - magazines fit their pouches;
  - the link pocket is within the link level the player claims (at most 4).
- **Later (optional):** players already have ed25519 identity keys (`social/identity.rs`). The host could sign each
  raid receipt, and a stash could then be checked against its signed receipts. Question 6 asks about this.

**Messages** (`vetf_net`, protocol 33 → 34, all on the reliable channel):

| Message | Direction | What |
|---|---|---|
| `RaidKit` | client → host | The kit a player brings: ports, rig and contents, bay, link pocket. In extraction it replaces `LoadoutChoice` in `Hello` and `LoadoutUpdate`. |
| `InvOp { seq, op }` | client → host | Move (from, to, rotated), split (count), merge, drop, load rounds, unload, fit part, set pouch ammo, open container, close container |
| `InvAck { seq, rev }` / `InvReject { seq, reason }` | host → owner | The answer to each op |
| `InvState { rev, inventory }` | host → owner | The full inventory: at spawn, after a reject, after a reconnect |
| `InvPatch { rev, changes }` | host → owner | Changes the world made: a reload moved a magazine, a heal used a stack, a pick-up |
| `ContainerView { id, rev, items, searched }` / `ContainerPatch` | host → the players who have it open | A container or wreck: its grid and what this player has searched; then what changed |
| `RaidReceipt { raid, outcome, items }` | host → owner | At extract (everything carried), at death (the link pocket), at MIA. The client writes it into `stash.ron` and clears the pending raid. |

- **Privacy:** an inventory goes only to its owner and to whoever has its wreck open. Everyone sees what they already
  see today: the guns in hand and on the body, and the halo (and through it the weight class). The bag's size class is
  a proposal (section 5).
- **Bandwidth:** these messages are rare and small. A container holds at most 64 items, and nothing is sent each tick.

**How it fits `Loadout` and `LoadoutChoice`:**
- **Team deathmatch, free-for-all and the range don't change on the wire.** The ARMORY screen writes `LoadoutChoice`
  (weapon, mags, attachments, halo, primary2, sidearm, frame), and `LoadoutUpdate` / RESPAWN work as today.
- **Extraction:** the host builds the inventory from `RaidKit` and derives the life's `Loadout` from it with
  `Loadout::from_inventory`:
  - the guns come from the ports;
  - `armor_id` and `HaloSpec` come from the halo item;
  - `kit` comes from the MED sockets;
  - `throws` comes from the THROW sockets and the knife;
  - `mags` comes from the pouch magazines' `AmmoChoice` in order.

  It derives the `Loadout` again whenever a port, a pouch or a socket changes. Each gun's `WeaponState` keeps
  the rounds of the magazine in it. A reload swaps magazine items, so the rounds live in the items and the mag check
  reads them as an estimate.
- The HUD, the bots, the death recap and the halo drawing keep reading `Loadout` and need no change.
- A `LoadoutChoice` view of the inventory (frame, guns, parts, ammo) is kept for the lobby's player rows and the
  history.
- **Keys:** today's key bits (`ItemState::keys`) become key items in the inventory. A door's lock checks the inventory
  (bay, backpack, rig pouch grid or link pocket).

## 16. Rollout (each step playable)

1. **The new screen in the armory modes** (team deathmatch, free-for-all, the range):
   - the frame column with its ports, the middle column showing the mode's kit, and the ARMORY with points;
   - **GUN EDIT** with the stats and the recoil shape;
   - **gun presets** (save, name, load), with the migration from `loadouts.ron`.

   It sends the same `LoadoutChoice`. Playable: team deathmatch with the new screens. This is the user's request right
   away.
2. **Kits:** A / B / C become kits, with any number, SAVE KIT and the keys 1-3. Playable: switching kits in team
   deathmatch.
3. **Items and grids in `vetf_sim`, and the STASH screen** in the menu with the starter stash:
   - drag, rotate, stack, split, quick move, multi-select, TIDY, filters;
   - the rig, rings, bay, link pocket and backpack;
   - GUN EDIT on stash guns, and presets filled from the stash with MISSING.

   Playable: managing your stash. No raids yet.
4. **The extraction mode, first raid:**
   - `Mode::Extraction` and the kit leaving the stash, with the host owning the inventory;
   - loot spots spawning their rolls as items, and F opening a container grid;
   - extract → stash, and death → wreck plus the link pocket.

   Magazines are whole items here, and reloads take the next fitting pouch magazine. Playable: a raid on the
   extraction map.
5. **Rounds as items:**
   - loading and unloading;
   - estimates on magazines, and loose-round stacks (rough counts in a raid);
   - the Bison loading shells.
6. **Wrecks and the ground:**
   - looting dead frames;
   - the search sweep;
   - DROP, and picking up any item;
   - two players on one container;
   - disconnect grace and MIA.
7. **Free runs** (scrap kits, salvage), **link levels**, **stash growth**, INCOMING.
8. **Polish:**
   - keyboard and controller;
   - inventory sounds (pick up, drop, rotate, load a round, the scan sweep);
   - hover compare;
   - the bag size on the body.

Every step adds tests in the crates it touches:
- grid placement, rotation, merging and splitting;
- fit checks;
- `Loadout::from_inventory`;
- what survives a death;
- INCOMING overflow;
- preset fill and missing parts;
- the migration from `loadouts.ron`;
- round trips of the new messages.

## 17. Questions for the user

Each question has a recommendation, so "yes to all" works.

1. **The layout:** the frame on its stand with the ports around it (left), what you carry (middle), and the stash,
   container or armory (right). INVENTORY replaces LOADOUT in the main menu, the lobby and the ESC menu.
   *Recommended: yes.*
2. **Quick use = the rig.** The magazine pouches are the reload wheel, the MED ring is the heal ring (B), and the THROW
   ring is the throwable wheel (4). There are no number-key quick slots, because 1-3 draw guns and 4 is the throw
   wheel. *Recommended: yes.*
3. **Rounds:** magazines never show a count (only the estimate, except MAG CHECK: EXACT outside extraction). Loose
   rounds show their exact count in the stash, and a rough one (to the nearest 10) in a raid.
   *Recommended: yes.*
4. **The safe pocket is the LINK POCKET.** It is 1 × 2 → 2 × 2 → 3 × 2 → 3 × 3 as the link level rises with
   extracts (0 / 5 / 15 / 40), and guns, halos, rigs and bags never fit. *Recommended: yes.*
5. **The stash:** 10 × 40 to start, growing by 10 rows every 10 extracts up to 10 × 80 (later from the ship's storage),
   plus a starter stash on first launch. *Recommended: yes.*
6. **Trust:** the stash lives on each PC and the host trusts what a friend brings, after checking its shape. Signed raid
   receipts against tampering can come later if needed. *Recommended: yes, trust for now.*
7. **Container search:** items show one by one under a scan sweep (0.5 s + 0.1 s a cell), per player.
   *Recommended: yes (it adds tension); the alternative is instant.*
8. **In-raid gun fitting:** you can swap parts in a raid by dragging them onto a gun (1 s a part, the gun lowered), and
   the full GUN EDIT screen is out of a raid only. *Recommended: yes.*
9. **No carry weight:** the halo alone decides the weight class, and only bag and rig sizes limit what you carry.
   *Recommended: yes for now.*
10. **Free runs:** a random scrap kit; extracting brings the loot plus 1-3 salvage frame parts home; the scrap robot's
    link pocket is one size bigger than yours. *Recommended: yes.*

## 18. Not in this design

- Traders and money (the X3 Sluice Boat's price is still an open map question).
- Crafting, the hideout and the frame constructor's use of salvage.
- Insurance, durability and repairs.
- Quest items.
- Bots carrying looted kits.
- 3D models for the rigs and the three bag sizes.
