# The ship, the jar and a simple first workshop (plan)

**Status: a proposal, nothing built.** Alex, 2026-12-22: "the player is like a brain in a jar on a ship", the ship is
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
  It comes after this workshop. `FRAME_UPGRADES.md` and `ECONOMY.md` 5 hold the deeper workshop design.

## Where they are seen

1. **A Ship page in Extraction**, beside Raid and Quests: the hall with the jar in it and the machines around it.
   It is one fixed view with machines to click, not a ship to walk (DIRECTION_LOG 27).
2. **Raid start:** the ship outside, and the drop pod leaving its seam, while the map loads.
3. **Death:** the link snaps back to the jar, then the list of what the safe pocket saved.

## The first version: three machines

| Machine | Makes | Needs |
|---|---|---|
| **Frame constructor** | Frames. A lost frame is gone, so you build the next one. | Loot |
| **Link antenna** | Link range: how deep into shielded places (holds, basements) a frame works before the signal fails. | Loot, more each level |
| **Pocket press** | A bigger safe pocket: 1x2, 2x2, 3x2, 3x3. | Loot, more each level |

- Paid at once, no timers.
- **One exception to "always needs loot":** a plain frame is always free, so nobody gets stuck. Better frames cost loot.
- The pocket sizes are already in `inventory.ron`, but there they grow with the number of extracts (DIRECTION_LOG 30).
  This plan makes them cost loot instead.
- Link range does not exist in any doc. Its meaning here is a proposal.
- All costs go in a data file.

## Build order

1. **Loot comes home.** Today an extracted player's loot is dropped when the raid ends: there is no saved stash. Save
   it, plus the safe pocket on death. Everything else depends on this.
2. **Material items** to find on Harbour Front (scrap, wire, boards, frame parts). None are in the loot tables yet.
3. **The Ship page** with the jar and the frame constructor.
4. **The pocket press.**
5. **The link antenna**, with the first weak-signal places on Harbour Front.
6. The ship at raid start and the jar on death.
7. Later: the base builder.
