# Inventory, gun edit and presets: mockups (DIRECTION_LOG 29)

The design is `design/systems/INVENTORY.md`. These are mockups only. Nothing is built until the user approves.

They use the menu redesign's **B · Night hangar** style (`art/briefs/menu_redesign/`) with **C's per-frame accent**:
- REARVIEW (R6) tints the stage and the frame's highlights olive;
- WORKFRAME (C3) tints them safety yellow.

The two screenshots the user showed were mood only. The layout here is our own:
- the robot on a service stand with its gear **ports** around it;
- the quick slots drawn as **rings**, because they are the game's own wheels;
- the stash, a container or the armory in one right-hand column.

![overview](_overview.jpg)

| Mockup | What it shows |
|---|---|
| `01_inventory_stash.jpg` | **The lobby before an extraction raid.** REARVIEW's ports (halo, guns with EDIT and their preset, rig, backpack, knife) and the rig: magazine pouches 1-6, the MED ring (heal ring, B), the THROW ring (4) and the rig pouch. Then the bay, the link pocket (link level 2) and the backpack. The stash shows filters, TIDY, FILL MAGS, a hover card (Volt Line), a split popover and two CTRL-selected magazines. |
| `02_inventory_raid.jpg` | **In a raid,** over the world (the self-storage site), on WORKFRAME with its yellow accent. A weapon case (L4) is half searched under the scan sweep. The DM-4 Heron is being dragged from it onto the empty PRIMARY 2 port, which lights up. There is a magazine being loaded, a split popover with a rough count, NEARBY (a wreck and things on the ground), and new loot marked in the satchel. |
| `03_gun_edit.jpg` | **GUN EDIT** for the Mako CQB build: callouts on the six sockets, the slot cards, and the parts that fit the under rail with where each one is (in the stash, fitted, not owned, on another gun). Also the stats against the default build, and the Mako's real recoil T scaled by the parts. |
| `04_presets.jpg` | **Gun presets** with their statuses (in use, ready, missing n with hatched chips and where to find the parts) and **kits** (A · RIFLE, B · LONG, C · MEDIC), kept apart. |
| `05_inventory_armory_tdm.jpg` | **The same screen in team deathmatch:** the ARMORY instead of the stash, one halo tier on the mode's core, one ammo type for the six magazines, the mode's locked kit and the points (7 / 8). |

## What is real and what is a stand-in

- **Real models, rendered in Blender** (`_src/render_items.py`, Blender 5.2, EEVEE, transparent background):
  - the R6 and C3 frames (`game/assets/characters/`);
  - every gun, assembled from its base GLB with its parts on the named sockets as `weapon_models.ron` has them;
  - every part and magazine shown;
  - the throwing knife;
  - the backpack and weapon-case props.
- **Flat stand-in icons** (drawn in `build.py`) where no model exists:
  - the healing items, the throwables (except the knife) and the loose rounds;
  - the keys and the rigs;
  - the halo items, which show their core's ring shape (Mender twin, Volt crown, Phase open, Bulwark hex), a tier pip per arc in the halo spec's tier colours, and the weight class.
- **Backdrops:**
  - the hangar backdrop comes from the menu redesign;
  - the raid backdrop is the self-storage brief's open-unit painting (`art/briefs/extraction_sites/self_storage/open_unit.png`).
- **Data:**
  - names, fits, part stats and blurbs come from `attachments.ron`;
  - the Mako's numbers come from `weapons.ron`, and its recoil T from `recoil_patterns.ron`;
  - halo presets and tiers come from `armor.ron`, and the team deathmatch points from `rules.ron` `deathmatch_loadout`;
  - the weapon case's contents are from its table (`storage_locked`, `loot.ron`);
  - the stash's contents, the presets and the kits are made up for the picture.
- **No exact ammo count on any gun or magazine.** Magazines show the mag check's estimate words and the window level.
  Loose rounds show exact counts in the stash and rough ones (~40) in a raid (INVENTORY.md section 6).

## Rebuilding

```
git lfs checkout game/assets/models/weapons game/assets/props/containers   # if the GLBs are LFS pointers
"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P _src/render_items.py -- <repo>/game/assets <scratch>/renders
python _src/prep.py <repo> <scratch>/renders      # trims the renders into _src/img/, copies the backdrops
python _src/build.py <repo>                       # writes _src/out/*.html, renders the JPGs with headless Chrome/Edge
python _src/build.py <repo> --only=03             # one screen
```

No Krea2 was used, and the GPU flag was not claimed.
