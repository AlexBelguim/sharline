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
- Turrets and troops (DIRECTION_LOG 62) are not part of the first version.

Mockup: `art/briefs/ship_vault/05_ship_page.png` (from `ship_page.html`; the numbers are examples).

## Where they are seen

1. **The Ship page** in Extraction, beside Raid and Quests: the isometric ship.
2. **Raid start:** the ship outside, and the drop pod leaving its seam, while the map loads.
3. **Death:** the link snaps back to the jar, then the list of what the safe pocket saved.

## How it works (proposal)

- **Squares.** Machines take whole squares (1x1, 2x2, 2x3). The user's rule that some buildings work better near each
  other (DIRECTION_LOG 62) works on squares too.
- **The jar** is the main building. Upgrading it opens more floor.
- **One number to balance: power.** Some machines make it, the others use it. If use is above what is made, the player
  picks which machines are off.
- **Loot comes in twice:** once to build or upgrade a machine or make a frame, and as fuel for the machines that make
  power.
- **Fuel burns per raid, not per hour.** Being away costs nothing, and there are no timers (DIRECTION_LOG 62).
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

## Build order

1. **Loot comes home.** Today an extracted player's loot is dropped when the raid ends: there is no saved stash. Save
   it, plus the safe pocket on death. Everything else depends on this.
2. **Material items** to find on Harbour Front (scrap, wire, boards, frame parts). None are in the loot tables yet.
3. **The Ship page:** the isometric floor, the jar, placing machines, power, the furnace and the frame constructor.
4. **The pocket press** and the recycler.
5. **The link antenna**, with the first weak-signal places on Harbour Front.
6. The ship at raid start and the jar on death.
