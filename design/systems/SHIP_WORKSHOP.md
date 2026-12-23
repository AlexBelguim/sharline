# The ship, the jar and a simple first workshop (plan)

**Status: partly decided (see "Alex's answer"), steps 1 to 3 of the build order built.** Alex, 2026-12-22: "the player is like a brain in a jar on a ship", the ship is
"similar to the vault in foundation", "do show the ship and the jar somewhere", and "start simple with just place to
create the frames, items for upgrades to link broadcasts and range etc, safe pocket space, but like the machines should
always need loot right?"

**What holds now (2026-12-23):** https://claude.ai/artifact/UqumNvUW3ie5tyQJd7JSNH has the current plan, with Alex's
answers. Where it and this file differ, it wins. Its build order step 1 is built:

- **Things are made over time, also while the player is away** (Alex: "items to get build when not active but maybe boost
  time when in raid"). Building and upgrading machines stays at once.
- The machines work six times faster while the robot is alive in a raid, and take on at most 12 hours of work.
- Fuel burns per hour of work, only while something is being made. This replaces "fuel burns per raid" below.
- The vial still and the ammo press, with recipes in `ship.ron`. Finished things wait in the machine to be collected.
- In a raid every fallen robot's wreck also holds its own scrap (`inventory.ron` `wreck_salvage`), and a destroyed
  machine's scrap (`machines.ron` `scrap`) lies beside it. Its other salvage (servos, sensor bars) is no item yet.
- `Stash::ship_wants` says what the ship still needs and how many: the jar's next level, every machine's next level and
  every machine not built yet, less what is in the stash.
- The time is the PC's own clock. Setting it forward cheats at most 12 hours at a time; the server fixes that later.
- The safe pocket's prices below are replaced by the plan's budget of points. Not built.

Concept pictures: `art/briefs/ship_vault/` (01 the ship, 02 the jar, 03 the workshop; local Krea2, seed 21).

## What the docs said before this

- The player is "a mind, not a body" working frames through a link from a ship (`design/LORE.md`). There was no brain and
  no jar. The jar is new, and fits: it stands where `FLEET.md` 3 puts the CRADLE.
- The Vault comparison is Alex's own from `FLEET.md` (top): a clean monolith that is bigger inside. It was never settled
  (question 2 there), and the older pick was a small tug (DIRECTION_LOG 23). This message is read as choosing the
  monolith. The shape is our own: one long slab folded like a sheet of paper, with a teal seam.
- The city/factory builder is DIRECTION_LOG 62: a base seen from above, resources only, no timers, turrets and troops.
  `FRAME_UPGRADES.md` and `ECONOMY.md` 5 hold the deeper workshop design.

## Alex's answer (2026-12-22)

"the ship art i like, but like the inside of the ship will be the factory/city builder righ? so this should be more like
in isometric style", "do we use squars or hexagons? squars prob easier", "the jar can be in the middle", "i dont think
we should like use belts", "we need that number of produciton to keep that machine and this machine working, so like more
like gallaxy life or clash of clans".

- **Decided:** the ship's outside; the inside is the builder itself, isometric, with the jar in the middle; no belts;
  machines run on a balance of production. So the builder is not a later step (this replaces the fixed hall view).
- **Not answered yet:** the free plain frame, link range's meaning, and the proposals below.
- Turrets and troops (DIRECTION_LOG 62) belong to the colonies, later.

Mockup: `art/briefs/ship_vault/05_ship_page.png` (from `ship_page.html`; the numbers are examples).

## Where they are seen

1. **The Ship page** in Extraction, beside Raid and Quests: the isometric ship.
2. **Raid start:** the ship outside, and the drop pod leaving its seam, while the map loads.
3. **Death:** the link snaps back to the jar, then the list of what the safe pocket saved.

**With the tutorial (Alex, 2026-12-22):** the intro plays before quest 1 and shows the brain in its jar on the ship from
the first second, so the Ship page is open from the start and nothing is hidden until quest 3. The intro's little machine,
the Greeter (the white capsule with the green eye in `02_jar_cradle.png`), hangs beside the jar on the Ship page too.

## How it works (proposal)

- **Squares.** Machines take whole squares (1x1, 2x2, 2x3). The user's rule that some buildings work better near each
  other (DIRECTION_LOG 62) works on squares too.
- **The jar** is the main building. Upgrading it opens more floor.
- **One number to balance: power.** Some machines make it, the others use it. If use is above what is made, the player
  picks which machines are off.
- **Loot comes in twice:** once to build or upgrade a machine or make a frame, and as fuel for the machines that make
  power.
- **Fuel burns per raid, not per hour** (no time locks, Alex 2026-12-22). Being away costs nothing.
- **Out of fuel** stops the machines. Nothing is lost or broken.
- A plain frame is always free, even with no power, so nobody gets stuck.
  It is not the scrap robot: that one is a broken-down robot already lying on the surface, and the player's mind links
  into it there (Alex, 2026-12-22). See free runs in the build order.

| Machine | Power | Does |
|---|---|---|
| Furnace | makes 10 | Burns scrap |
| Coil | makes 3 | Burns wire and batteries |
| Frame constructor | uses 6 | Builds frames from loot: the other three frames, restyled as upgraded versions of the white one (the robot thread designs them) |
| Link antenna | uses 4 | Link range: how deep into shielded places a frame works |
| Pocket press | uses 3 | A bigger safe pocket, a box at a time (below). `inventory.ron` still has fixed sizes by extracts: 1x2, 2x2, 3x2, 3x3 |
| Recycler | uses 2 | Breaks unwanted loot into parts |

All numbers are placeholders for a data file.

## What limits the builder (2026-12-22)

Alex: "how do we limit stuff, like harder to get raid items? that only dorp on highly guarded or contested maps? areas?
power upgrades? because i dont wnat to have time locks".

- **Decided:** no time locks. So nothing on the ship runs on the clock, and fuel burns per raid.
- **Proposal:** three limits, each with its own job.
  - **Rare parts** decide which level you can reach.
  - **Power** decides how much runs at once.
  - **The jar's level** decides how much floor there is, and no machine can be above the jar's level.
- No limit on how many of one machine you build (DIRECTION_LOG 62): floor and power already do that.

While only Harbour Front is shown, danger means areas inside it. The areas are the loot tiers L1-L4 its
`STORY_LAYOUT.md` already has. Later maps can add their own parts.

| Jar level | Floor | Needs, besides common loot | Where it drops | Opens |
|---|---|---|---|---|
| 1 | 8 x 8 | nothing | anywhere (L1: the road, the staff side) | Furnace, coil, frame constructor |
| 2 | 10 x 10 | **Machine parts** | L2: freight shed, yard, Block B, the ship's deck; wrecked robot enemies | Pocket press, recycler, level 2 machines |
| 3 | 12 x 12 | **Control cores** | L3: the bonded store's cages, the harbour master's office, the ship's office | Link antenna, level 3 machines |
| 4 | 14 x 14 | **Beam coil** and the **boss part** | L4: BERTH 0; the boss, THE STEVEDORE | Level 4 machines |

- **Power upgrades** follow the same table: a better furnace or coil needs its level's part.
- **Control cores, beam coils and the boss part do not fit in the default safe pocket** (Alex, 2026-12-22: "at the
  default size for sure after updgrad maybe not"). You have to carry them out alive, which is what makes those areas
  contested. An upgraded pocket may fit them: see "The safe pocket, box by box".
- **The boss is not in every raid** (35 % is proposed in `CANON.md`), so level 4 asks for one boss part, not several.
- **The boss part** is the WINCH CORE (working name): the glowing amber cylinder caged in the boss's chest. Alex has not
  approved the name or the boss design yet.
- Part names, sizes and counts are placeholders in data (`inventory.ron` `materials`, `loot_boxes.ron` `salvage_*`).
  Scrap, machine parts, control cores and beam coils are in the game; the boss part is not yet.

## The safe pocket, box by box (2026-12-22)

Alex: "maybe when we upgrade the safepockets the more boxes that share a side of the added one the more it cost?"

- **Alex's idea:** boxes are added one at a time, and one that touches more of the boxes you have costs more.
- **Proposal, the price:** a box costs 1, plus 3 for each side it shares after the first. The player picks where it goes;
  it has to touch the pocket. The unit is a loot item the press uses (not named yet).
- **The order does not matter.** Any order of adding the same boxes costs the same, so nobody can buy a shape in a
  wrong order or find a cheaper trick. A price that rises faster per side would lose that.

| From the default 1x2 to | Boxes | Price in all | Holds |
|---|---|---|---|
| a line of 4 | 4 | 2 | small things only |
| 2x2 | 4 | 5 | a control core (2x2) |
| a line of 6 | 6 | 4 | small things only |
| 3x2 | 6 | 10 | a beam coil (3x2) |
| a line of 9 | 9 | 7 | small things only |
| 3x3 | 9 | 19 | the boss part (3x3) |

- **The risk:** the best small loot (halo cores, 1x1, 16 to a stack) fits a cheap line as well as a block. So the press's
  level also limits the number of boxes: 4, 6, 9 (placeholders).
- **Moving a box** to another place costs only the difference, so a shape is never a mistake for good.
- **To build it:** the pocket is a rectangle in the code today, so its grid needs a shape. Part sizes are placeholders.

## Space upgrades and colonies (2026-12-22)

Alex, on the three limits: "yes could work this way we could add space upgrades but, like also we where planning on
being able to create colonis right, after we do clear quest on plannets?"

- **Decided:** the three limits (rare parts, power, floor), and floor as something you upgrade. The exact tiers in
  the table above are still a proposal.
- **Space upgrades (proposal):** the jar's level sets the most floor you can have. Between levels, extra pieces of floor
  are bought one at a time with loot.
- **Colonies were planned**, as bases: DIRECTION_LOG 61 (a base on a planet, mining it after a site is cleared) and 62
  (seen from above, resources only, turrets, troops). `FLEET.md` 4-9 is the design: clear a mission's site, claim it,
  land a base there. Nothing is built.
- **Later stage.** The ship comes first. To leave room for colonies, the floor, machines and power are written as one
  builder that takes a site (its size, its main building, its allowed machines), and the ship is its first site.

### What colonies are for: shield fluid and ammo (idea, 2026-12-22)

Alex: "like maybe the shield fluid and bullets needs some material you can in the mid to late game farm on planets".

- **Proposal, by vial tier:** white and blue fluid and standard ammo are made on the ship from common harbour loot,
  always. Violet and gold fluid and the armour-piercing tiers need a planet material too.
- **They also need a part from a raid**, so a colony makes the good supplies steadier and never replaces raids.
- **You can still find** violet and gold vials and good ammo in raids, so a player with no colony is not shut out.
- **Changes an older proposal:** `FLEET.md` 11 says bases never make anything that helps in a fight. With this idea
  they supply the material, and the ship still makes the item. If Alex keeps the idea, that rule is rewritten.
- One material for fluid and one for ammo, from different planets, would give a reason for a second colony.

## Build order

1. **Loot comes home** (built 2026-12-22: `vetf_sim::inventory::haul`, `val_etf::stash`). Raids from the menu save what
   the player found to `stash.ron` in their config folder: everything on an extract, only the safe pocket on a death or
   when time runs out. The free kit they started with is not saved, and what they use up comes off that kit first.
   Not yet: a screen for the stash, its size limit, a bigger pocket from extracts, and taking stash items into a raid.
   Quitting in the middle of a raid saves nothing, the safe pocket included. A teammate's free kit, dropped and picked
   up by another player, counts as found.
2. **Material items** on Harbour Front (built 2026-12-22): scrap (1x1, 10 to a stack), machine parts (2x1), control
   cores (2x2) and beam coils (3x2), each with a model and an icon. They lie loose at 24 places (`hf_mat_*` in the map's
   `loot.ron`), in raids only. A place gives its own tier's material or a lower one: beam coils only in Berth 0. Not
   yet: the boss's part, parts from wrecked robots, materials inside containers, and materials on other maps.
3. **The Ship page** (built 2026-12-23: rules in `vetf_sim::site`, numbers in `ship.ron`, page in `menu/ship.rs`, pictures
   from `assets/ship/build_ship.py`): the isometric floor, the jar and its four levels, power, and placing, moving,
   turning, upgrading, switching and taking down the furnace, the coil and the frame constructor. The ship is saved in
   `stash.ron`. Fuel burns after each raid, and the next load is taken out of the stash by itself. Taking a machine down
   gives back all it cost but its fuel (a choice of ours, not Alex's yet). When power is short, the machines built first
   get it. Not yet: the frame constructor builds nothing, the coil burns scrap (there is no wire or battery item), jar
   level 4 asks for no boss part, and a machine looks the same at every level.
4. **The pocket press** and the recycler.
5. **The link antenna**, with the first weak-signal places on Harbour Front.
6. The ship at raid start and the jar on death.
7. **Free runs** (planned for after step 1; Alex has not confirmed building them yet): the player links into a
   broken-down scrap robot already on the surface, with a random poor kit and nothing of their own at risk. When it
   extracts, the loot beams up and the robot is broken down into 1-3 frame parts for the frame constructor
   (DIRECTION_LOG 30 and 61). The tutorial's quest 4 needs it. The UI thread makes its button.
8. Later: colonies on planets, with the same builder.
