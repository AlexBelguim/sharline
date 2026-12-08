# MAG EXTENDER: a magazine-size upgrade for the battle royale

Status: proposed and built (DESIGN_DELTAS 102). The user's idea (DIRECTION_LOG 53): "maybe magazine size upgrade".

The battle royale has no magazines (DIRECTION_LOG 45, DESIGN_DELTAS 98). Each gun holds its own default magazine,
rounds lie loose in the inventory, and a reload tops the gun up from them. The MAG EXTENDER is the one way to make a gun
hold more.

## The item

- **MAG EXTENDER**, an original part: a spring-loaded base extension that clips under the gun's own magazine (or onto
  the end of a shotgun tube). It comes in three rarities. Each raises the gun's capacity by a share of its default
  magazine, rounded to whole rounds and always at least one:

  | id | rarity | share | Mako (30) | Wren (20) | Warden (5) | Bison tube (6) |
  |---|---|---|---|---|---|---|
  | `mag_ext_1` | Uncommon | +25 % | 38 | 25 | 6 | 8 |
  | `mag_ext_2` | Rare | +50 % | 45 | 30 | 8 | 9 |
  | `mag_ext_3` | Epic | +75 % | 53 | 35 | 9 | 11 |

  The shares live in `attachments.ron` (`extender`). The table is for this document only: the game never shows these
  numbers.
- A 1 x 1 item (`inventory.ron` `part_size`).

## Decisions

1. **It fits on a gun like an attachment.** It is a part (`ItemKind::Part`), dragged onto a gun in the inventory like
   any part (the Fit move). It rides on the gun item: a gun dropped, looted from a wreck or handed over keeps its
   extender and the rounds in it. One per gun; it takes no other part's slot. It is not a per-calibre upgrade the
   player carries, because a part on a gun is already a rule players know, and it keeps "this gun holds more" next to
   the gun.
   - It stays out of the loadout system: its `fits` list is empty, so the Loadout screen, the deathmatch points and
     `WeaponLoadout::resolve` never see it. Only the battle royale's own magazine (`inventory::gear` `loose_view`) reads
     it.
   - No model on the gun yet; an asset request is below.
2. **Taking one off or swapping it never loses or duplicates a round.** When a gun's capacity drops (a smaller
   extender swapped in, or one removed), the rounds past the new capacity go back to loose rounds of the gun's calibre
   and ammo, in the inventory (merged into stacks), else on the ground at the player's feet. A bigger one leaves the
   rounds where they are; the next reload fills the gun to its new capacity from loose rounds.
   - Today parts come off a gun only when another part takes their place (there is no "detach" move in the inventory
     screen), so an extender comes off when another extender is fitted. The removal rule is built and tested for when
     a detach move exists.
   - The weapon's own count and the gun item stay in step: the host writes back what the weapon did since the last
     read as a change on what the gun holds now (`read_loose`), so a swap in the same moment as a shot or a reload
     still adds up.
3. **Which guns:** every gun but those with heat (the LF-3 Lanternfish runs on heat, not a magazine you can extend)
   and those listed in `attachments.ron` `extender_never` (the GL-6 Bullfrog's cylinder). The SCRAP CLAW is melee and
   holds no gun. A gun that cannot take it refuses it ("IT DOES NOT GO THERE").
4. **No exact counts.** The extender's name and blurb are words ("about a quarter more rounds"), never numbers. The
   mag check reads the gun's new capacity, so its estimate (about full, about half...) stays an estimate. The optional
   exact-ammo setting (DIRECTION_LOG 18) is the only place numbers show, as before.
5. **Where players find it:** the battle royale lays it with its loot (`val_etf` `royale/loot.rs`): each spot laid in
   a match has a chance, by box type, to hold one (`battle_royale.ron` `extenders.chance`), and which one is a weighted
   pick (`extenders.pick`: 6 Uncommon, 3 Rare, 1 Epic). In a container it is part of the contents (rolled with them when
   the box is first opened); at a ground spot it lies with the ground loot. Rolled from the match's seed and the spot's
   id. Not from the `br_*` tickets: those no longer roll magazines (DESIGN_DELTAS 98), and the ticket files belong to the
   container work.
   - Chances: WEAPON CASE 30 %, AMMO BOX 20 %, SUPPLY CRATE 10 %, HIGH-TIER CASE 50 %, GROUND 2 %, GROUND with a gun 8 %,
     MEDICAL BOX none. About 33 over the whole map; a match fitted to 8 robots lays roughly a third of the map.
6. **Bots:** not built. BR bots do not loot the world; they draw `bots.finds`, which are put on their loadout, and a
   loadout cannot carry a part that fits no gun. Giving bots extenders would need a find that fits a part onto the gun
   in the bot's inventory: a follow-up if wanted.
7. **Outside the battle royale** (`loose_rounds: false`) it never drops: only the battle royale lays it. If one ever
   reaches a magazine inventory, it cannot be fitted, and it changes nothing.
