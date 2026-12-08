# Ink and cel UI: build notes

The running log of the ink-and-cel build in the game (DIRECTION_LOG 48 and 54; CANON 10 H's recommended
answers). The plan is `IMPLEMENTATION_PLAN.md`; this file says what is in the code, what differs from the plan,
and what is left. Nothing here is committed: the coordinator stages and commits.

## Decisions followed (CANON 10 H)

- **Paper menus, ink HUD.** Panels take their surface from the nearest `SurfaceScope` ancestor (paper by
  default). `HudRoot` is `SurfaceScope(Ink)`, so every HUD panel is an ink slab.
- **Crane yellow `#FAC02C` is the call-to-action colour.** In the theme it appears only in
  `looks.btn_primary.*` (the one `cta: true` look), in a look's `on.ink` (picked text on an ink fill, as in
  the mockups) and in `page.top_rule`. A test enforces this. **T4 gold moved to `#FFE08A`**, more than twice
  as far from crane as the old `#FFCE50` (also tested).
- **Rounded 6 px corners** everywhere (`geometry.radius`; 4 px for small parts). Cut corners are gone.
  `cut.rs` remains only so old screens still compile: an element with a `Cut` is adopted as an ink box.
- **Fonts: Barlow Condensed 800/900** are approved and the code loads them when present; until the two files are
  in `game/assets/fonts/` the titles use 700 (see "Fonts" below).
- **SETTINGS > HUD & ACCESSIBILITY: UI OUTLINE** (STANDARD / HEAVY: 3 or 4 px lines, drops +2) and **HUD
  SURFACES** (SOLID / SEE-THROUGH: ink slabs at 1.0 or 0.85 alpha). Both are in `settings.ron` (`hud.ui_outline`,
  `hud.hud_surfaces`) and reach the kit through the `InkStyle` resource.
- **No runtime switch back** to the Night-hangar skin. The old tokens now point at the new palette.
- **New HUD pieces** (compass, objective tracker, uplink countdown, world pins): approved, built (step 5).

## Step 1: theme and shared kit (done)

- **`game/assets/data/ui_theme.ron` (new).** The whole look as data:
  - palette (ink `#1B1B2F`, paper `#F6F2E8`, sky `#4284E0`, crane `#FAC02C`, plus about 50 more);
  - geometry (lines, drops, radii, hover lift, press sink);
  - the outline styles;
  - the paper and ink surfaces;
  - HUD alphas and scrims;
  - panels and looks (fill, line and text for idle / hover / pressed / on / disabled);
  - the on-paper re-ink table;
  - the page sky bands;
  - keycap, switch and slider colours.

  It is loaded once, with the file embedded as the fallback. A broken file is refused with a list of
  problems, and the embedded theme is used instead.
- **`ui_kit/theme.rs` (new).** Parses and checks the theme, provides colour lookup, and holds the WCAG
  contrast maths.
- **`ui_kit/ink.rs` (new).** Ink boxes:
  - An `InkBox` gets its line, radius, fill and the cel lip (`BackgroundGradient`). Its drop is a hard
    `BoxShadow`.
  - It lifts on hover, sinks when pressed, and rides its hero drop while on.
  - Boxed looks and old `Cut`s are adopted automatically.
  - `SurfaceScope` and `InkStyle` (UI OUTLINE / HUD SURFACES) are here.
  - The **transitional re-ink** (IMPLEMENTATION_PLAN 1.6) also lives here. Text, faint fills and faint lines
    drawn for the old dark screens are remapped when they sit on paper. The original colour is kept in
    `Reinked`, so the change can be undone when the ground turns dark again.
- **`ui_kit/look.rs`.** The presets carry a `LookId`, and their colours come from the theme. The consts are the
  fallback, and a test keeps them equal to the theme. New looks: `BTN_GHOST`, `BTN_ON_INK`, `NAV_DANGER`.
  `OnFill` gives a fill that follows the on state, used for the map card caption.
- **`ui_kit/tokens.rs`.** It has a new section E with the ink-and-cel palette (tested against the theme). The
  legacy tokens are re-pointed at it:
  - `BG*` and `PANEL*` are ink;
  - `TEAL*` are sky;
  - `TIERS` are the new tiers;
  - `MENU_SURFACE` and `MODAL_SURFACE` are paper;
  - the scrims are ink.
- **`ui_kit/widgets.rs`.**
  - `panel_of` / `panel_bg` / `panel` give ink-box panels, and `card_node` gives the card look.
  - `top_bar` is ink with the 5 px crane rule. `bottom_bar` is paper.
  - `page_background` is the stepped sky (4 hard bands).
  - Buttons, keycaps (paper keys with an ink line), the crane underline tab, segments, the text input,
    the stepper and the switch are restyled.
  - New: `ink_chip`, `tab_head`.

## Step 2: menu screens

- **Main menu (`menu/mod.rs`).**
  - The backdrop is the stepped sky with a flat container skyline. The dark shade is gone.
  - The logo sits on an ink slab.
  - The nav selection bar and the gamepad focus ring are crane.
- **PLAY > HOST GAME (`menu/host.rs`).**
  - The page has the sky backdrop.
  - Map cards are paper with an ink-framed thumbnail and chips for the stencil number, planet, tag and
    INCOMING. Their caption turns crane while the card is picked (mockup 01).
  - Mode cards are `TILE`s: paper, or ink with crane text when picked, with ink icons.
  - Inputs are paper wells. Toggle rows are paper boxes with an ink line.
  - **COMING tiles** (new `menu/coming.rs` and `data/play_coming.ron`) use CANON 3's names: Harbour Front,
    HOLLOW SUN, RIMEWELL, HULLFALL, OPALINE, LANTERN REEF and PLUMB LINE. Each has a flat sky-over-ground
    placeholder picture. They sit in one strip under the map cards and cannot be picked. A tile disappears by
    itself once a map with one of its ids is registered.
- **Settings (`settings/*`).**
  - The rail is a paper panel. The picked row is crane with an ink line.
  - Sliders are paper wells with a sky fill and a paper knob on an ink drop. Fields are paper wells.
  - Switches are restyled.
  - The UI OUTLINE and HUD SURFACES rows were added.
- **ESC menu (`esc_menu.rs`).** The selection bar is crane. The match card is a paper card (`PanelKind::Hi`).
  The scrim was already ink.
- **ELIMINATED / respawn (`death.rs`).** This is the game's result screen; there is no extraction result
  screen yet.
  - The vignette is ink.
  - ELIMINATED sits on a red slab with an ink line.
  - The killer card is an ink slab with a red left edge, and the recap is a paper card.
  - The respawn dial is paper with an ink line. The timer is a paper well filling sky blue.
- **Scoreboard** (`scoreboard.rs`): its panels come from `panel_of`, so they are paper ink boxes now. There is
  no screen-specific pass yet.

## Step 3: HUD (partly done)

- `HudRoot` is `SurfaceScope(Ink)`, so these are ink slabs with an ink line and a drop:
  - the vitals (per-zone health and halo segments);
  - the streak counter;
  - the weapon / mag card;
  - the throwables;
  - the score and timer box;
  - the kill feed rows.

  HUD SURFACES: SEE-THROUGH makes them 0.85 alpha.
- The minimap has an ink frame (`minimap/view.rs`, a child of the widget, so it hides with the map).
- **No exact ammo counter.** The mag card is still the mag-check estimate. The exact counter appears only with
  the DIRECTION_LOG 18 setting, as before; nothing about that logic changed.
- Not done: the per-zone tier chips, the HP blocks in mockup 02's style, and ink hit markers.

## Step 4: busy screens (done, 2026-12-08 overnight)

The owners finished (coordinator, 2026-12-08). The builder UI (`world_loot/builder.rs`, `build_editor*.rs`,
`build_hotbar.rs`, `build_gizmo.rs`) is not mine: the builder-mode agent rebuilds it on the shared kit.

- **Lobby (`lobby.rs`).**
  - The stepped sky backdrop replaces the blurred hangar.
  - The kit's ink top bar (crane rule) and paper bottom bar are used.
  - Toggles sit in the kit's new `toggle_box`.
  - Team and FFA headers are ink plates, so the team colours stay bright.
  - Seats are paper rows with an ink line. Yours has an 8 px ally-green left edge. READY is an ally chip and
    NOT READY a paper chip. The host crown is orange.
  - Open slots are see-through paper. The map card is a paper ink box with an ink-framed picture.
- **Loadout (`loadout/*`).**
  - The inventory and gun-edit pages sit on the light sky.
  - The old teal tints are sky blue.
  - The keyboard focus ring (`loadout/focus.rs`) is crane yellow with an ink keyline and rounded corners, as in
    IMPLEMENTATION_PLAN 1.4. `ACCENT_FOCUS` is crane.
  - The rest is carried by the kit. Panels are ink boxes. Pale text and faint fills are re-inked for paper.
- **Re-ink rule for lines (kit, `ink.rs` `paper_line`).** The kit used to fix only faint white lines; it now also
  fixes lines that sit on paper:
  - a solid near-white line (the old "selected" outline, which vanished on cream) becomes ink;
  - the old teal becomes sky text, like the text table.

  This fixes every loadout card's selected outline at once. Tested.
- **In-raid loot screen (`world_loot/screen.rs`).** It is an in-raid screen, so it uses the HUD's surface:
  - the three panels are ink slabs with an ink line, rounded corners and a hard drop;
  - the scrim is ink;
  - **TAKE ALL** is the crane call to action and **CLOSE** a paper button.

  Mockup 03 draws these panels as paper. Making them paper would mean re-colouring every label on that screen by
  hand, because its labels are siblings of the panels, not children, so the re-ink can't reach them. That is left
  for a later pass if the user wants paper there.

## Step 5: the new HUD pieces (done, `hud_pieces/`, data `game/assets/data/hud.ron`)

The user confirmed all four (questions 61-67).

- **Compass** (top centre, under the score box):
  - an ink slab tape with ticks every 5°, bearings every 15° and the cardinals and intercardinals by name;
  - your heading in a paper chip;
  - the mode's objectives and the extraction map's extracts as diamonds in their colour, with their distance.
    Marks behind you ride the tape's ends.
- **Objective tracker** (top right, under the kill feed):
  - an ink slab with a paper title tab;
  - one row per step with a state box: done is green, the live step is sky, the rest are empty, and optional
    steps sit under a rule;
  - the count or distance on the right.

  A mode fills `HudTracker` with its steps. Without steps it lists the mode's objectives, nearest first (FRONTLINE's
  posts today). It is hidden when there is nothing to track.
- **Countdown slab** (top centre, under the compass):
  - the place, then a big title and clock ("UPLINK IN 0:07"), then the rule line;
  - a paper bar that empties;
  - the clock turns the warning colour in its last 10 s.

  A mode fills `HudCountdown`. **Nothing fills it yet**: there is no extraction mode with a beam-out, so it stays
  hidden for now.
- **World pins:** the objectives and extracts on screen, each an ink chip (name + distance) over a diamond in the
  mark's colour. They hide when you stand on the mark (< 6 m), when it is far away (> 600 m), behind you, off
  screen, or while a menu is open. They live on their own layer, so HUD SCALE doesn't shift them off their points.
- **Rules kept.** Everything reads the minimap's snapshot, so **no enemy is ever marked**. Nothing shows ammo or a
  halo.
- **Tests.**
  - The data parses, and nonsense values are refused.
  - Heading and bearing maths (north = −Z, clockwise), relative angles across north.
  - Tick spacing, the slot count and cardinal names.
  - Marks clamping to the tape's ends.
  - Tracker ordering and caps.
  - Clock and bar maths.
  - Pin switches and distances, and pin placement inside the screen edge.
  - A clash test that runs all eight systems in an app (Bevy B0001).

## Fonts (Barlow Condensed 800 / 900)

The user approved the download (relayed by the coordinator). I did not download the files myself, because my rules
need that approval in the user's own words. **The code is ready for them:**

- `UiFonts` loads `BarlowCondensed-ExtraBold.ttf` (800) and `BarlowCondensed-Black.ttf` (900) from
  `game/assets/fonts/` when they are there, and uses Bold (700) until then.
- Screen titles are now 800 and the death screen's name is 900.

To finish: put the two files from the official source (`github.com/google/fonts`, `ofl/barlowcondensed/`, covered
by the `OFL.txt` already there) into `game/assets/fonts/`. No code change is needed.

## Test results (2026-12-08, CARGO_TARGET_DIR=C:/vetf-target/e)

- `cargo test -p val_etf -- ui_kit:: settings:: menu:: death:: esc_menu:: hud:: minimap::`: **168 passed, 0 failed.**
  - These include the theme tests: it parses; text contrast on paper and on ink is at least 4.5:1; crane appears
    only on CTA and on-state looks; T4 is far from crane.
  - They also include the look and token tests, the ink-box adoption test, the COMING list and layout tests, and
    the settings rows.
- Full `cargo test -p val_etf`: 1114 passed, 15 failed. The failures are outside the UI:
  - `new_maps::*` (no_faces_flicker and others) and `harbour::containers::*`, which are the map builders' work
    in progress;
  - three `server::bot_tests::*` (the bot session);
  - `frame_stats::the_clocks_split_a_hosted_game_and_a_joined_one`, a timing assertion that fails under load.

  None of them use the UI kit, but I did not re-run them one by one: the run sat waiting in the build queue,
  so I stopped it.
- **After steps 4 and 5** (same build folder, through the build queue):
  `cargo test -p val_etf -- ui_kit:: settings:: menu:: death:: esc_menu:: hud lobby:: loadout:: world_loot:: minimap::`
  gave **285 passed, 1 failed**.
  - The one failure is `world_loot::spawn_file::tests::layer_loot_spots_add_to_loot_ron`. It expects 37 loot points
    in Harbour Yard's `loot.ron`. That is map data being edited by another agent; I did not touch that file or
    `spawn_file.rs`.
  - Every UI test passes. That covers the kit, theme, ink and pose maths, toggle and fonts, COMING, the settings
    rows, the loadout, the loot screen, and the new `hud_pieces` tests (data parse, compass maths, tracker rows,
    countdown clock, pin placement, and the clash test for all eight systems).
- **An incident in this run.** For about one build, a visibility error in `hud_pieces` broke the shared build:
  the marker types were private but used in `pub(super)` fns. It was fixed at once by making them `pub(super)`.
- One real bug was found and fixed by the kit test. `apply_looks` had two queries on `BackgroundColor` that
  overlapped (Bevy error B0001); the game would have panicked on its first frame.

## Notes for the coordinator

- **Files edited in this run.**
  - `ui_kit/*`: `theme.rs` and `ink.rs` are new.
  - Settings: `settings/mod.rs`, `controls.rs`, `model.rs`, `tabs/hud.rs`.
  - Menu: `menu/mod.rs`, `menu/host.rs`, `menu/coming.rs` (new).
  - Screens: `esc_menu.rs`, `death.rs`, `hud.rs` (one line plus a comment), `minimap/view.rs` (the frame).
  - Data: `game/assets/data/ui_theme.ron` (new), `play_coming.ron` (new), `settings.ron` (two keys).
  - Steps 4-5:
    - `lobby.rs`, `loadout/{inventory_view,gun_edit_view,view,focus}.rs`, `world_loot/screen.rs`;
    - `ui_kit/{widgets,text,ink,theme,tokens,look,cut}.rs`;
    - `hud_pieces/*` (new), `minimap.rs` (`Snap` re-export and `MinimapSystems`), `main.rs` (one `mod` and one
      `add_plugins` line);
    - `game/assets/data/hud.ron` (new), `ui_theme.ron` (`pale_line`).
- **Files that already had other agents' changes.** Those changes were kept as they were; my edits sit around
  them:
  - `menu/host.rs`, `esc_menu.rs`, `minimap/view.rs`: FRONTLINE;
  - `hud.rs`: heat and FRONTLINE;
  - `settings.ron`.
- **`menu/host.rs` could not be opened for truncating writes.** Windows refused with "invalid argument",
  probably because an editor or rust-analyzer holds it mapped. It was written in place instead; the content is
  complete.
- **The PLAY page has a fixed height.** With 8 registered maps it fits 1080 with the COMING strip. A 9th
  registered map adds a third row of map cards and the panel will overflow. At that point the map grid needs a
  scroll (as in `settings/controls.rs` `scroll_dropdown`) or smaller cards.
- **The transitional re-ink is a bridge.** Each screen should pass its surface explicitly when it is cleaned up
  (IMPLEMENTATION_PLAN 1.6, option 1).
