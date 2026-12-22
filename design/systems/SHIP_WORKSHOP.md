# The ship, the jar and a simple first workshop (plan)

**Status: partly decided (see "Alex's answer"), nothing built.** Alex, 2026-12-22: "the player is like a brain in a jar on a ship", the ship is
"similar to the vault in foundation", "do show the ship and the jar somewhere", and "start simple with just place to
create the frames, items for upgrades to link broadcasts and range etc, safe pocket space, but like the machines should
always need loot right?"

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

**With the tutorial (proposal, waiting for Alex):** the ship, the jar and the Ship page stay hidden until tutorial quest 3
is done, the ship picture at raid start included. Quest 3 ends with the harbour boss killing the player, who wakes up in
the jar. It needs that wake-up scene, and one item in the safe pocket that survives the death.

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

| Machine | Power | Does |
|---|---|---|
| Furnace | makes 10 | Burns scrap |
| Coil | makes 3 | Burns wire and batteries |
| Frame constructor | uses 6 | Builds frames from loot |
| Link antenna | uses 4 | Link range: how deep into shielded places a frame works |
| Pocket press | uses 3 | A bigger safe pocket: 1x2, 2x2, 3x2, 3x3 (`inventory.ron` has the sizes, by extracts today) |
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
- **Control cores, beam coils and the boss part do not fit in the safe pocket.** You have to carry them out alive, which
  is what makes those areas contested.
- **The boss is not in every raid** (35 % is proposed in `CANON.md`), so level 4 asks for one boss part, not several.
- **The boss part** is the WINCH CORE (working name): the glowing amber cylinder caged in the boss's chest. Alex has not
  approved the name or the boss design yet.
- Part names, sizes and counts are placeholders for data. None of these items exist in the game yet.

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

1. **Loot comes home.** Today an extracted player's loot is dropped when the raid ends: there is no saved stash. Save
   it, plus the safe pocket on death. Everything else depends on this.
2. **Material items** to find on Harbour Front (common loot and the parts in the table above). None are in the loot tables yet.
3. **The Ship page:** the isometric floor, the jar, placing machines, power, the furnace and the frame constructor.
4. **The pocket press** and the recycler.
5. **The link antenna**, with the first weak-signal places on Harbour Front.
6. The ship at raid start and the jar on death.
7. Later: colonies on planets, with the same builder.
