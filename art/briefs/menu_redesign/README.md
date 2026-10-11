# Menu redesign: three directions (DIRECTION_LOG 28)

The user's brief: "we should update the hub right with the new theme and styling, frame selection in loadout and new
better design", and "like with thumbnails for the map etc". These are mockups only. Nothing is built until the user
picks a direction.

Every direction has the same four screens and the same content:
- **Main menu:** the nav, the player's frame standing in the scene, and the frame's plate with its passive and
  colourways.
- **HOST GAME:** the registry's maps as cards. Each card shows its thumbnail, name, modes, player count and planet,
  with a tag where the map has one (WIP, TEST). The Next map card shows the INCOMING state used for a map whose files
  are missing. Under the maps are the map's own modes as cards, and on the right are the host settings with CREATE
  LOBBY.
- **The lobby:** the map's card, the host's match settings (mode, variant, mag check, score limit, snapshots, bots),
  and the two teams. Each player row shows the frame's portrait, the frame's name and weight class, and BOT and HOST
  tags.
- **LOADOUT, frame picker:**
  - **Frame cards:** STANDARD, REARVIEW, HOVER, WORKFRAME, SCREENFACE and LANTERN, with SOON, IN THE WORKS and LOCKED
    states.
  - **Turntable:** the picked frame with its colourway swatches and four turn views.
  - **Details:** the frame's stats, passive and ultimate, then the rest of the kit (primary, sidearm, grenades).

![overview](_overview.jpg)

| Direction | Look | Files |
|---|---|---|
| **A · Workshop panels** | Light, like the robots' own shells: off-white panels with charcoal trim and corner bolts, teal optic accents, a sunny painted workshop. Friendly and readable, the most "toy-like". | `A_workshop/{main,host,lobby,loadout}.jpg` |
| **B · Night hangar** | Dark slate glass panels with cut corners, a teal optic glow on what is picked, a dark hangar with a drop ship. The closest to a Valorant-like menu; thumbnails and robots pop off it. | `B_hangar/...` |
| **C · Colourway stencil** | Bold industrial: slate plates, safety-yellow hazard trims and stencil numbers on the cards, a freight yard at dusk. The accent can follow the picked frame's signature colours (R6: olive and teal). | `C_colourway/...` |

## Recommendation

**B (Night hangar), with two pieces from C.**
- **Why B:** the dark base lets the painted map thumbnails and the frame portraits carry the colour, as in the
  game's painted style. Teal is the robots' optic colour, so the "picked" glow ties the UI to the frames. It also sits
  well over a match (the ESC menu, the lobby over the map), where a light UI (A) glares and fights the scene.
- **From C:** the per-frame accent (the LOADOUT stage and the frame plate tinted with the picked frame's colourway)
  and the stencil index numbers on the map cards, which help keyboard and controller picking.
- **A** would suit a lighter, more playful game. It is the safest for readability, but it competes with the bright
  thumbnails.

## What is real and what is a stand-in

- **R6 (REARVIEW)** is the game's own model, `game/assets/characters/r6/r6.glb` from the robot agent's worktree. It
  was rendered in Blender (`_src/render_frame.py`) as a hero, a portrait and four turn views, on its idle pose. The
  idle holds an imaginary gun, so the hands are raised.
- **The other frames** are their concept portraits, cropped from `art/briefs/player_robots/_P_lineup.jpg`. They will
  be swapped for renders of their models as each frame is built, starting with C3.
- **Map thumbnails:**
  - The game's own thumbnails are used for Extraction and Wervik.
  - Showhome, Showhome v3, Showhome v3 full and the Gun range had only greybox shots (Showhome v3 and v3 full shared
    one), so painted thumbnails were generated with Krea2 for them (`_src/gen_menu.py`).
  - The originals are kept in `_src/img/map_*_game.jpg` for comparison.
  - The game still uses its own `game/assets/ui/maps/*.jpg`. If the user likes the painted ones, they can replace
    them.
- **Backdrops:** one painted backdrop per direction, generated with Krea2 (`_src/gen_menu.py`; prompts ask for no
  robots, no text and no people). The frame's render goes over the backdrop.
- **Content:** the map list, modes, player caps, frame passive, lobby settings and the kit are the game's current data
  (`maps.ron`, `frames.ron`, the lobby). The names in the team lists are made up.

## Building it in Bevy (after the pick)

- Everything here maps to bevy_ui:
  - cards are `ImageNode` thumbnails under a node with a border;
  - the glow is a `BoxShadow`;
  - the turntable is the loadout's existing render-to-texture preview (`loadout/gun_preview.rs`), aimed at the frame's
    model.
- **Cut corners (B) and hazard stripes (C)** need a small 9-slice image each: bevy_ui has no clip-path or repeating
  gradients.
- **LOADOUT on the main menu:** the main nav shows it here. Today LOADOUT opens only from the lobby and the ESC menu
  (DIRECTION_LOG 17), so this is a proposal the user should confirm.

## Rebuilding

```
python _src/prep.py <repo> <scratch>      # gathers the pictures into _src/img/
python _src/build.py <repo>               # writes _src/out/*.html, renders the JPGs with headless Chrome/Edge
```

- `render_frame.py` (Blender, headless) renders a frame's glb.
- `gen_menu.py` claims the shared GPU flag and generates the Krea2 pictures on ComfyUI at 127.0.0.1:8188. Its scratch
  path is the session's.
