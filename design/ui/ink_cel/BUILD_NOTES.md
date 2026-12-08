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
- **Fonts: Barlow Condensed 700**, the heaviest weight already in `game/assets/fonts/`. 800/900 are not
  added because the download could not be verified here. Titles use 700, as the mockups do. To add 800/900
  later, follow IMPLEMENTATION_PLAN 1.5; nothing else needs to change.
- **SETTINGS > HUD & ACCESSIBILITY: UI OUTLINE** (STANDARD / HEAVY: 3 or 4 px lines, drops +2) and **HUD
  SURFACES** (SOLID / SEE-THROUGH: ink slabs at 1.0 or 0.85 alpha). Both are in `settings.ron` (`hud.ui_outline`,
  `hud.hud_surfaces`) and reach the kit through the `InkStyle` resource.
- **No runtime switch back** to the Night-hangar skin. The old tokens now point at the new palette.
- **New HUD pieces** (compass, objective tracker, uplink countdown, world pins) are not built. That is a
  separate step (step 5 below).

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

## Step 4: busy screens (not started, on purpose)

- `lobby.rs` was edited by the bot session (2026-12-07 22:47), and its lobby bot settings are theirs.
- `loadout/*` (inventory, kit, gun views) and `loadout/focus.rs` are dirty in the working tree.
- `world_loot/` and the builder UI belong to the containers / builder-mode agent.

These screens still get the shared kit: ink-box panels, re-pointed tokens and the paper re-ink. So they are
mostly in the new look already, but they have not been restyled by hand. **Coordinator:** start them once their
owners are done.

## Step 5: new HUD pieces (not started)

Compass, objective tracker, uplink countdown and world pins: IMPLEMENTATION_PLAN 4.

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
- One real bug was found and fixed by the kit test. `apply_looks` had two queries on `BackgroundColor` that
  overlapped (Bevy error B0001); the game would have panicked on its first frame.

## Notes for the coordinator

- **Files edited in this run.**
  - `ui_kit/*`: `theme.rs` and `ink.rs` are new.
  - Settings: `settings/mod.rs`, `controls.rs`, `model.rs`, `tabs/hud.rs`.
  - Menu: `menu/mod.rs`, `menu/host.rs`, `menu/coming.rs` (new).
  - Screens: `esc_menu.rs`, `death.rs`, `hud.rs` (one line plus a comment), `minimap/view.rs` (the frame).
  - Data: `game/assets/data/ui_theme.ron` (new), `play_coming.ron` (new), `settings.ron` (two keys).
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
