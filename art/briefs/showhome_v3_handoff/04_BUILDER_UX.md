# The in-game builder: how it should feel (the user's direction, 2026-10-10)

The user wants a builder that works **like a creative mode**: browse props by category, keep favourites on a
hotbar, place them fast, copy what is already in the world, move, rotate and scale it with an on-screen gizmo,
paint the ground and add decals. It must **not be a Minecraft clone**: no blocks, no Minecraft look or UI art. It
uses our own UI kit and our own data. It builds on what exists:
- `build_editor.rs` and `build_editor_ui.rs` (F8, the fly camera, the palette, snapping, undo/redo, save);
- `vetf_sim::build_mode`;
- `build_mode.ron`;
- the brief `art/briefs/showhome_rebuild/02_BUILD_MODE.md`, whose data rules all still hold: placements and
  proposals, deterministic collision, the user owns `placements.ron`, every number lives in data.

## 1. The prop browser, by category
- **Opening it:** one key (e.g. **Tab** or **E**) opens a full-screen browser over the paused editor view.
- **Tabs:** one per catalog category: buildings, clutter, containers, fences, furniture, garden, utilities,
  vehicles, worksite. The extra tools get tabs too: foliage, markers (spawns, extracts, loot, clips), decals and
  ground materials.
- **The grid:** a grid of thumbnails with names, plus a search box.
  - Render the thumbnails in-engine once, from the catalog GLBs, and cache them (not checked in).
  - A prop with variants (colour, open or closed, lootable) shows them as small swatches under its tile.
- **Getting a prop out:** click a tile to put it in the active hotbar slot, or drag it onto any slot.

## 2. The hotbar
- **The bar:** 9 slots along the bottom of the screen.
  - Keys **1–9** pick a slot, and the mouse wheel steps through them while nothing is being dragged.
  - The active slot is what the next click places.
- **What a slot holds:** a prop or tool *with its settings*: variant, scale, last rotation, lootable/decor and
  the open state. A slot can also hold a decal or a ground material, which turns the cursor into that brush.
- **Copying from the world:** **middle-click** a placed item to copy it into the active slot with all of its
  settings. This is the fastest way to say "another one of those".
- **Saving it:** the hotbar is saved per user, in the editor's own settings file, not in the map.

## 3. Placing
- **The ghost:** the active slot shows a see-through preview under the cursor that stands on the surface it hits.
  It turns red where it would intersect solid collision.
- **Mouse:** **left click** places, **right click** selects, **Delete** removes.
- **Rotating while placing:** hold **R** and move the mouse, or tap R for one snap step.
- **Modes:**
  - **Snap to grid:** the position snaps to the grid (0.1 / 0.25 / 0.5 / 1 m) and the yaw to the angle step
    (5 / 15 / 45 / 90°). Steps and defaults come from `build_mode.ron`.
  - **Free:** no grid. Hold **Shift** to go free for a moment, or toggle it.
  - **Stand on surface** (default) or **free standing**: the item keeps its height and floats, for wall shelves,
    signs and stacking. Toggle it with one key.
- **Fast building:** keep the mouse button held and drag to place a row at the grid step, for fences and kerbs.
  Fence runs keep using the existing run props.

## 4. The gizmo on a selected item
- **The handles:**
  - **Move:** three axis arrows (x east red, y north green, z up blue) plus plane handles.
  - **Rotate:** three rings.
  - **Scale:** handles that stay within the prop's allowed range (`min_scale`–`max_scale`; hedges resize on each
    axis).
- **Switching handle:** one key per handle (e.g. **G** move, **R** rotate, **T** scale) or a small toolbar.
- **World / local:** **L** toggles world and local axes.
- **Snapping:** every handle snaps to the grid and angle steps when snap is on. Shift drags free.
- **Typed values:** a small panel shows the exact position, yaw and scale. Typed numbers apply on Enter.
- **Several items at once:** box-select or Ctrl+click. The gizmo then moves, rotates and copies the group around
  its centre. **Ctrl+C / Ctrl+V** copy and paste.

## 5. Ground painting and decals (new scope: the user asked for it)
- **Ground materials:**
  - A brush (radius and strength on the mouse wheel with Ctrl) paints the materials of `02_MAP_MATERIALS_SPEC.md`
    onto the ground: lawn, verge weeds, soil, gravel, compacted gravel, asphalt, paving, packed dirt, mud tracks,
    construction sand.
  - Store it as a paint layer over the map (a blend mask per material at about 0.25 m per texel) in the editable
    data. The ground shader blends it over the authored ground.
  - The `phys` material under a point follows the strongest paint, so footsteps and bullet impacts match.
- **Decals:**
  - A decal tab: oil stains, cracks, tyre marks, mud splashes, paint drips, road markings, puddles and leaves.
  - Make the decal art locally with Krea2 or Qwen (no text, no logos, no red cross).
  - A decal projects onto whatever is under the cursor, with rotation, scale and opacity. It saves as a placement
    and can be selected and moved like a prop.
- **Edits from Blender:** the authored kit stays the base. Paint and decals are layers on top, so re-exporting
  from Blender never wipes them.

## 6. "Note to Claude": send a request from inside the builder
- **Writing a note:** while building, **F9** opens a small text box.
  - The user types what they want changed: "make this hedge taller", "this street needs more clutter" or "wrong
    texture here".
  - **Enter** sends the note and **Esc** cancels.
- **Sending:** the game writes one folder per note to `game/builder_inbox/<map>_<YYYYMMDD-HHMMSS>/`, which git
  ignores. It holds:
  - `screen.png`: the game view without the editor UI, at full resolution;
  - `screen_ui.png`: the same frame with the UI and the selection;
  - `note.json` with:
    - `text`;
    - `map`;
    - `time`;
    - `camera`: the position (world frame and design frame: metres, x east, y north, origin SW), yaw, pitch and
      fov;
    - `cursor_hit`: the position, the normal, and the item and prop id under the crosshair, if any;
    - `selection`: the ids, prop ids and transforms;
    - `placements_hash`;
    - `tool`;
    - `hotbar`.
- **Receiving:** the lead Claude session watches that folder. It reads the note and the screenshots, makes the
  change (as a proposal in `placements.proposed.ron`, or in code or art), and writes `reply.json` into the same
  folder: `{ "state": "done" | "question" | "working", "text": "..." }`.
- **In the builder:** a small notes list shows each note with its thumbnail and the reply text. Clicking a note
  flies the camera back to where it was written. Proposals from a reply appear through the existing
  accept/reject flow.
- **Privacy:** never write the Windows user name or any absolute user path into `note.json` (repo-relative paths
  only).

## Order of work
1. The browser with categories and thumbnails, plus the hotbar and middle-click copy.
2. Ghost placing with the snap and free modes.
3. The gizmo with move, rotate and scale, multi-select, and copy and paste.
4. Note to Claude (the inbox folder plus `reply.json`).
5. Ground painting.
6. Decals.

Keep every step playable and keep the existing tests green. Add tests for:
- the snapping maths;
- the gizmo maths (drag along an axis, rotation steps, scale clamping);
- the hotbar copy of an item's settings;
- the paint-layer save/load round trip;
- the `note.json` contents (no absolute user paths).

The user playtests: do not run long live sessions.
