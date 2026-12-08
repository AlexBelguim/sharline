# Ink and cel UI: implementation plan

Status: **being built** (the user said yes, DIRECTION_LOG 54; CANON 10 H's recommended answers). What is in the code
and what is left: `BUILD_NOTES.md`. This plan moves the real Bevy UI
to the look in `UI_STYLE.md` and the mockups in `png/`, with as little churn as possible. It also stays clear of
the sessions that are editing `hud.rs`, `lobby.rs` and `loadout/` right now.

## 0. Why this is cheaper than it looks

The look is already centralised in `game/crates/val_etf/src/ui_kit/`:

| File | What it owns | Ink-and-cel change |
|---|---|---|
| `tokens.rs` | const colours, CSS-to-linear alpha correction | new token section (§1) |
| `look.rs` | `Look` / `Looks` presets (idle, hover, pressed, on, disabled colours) | re-skin the presets; add lift and drop |
| `widgets.rs` | `panel_of(PanelKind)`, `button()`, `top_bar`, `bottom_bar`, `page_background`, `card_node`, `art_cover` | re-skin bodies, same signatures |
| `cut.rs` | cut-corner 9-slice masks | stop using; delete once nothing calls it |
| `text.rs` | `UiFonts`, `Face`, the `TextRole` type scale, `thicken_dark_ink` | add the heavy weights; remap text on paper |
| `icons.rs` | `Icon`, `Shape`, `Art` PNGs | new glyph set (two layers), new art |

Usage today:

| API | Uses | Files |
|---|---|---|
| `button()` | 86 | 20 |
| `PanelKind::` | 50 | 15 |
| `panel()` | 31 | 13 |
| `panel_of` | 20 | 15 |
| `Cut::` | 24 | 7 |
| `BackgroundGradient` | 26 | 12 |
| `TextShadow` | 12 | 6 |
| `BoxShadow` | 7 | 3 |
| `TEAL` (all variants) | 192 | 39 |

Most screens build from these helpers. If the helpers' bodies change and their signatures stay, most screens
change look with **zero edits**. `ui_kit/` has no uncommitted changes, so phases 0 and 1 cannot conflict with the
other sessions.

**No runtime skin switch.** The tokens are `const`, and a switch would mean turning every token into a resource
lookup: about 400 call sites. The "switch back" is git: phases 0 and 1 are one branch, and each screen in phase 2
is its own commit. See decision 8.

## 1. Phase 0: the kit (`ui_kit/` only, no screen changes)

Each step is one loadable commit (`ui_kit: …`) and keeps `cargo build` and `cargo test` green.

### 1.1 Tokens
New section **E "ink and cel"** in `tokens.rs`. A separate `theme.rs` would also work, but `tokens.rs` is where
people look. The values come from `src/ink.css` and UI_STYLE §2:

- **Inks:** `INK #1B1B2F`, `INK_2 #272A42`, `INK_3 #3B3F5C`, `INK_4 #555A7A`.
  `INK` is the sRGB of `ink.ron`'s outline colour, so UI lines and world lines are the same ink.
- **Papers:** `PAPER #F6F2E8`, `PAPER_2 #ECE6D6`, `PAPER_3 #DCD4C0`, `CONCRETE #BEBAAE`, `ASPHALT #626878`,
  `SLATE #76849C`.
- **Sky:** `SKY #4284E0`, `SKY_2`, `SKY_3`, `SKY_4`, `SEA #2CA8B6`.
- **Crane:** `CRANE #FAC02C`, `CRANE_HI`, `CRANE_DEEP`. Crane is the one call-to-action colour.
- **Accents:** `TEAL_PAINT #2C9C90`, `CORAL #E86C56`, `ORANGE #EE9834`.
- **Gameplay:** `ALLY #3DDC97`, `ENEMY #FF4F5E`, `HP_DMG`, `HEAL`, `T1..T4`, `R_COMMON..R_LEGEND`.
- **Text:** `ON_PAPER = INK`, `ON_PAPER_MID #565B70`, `ON_PAPER_LOW #676A7B`, `ON_INK = PAPER`,
  `ON_INK_MID #AEB2C6`, `ON_INK_LOW #7A7F99`.
- **Scrims:** `SCRIM_INK` (INK at .74) and `SCRIM_MODAL` (INK at .60). These are the only translucent new
  tokens, so they are the only ones that need the existing alpha correction.
- **Geometry:** `LINE 3.0`, `LINE_THIN 2.0`, `LINE_HEAVY 4.0`, `DROP 4.0`, `DROP_SMALL 3.0`, `RAD 6.0`,
  `RAD_SMALL 4.0`.
- **Rarity:** `Rarity::colour()` lives next to the tokens. It maps `vetf_sim::loot::Rarity`, which has no UI
  colour today.

Two notes:
- Keep the old tokens for now: screens still use them until phase 2. Add `#[deprecated]` only at the end of
  phase 2, so the warnings guide the clean-up and do not flood the other sessions' builds early.
- Gameplay numbers stay in RON. Colours have always been code-side tokens here. If the user wants them tunable,
  `ui_theme.ron` is a later, separate step.

### 1.2 Ink surfaces (`ui_kit/ink.rs`, new)
The outline needs no 9-slice. Bevy 0.19's UI node already draws everything:

```rust
pub enum Surface { Paper, Ink }

/// A rounded box with an ink line, a hard drop and the cel lip.
pub fn ink_box(surface: Surface, node: Node) -> impl Bundle {
    // Node { border: UiRect::all(px(LINE)), border_radius: BorderRadius::all(px(RAD)), ..node }
    // BackgroundColor(PAPER | INK_2)
    // BorderColor::all(INK)            (on Ink: INK as well, so the slab reads on bright maps)
    // BoxShadow(vec![ShadowStyle { x: px(DROP), y: px(DROP), blur: px(0), spread: px(0), color: INK }])
    // BackgroundGradient: hard-stop lip; paper shade at the bottom, a lit lip at the top on Ink
    // Surface marker, so text helpers and the remap know what they sit on
}
```

- `ink_box_flat(...)` is the same box with no drop, for rows and cells inside a card.
- `tab_head(text, crane: bool)` is the ink tab that sits on a card's top edge (`.tabhead` in the mockups).
- One `BoxShadow` with `blur: 0` gives the hard drop. This is the cheapest path: no textures, no extra
  entities, and no 9-slice scaling seams.
- If phase 1 shows that the `blur: 0` edge aliases on rounded corners, set `blur: 0.5`. Do not switch to a
  texture.

### 1.3 Looks: lift and drop
Extend `Look` with `lift: f32` and `drop: f32`, so the hover/pressed motion of UI_STYLE §7 comes from data:

- **hover:** a 2 px lift through `UiTransform` translation, drop 4 → 6;
- **pressed:** sinks 2 px, drop 4 → 1;
- **disabled:** hatched fill, ink at 40 %, no drop.

The existing look system already swaps colours by state. It also writes `UiTransform` and the first
`BoxShadow` entry. Default 0, so every existing preset is unchanged until it is re-skinned.

### 1.4 Focus ring (gamepad)
Today there are three focus implementations: `loadout/focus.rs` (`Focusable`, `FocusRing`), `menu/mod.rs`
(`FocusTarget`, `FocusRing`) and `hub/console/mod.rs`. Add **one** `ui_kit::focus`:

- A `Focused` marker is set by whichever navigation owns the screen.
- A system writes the ring as two extra `BoxShadow` entries: CRANE spread 4, then INK spread 7. A `BoxShadow`
  is a `Vec`, so the ring stacks on the drop without extra nodes.
- Do **not** migrate `loadout/focus.rs` and `menu/` in phase 0, because both are dirty or in active use. They
  move to the shared ring in phase 2, when their owners are done.

### 1.5 Fonts
- Add **Barlow Condensed ExtraBold (800) and Black (900)** to `game/assets/fonts/`. They are from the same OFL
  family, and the `OFL.txt` that is already there covers them. They need downloading from the Barlow release
  (Google Fonts / GitHub `jpt/barlow`), so the user should approve the download (decision 4).
- `text.rs`: `display: [Handle<Font>; 5]` and clamp 500..900. Fonts are `include_bytes!`, so there are no
  asset-path changes. The new `TextRole`s are `Stamp` (EXTRACTED / ELIMINATED, 104 px, 900) and `Hero` (h1,
  800).
- Helper `ink_drop_text()`: one `TextShadow { offset: (2, 2), color: INK }` for paper text on sky and photo
  backdrops. Bevy allows one `TextShadow` per text entity. That is enough for the drop. The fully outlined stamp
  is done as a pre-rendered image (`ui/stamps/*.png`) and not with stacked text entities.
- Without the new weights everything still works: 700 is used, as in the mockups.

### 1.6 Text on paper
Today's screens assume dark panels, so most text is pale. Once a panel turns to paper, pale text vanishes.
There are two ways to handle this:

1. **Explicit (target):** `TextRole::on(Surface)` picks `ON_PAPER*` or `ON_INK*`. Screens pass the surface.
   This is clean, but every text spawn has to change.
2. **Transitional remap (phase 1):** a system modelled on `thicken_dark_ink`. When a text's nearest `Surface`
   ancestor is `Paper`, it maps the old pale text tokens to the paper ones (`TEXT_HI → INK`,
   `TEXT_MID → ON_PAPER_MID`, `TEXT_LOW → ON_PAPER_LOW`, `TEAL → TEAL_PAINT`). It runs only on `Added<Text>`
   and on changed parents, so it is cheap.

   Exact-colour matching is fragile: a screen that mixes its own colour slips through. The remap therefore logs
   unmatched pale colours under paper in debug builds, and that log is the phase-2 to-do list.

### 1.7 Icons
The new glyphs are two layers: a flat fill tint plus an ink keyline, as in `src/icons.js`.

- Generate them with the existing raster tool (`ui_raster.cjs`) from SVGs to `ui/icons/*.png`. The same `Icon`
  enum is used, so only the files change.
- **Item art** is rendered from the item models through the cel shader and the ink pass, not drawn by hand. That
  is a local-session asset job (`art/`, `tools/`); see phase 3.

### 1.8 Tests (`ui_kit`)
- Contrast: every text-on-surface pair in UI_STYLE §2 is ≥ 4.5:1. The only exception is the large-text pairs,
  which are ≥ 3:1. The table is computed from the tokens, so a later tweak that breaks contrast fails the test.
- `ink_box` builds a node with border `LINE`, radius `RAD`, and a drop with `blur == 0`.
- Focus ring: adding `Focused` gives three shadow entries, and removing it gives back one.
- Rarity has a colour for every variant, and no two rarities are equal.
- The look state machine: hover lifts, pressed sinks, disabled has no drop.

## 2. Phase 1: re-skin the shared helpers (still `ui_kit/` only)

Same signatures, new bodies. After this phase most screens look ink-and-cel with no screen edits.

| Helper / preset | Becomes |
|---|---|
| `panel_of(Base / Hi / Flyout / Result)` | paper `ink_box` |
| `panel_of(Popover)` | paper tooltip (`ink_box`, `LINE_THIN`, `DROP_SMALL`) |
| `panel_of(Killer)` | ink slab with an `ENEMY` tab head |
| `panel_of(Menu / Modal)` | paper `ink_box` over `SCRIM_MODAL` |
| `BTN` | paper, ink line, drop |
| `BTN_PRIMARY` | crane, ink text |
| `BTN_DANGER`, `BTN_DANGER_SOLID` | coral outline / coral fill |
| `BTN_ALLY` | ally fill, ink text |
| new `BTN_GHOST` | no fill, ink text, underline on hover |
| `TILE`, `CARD` | paper card; selected = crane tab head + 4 px ink line |
| `SEG`, `TOGGLE`, `CHIP`, `LIST_ROW` | per UI_STYLE §5 (seg on = ink with paper text; chips flat with ink line) |
| `NAV`, `NAV_QUIT`, `NAV_DANGER` | ink-text looks re-pointed at `ON_PAPER_*` / `ON_INK_*` by surface |
| `top_bar` | ink bar with the crane rule under it |
| `bottom_bar` | hint bar on paper |
| `page_background` | stepped flat sky (4 bands, hard stops) |
| `art_cover` | keeps the image, adds the ink frame |
| `card_node` | `ink_box_flat` |

Notes:
- `page_background`'s `(x, y, stops)` arguments become unused. Keep the signature and ignore them, so its 4
  callers (`gun_edit_view`, `inventory_view`, `settings/mod`, `social/ui/mod`) do not change.
- `Cut::*` callers keep compiling: `cut.rs` returns "no mask" for every cut. Rounded corners come from
  `border_radius` (decision 3). Remove `cut.rs` at the end of phase 2.

**Check:** `cargo build`, `cargo test`, then a screenshot checklist for the user. The user does the
playtesting; agents do not run the game.

## 3. Phase 2: screens, clean files first

Each screen is one small commit. It swaps raw colours for tokens, passes `Surface`, swaps the per-screen focus
for `ui_kit::focus`, and removes the remap's warnings for that screen.

**Wave A: files that are clean today** (no other session in them):
1. `settings/mod.rs`, `settings/controls.rs`, `settings/keybinds.rs`, `settings/tabs/*`. Exception:
   `tabs/video.rs` and `model.rs` are dirty, so wait for those two.
   - This is also where the two new options go: `UI OUTLINE` (STANDARD / HEAVY → `LINE` 3 or 4, drop 4 or 6, a
     resource read by `ink_box`) and `HUD SURFACES` (SOLID / SEE-THROUGH → slab alpha 1.0 or 0.82).
   - Both are new `settings.ron` keys. `settings.ron` is dirty too, so the keys land with wave B.
2. `death.rs` (result screen, the ELIMINATED stamp, the killer card)
3. `first_run.rs`, `radial.rs`, `world_loot/screen.rs` (the loot container card from mockup 03)
4. `social/ui/*` (except `presence.rs`, which is dirty), `range/menu.rs`
5. `screens.rs`, `scoreboard.rs` (if clean by then)

**Wave B: files other sessions are editing now.** Start each one only after that session has merged. Rebase,
then make the small edit.
- `menu/mod.rs`, `menu/host.rs`, `menu/copy.rs`: PLAY page and map cards (mockup 01). The map cards read
  `hub/maps.rs` `thumbnail`, so new thumbnails are assets (§5).
- `lobby.rs`, `esc_menu.rs`
- `loadout/*`: inventory, halo cores, kit and gun views (mockup 03). Its `focus.rs` moves to `ui_kit::focus`
  here.
- `hud.rs`: vitals become an ink slab with tier chips and HP blocks; the weapon slab; the kill feed; the hit
  markers.
- `minimap/view.rs`

Rules for wave B:
- Never `cargo fmt --all` and never `git add -A game`. Format and stage only the files this step touched.
- If a file is still dirty from another session when its turn comes, skip it and leave the remap to carry it.
  It looks right on paper already, it is just not clean code yet.

## 4. Phase 3: new HUD pieces and art (after the user says yes to them)

These are new widgets. They are not re-skins, so each one gets its own design check:

| Piece | Where | Data |
|---|---|---|
| Compass (heading tape, markers) | `hud/compass.rs` (new) | a new `hud.ron` (none exists yet): px per degree, width, marker kinds |
| Objective tracker (ACT · steps · optional) | `hud/objectives.rs` (new) | campaign/PvE objective state; same list as `MinimapObjectives` |
| Uplink / extract countdown slab | `hud.rs` extract section | existing extract timer |
| World pins (objective, extract beam, ping) | `hud/pins.rs` (new) | existing marker sources |
| Hit markers in ink colours | `render/hit_fx.rs` | colours from tokens; sizes and timings stay in `feel.ron` |
| Minimap in flat paints | `minimap.ron` colours + regenerate with `make_minimaps` | `make_minimaps.rs` is dirty: wait |

Rules for all of the pieces:
- **No exact ammo counters.** The weapon slab shows the mag-check estimate words (FULL … EMPTY) and a fuzzy
  gauge. Only the DIRECTION_LOG 18 setting shows an exact count, in the same slot.
- **No halo over players.** Shields are read from the hit flash only.
- **SCAN stays off.** Nothing in this plan adds a scan read-out.

## 5. Assets (local session only: `art/`, `assets/`, `tools/`)

Cloud sessions must not do these. Code steps that need them say so in their PR.

- Barlow Condensed 800 and 900 TTFs (download needs the user's yes).
- The glyph icon set as PNGs (from the SVGs in `src/icons.js`, via `ui_raster.cjs`).
- Item icons rendered from models through cel + ink (Blender or an in-engine capture).
- Map card thumbnails for the PLAY grid:
  - Harbour Yard and Harbour Front can come from the existing harbour views.
  - The six new maps keep the flat placeholder art in `src/img/` until those maps exist.
- Stamps as images: EXTRACTED, ELIMINATED, LINK LOST.
- Retire `Art::MenuHangar`, `HangarBlur`, `MakoDark`, `HudStreet` when nothing uses them. They are the dark
  Night-hangar look.

## 6. Risks

| Risk | What to do |
|---|---|
| Other sessions are in `hud.rs`, `lobby.rs`, `loadout/`, `menu/` | Phases 0-1 touch only `ui_kit/`. Wave B waits for them to merge. Small per-screen commits. |
| `TEAL` (192 uses, 39 files) means "accent" in some places and "teal" in others | Rename to `ACCENT` only screen by screen in phase 2. Do not search-and-replace across the crate. |
| Pale text vanishes on paper | The transitional remap (§1.6) with its debug log, then explicit `Surface` per screen |
| `thicken_dark_ink` now matches a lot more text (ink on paper is dark) | Re-tune its threshold, or limit it to text on `Surface::Ink`. Covered by a test. |
| `BoxShadow` with `blur: 0` aliases on rounded corners | `blur: 0.5`; the user checks it in the screenshot pass |
| Shadow cost: hundreds of item cells, each with a drop | Cells inside a card use `ink_box_flat` (no shadow). Only cards, buttons and slabs get drops. |
| Bright maps eat light HUD text | The HUD uses ink slabs (`INK_2` vs asphalt 2.52:1, plus the ink line). `HUD SURFACES` defaults to SOLID. |
| T4 gold vs crane yellow | They sit close: T4 `#FFCE50`, crane `#FAC02C`. Decision 2. |
| The CSS alpha correction machinery | Leave it alone. The new opaque tokens bypass it; only the scrims use it. |

## 7. Leave alone

- The 3D hub and console (off since DIRECTION_LOG 27), including `hub/console/*` and its own focus ring.
- The launcher: it has its own identity (DIRECTION_LOG 39).
- The range holo boards (world-space, not UI).
- The world shaders and harbour code: `cel.wgsl`, `render/ink.rs`, `ink.ron`, `harbour_art.ron`. The UI matches
  them; it does not change them.
- Every gameplay number in `game/assets/data/`.
- The old `design/ui/mockups/` (kept as the history of the Night look).

## 8. Order and size

| Step | Files | Rough size | Conflict risk |
|---|---|---|---|
| 0 kit | `ui_kit/*` (+1 new file), fonts | ~600 lines + tests | none |
| 1 helpers | `ui_kit/widgets.rs`, `look.rs`, `text.rs`, `cut.rs` | ~300 lines | none |
| 2A clean screens | settings, death, first_run, radial, world_loot, social, range menu | ~30-80 lines each | low |
| 2B dirty screens | menu, lobby, esc_menu, loadout, hud, minimap | ~50-150 lines each | wait for merges |
| 3 new HUD pieces | 3 new hud modules, hit_fx, minimap.ron | ~800 lines + tests | after 2B `hud.rs` |

Phases 0-1 are about a day's work for one agent and are worth doing first: the user sees most of the new look in
one screenshot pass, before any risky screen edit.

## 9. Decisions for the user

1. **Paper menus, ink HUD** (two surfaces), or all-ink everywhere?
2. **Crane yellow as the only CTA colour.** If yes, T4 gold should move further off it (e.g. toward
   `#FFE08A` with an ink star badge), or keep the two close?
3. **Rounded 6 px corners** replacing the cut corners everywhere?
4. **Download Barlow Condensed 800/900** (OFL, same family)?
5. **Map names** on the PLAY grid are working names: REDWALL REACTOR, TETHER ANCHOR, SHIPFALL, RIME STATION,
   GRAND MERIDIAN, DEEPWELL. Keep them or rename?
6. **CAMPAIGN** as a wide card at the top of the map grid, or a mode tile beside TDM / FFA?
7. **New settings:** UI OUTLINE (STANDARD / HEAVY) and HUD SURFACES (SOLID / SEE-THROUGH)?
8. **No runtime skin switch** (git is the way back), OK?
9. **New HUD pieces:** compass, objective tracker, uplink countdown, world pins. Do you want all of them for the
   slice?
