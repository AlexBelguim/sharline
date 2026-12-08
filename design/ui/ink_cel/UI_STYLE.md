# SHARD/LINE UI style: ink and cel

Status: **a proposal for the user to approve**. Nothing in the game has changed yet. The plan to build it is
`IMPLEMENTATION_PLAN.md` next to this file.

This guide carries the "ink and cel" art direction (DIRECTION_LOG 46-49, Harbour Yard) into the menus and the HUD. It
replaces the "Night hangar" look (DIRECTION_LOG 28-29: dark translucent glass, hairline strokes, teal accent, cut
corners). That look was made for the dark, realistic maps. Over a bright, flat-shaded harbour it reads as a different
game.

Mood words: "a Valorant-style Escape from Tarkov", not too real and not too dark (DIRECTION_LOG 46). These are mood
words only. Every shape, icon and layout here is our own.

## Mockups (1920 x 1080)

| File | Screen |
|---|---|
| `png/01_play.png` | Main menu, PLAY tab: mode tiles, map cards (the 8 maps and CAMPAIGN), selected map, party |
| `png/02_hud.png` | In-raid HUD over Harbour Yard: vitals per zone, weapon without a count, compass, minimap, objectives, uplink countdown |
| `png/03_inventory.png` | Inventory in a raid, with a reefer box open, a tooltip and the drag states |
| `png/04_extracted.png` | Extraction result: squad, loot brought home, raid stats, progress, timeline |
| `png/05_settings.png` | Settings, HUD & ACCESSIBILITY tab, with gamepad focus and a live preview |
| `png/06_components.png` | The kit: button states, controls, type, rarity, tiers and health, icons, HUD pieces over the scene |

The sources are in `src/`. `ink.css` holds the tokens and components, `icons.js` the icon sprite and `img/` the
backdrops and map art. `make_images.py` crops the backdrops from `art/mocks/harbour_views/`, and `render.py` renders
every page with headless Chrome (`python render.py [stem]`).

---

## 1. Principles

1. **Ink and paper.** The world has flat colour, banded light and a dark navy ink line. The UI uses the same three
   things. Every surface is a flat fill with a **3 px ink outline** and a **hard ink drop** (an offset copy, no blur).
   It has no glass, no blur, no glow and no gradient beyond flat steps.
2. **Two surfaces only.**
   - **Paper** (cream, ink text) is used for menus and every screen you read slowly.
   - **Ink** (navy slab, paper text) is used for the HUD and for anything that sits on the live game.
   The two never blend into each other. A slab on a paper page is a deliberate accent, such as a selected mode tile or
   the CAMPAIGN caption.
3. **Chunky and readable.** Big condensed capitals, wide hit areas (buttons at least 38 px, rows at least 50 px) and
   few font sizes. Shapes are blocks and pills that a thumbnail-size glance can parse.
4. **Contrast over bright scenes.** The harbour is light: concrete, sky and cream boxes. Text never floats on the
   scene. It sits on a slab, or it gets a hard 2 px ink drop. The ink line is the darkest thing on screen. The world
   uses no pure black, so neither does the UI.
5. **Calm world, loud people.** The surfaces take the map's calm paints (cream, asphalt, sky). Saturated colour is kept
   for what matters: team colours, damage, tiers, rarity and the one call to action. This follows DIRECTION_LOG 46:
   the environment stays calmer than the players.
6. **One yellow thing.** Crane yellow marks *the* next action on a screen: CREATE LOBBY, CONTINUE, TAKE ALL, DONE,
   the active tab or the live objective. If two yellow buttons fight, one of them is wrong.
7. **Cel motion.** Things move in steps, the way the light is banded. Panels pop in with a small overshoot. Buttons
   lift on hover and sink into their drop when pressed. There are no slow fades on anything you act on.
8. **Never colour alone.** Every colour signal has a second cue: a shape (rarity corner flag), a word (CRITICAL, LOW,
   LOCKED), a pattern (hatched = unavailable, dashed = empty or optional) or a position.

## 2. Colour tokens

The colours come from Harbour Yard's paints (`game/crates/val_etf/src/harbour/mod.rs`, `Paint::srgb`) and the ink line
(`game/assets/data/ink.ron`, linear (0.010, 0.010, 0.028) = sRGB #1B1B2F). All are sRGB and opaque unless noted.

### Ink and paper (surfaces and text)

| Token | Hex | From | Use |
|---|---|---|---|
| `INK` | `#1B1B2F` | ink.ron line colour | outlines, drops, text on paper, the darkest fill |
| `INK_2` | `#272A42` | Hazard, lifted | HUD slab fill, top bars |
| `INK_3` | `#3B3F5C` | – | slab lip (lit band), empty segments, hover on ink |
| `INK_4` | `#555A7A` | – | secondary outlines on ink, disabled lines |
| `PAPER` | `#F6F2E8` | Render / LineWhite | card fill, text on ink, healthy HP |
| `PAPER_2` | `#ECE6D6` | cream box | wells, inset rows, hover on paper |
| `PAPER_3` | `#DCD4C0` | Apron, lifted | card shade band, empty cells, hatch |
| `CONCRETE` | `#BEBAAE` | Apron | neutral icons, empty sockets |
| `ASPHALT` | `#626878` | Asphalt | muted UI chrome on paper |
| `SLATE` | `#76849C` | box grey-blue | item art, neutral gear |

Text pairs, with contrast ratios measured on their fills:

| Token | Hex | On | Ratio |
|---|---|---|---|
| `ON_PAPER` | `#1B1B2F` | paper | 15.1 |
| `ON_PAPER_MID` | `#565B70` | paper | 6.0 |
| `ON_PAPER_LOW` | `#676A7B` | paper | 4.8 (4.3 on PAPER_2) |
| `ON_INK` | `#F6F2E8` | INK_2 | 12.6 |
| `ON_INK_MID` | `#AEB2C6` | INK_2 | 6.7 |
| `ON_INK_LOW` | `#7A7F99` | INK_2 | 3.6: large or decorative text only |

### Sky, sea and accents

| Token | Hex | From | Use |
|---|---|---|---|
| `SKY` | `#4284E0` | sky zenith | menu backdrop step 1, info and extract colour, slider fill, XP |
| `SKY_2` | `#6E9FE6` | – | backdrop step 2 |
| `SKY_3` | `#9DBFEC` | – | backdrop step 3, beam glyph on ink |
| `SKY_4` | `#C8DBF2` | horizon | backdrop step 4 |
| `SEA` | `#2CA8B6` | Water | minimap water |
| `CRANE` | `#FAC02C` | CraneYellow | **the call to action**, active tab, live objective, focus ring, heading box |
| `CRANE_HI` | `#FFD45E` | – | primary button hover |
| `CRANE_DEEP` | `#E3A512` | – | primary button pressed, yellow text on paper |
| `CORAL` | `#E86C56` | SignCoral | danger buttons, LINK LOST, danger markers |
| `ORANGE` | `#EE9834` | box orange | warm item art |
| `TEAL` | `#2C9C90` | box teal / SignTeal | item art only. **No longer an accent.** |

### Meaning

| Token | Hex | Use |
|---|---|---|
| `ALLY` | `#3DDC97` | you and your team: names, tags, glow tint, READY, EXTRACTED. TEAM COLOURS presets override it |
| `ENEMY` | `#FF4F5E` | enemies and PvE hostiles in the feed and on markers. On paper use `ENEMY_TEXT` `#C9303D` (4.7:1) |
| `ALLY_TEXT` | `#14805A` | ally names on paper (4.4:1, bold) |
| `HP_OK` | `#F6F2E8` | a full health block |
| `HP_DMG` | `#F59A3A` | recent damage (the trail) and a DAMAGED zone |
| `HP_CRIT` | `#FF4F5E` | a CRITICAL zone |
| `HP_GONE` | `#3B3F5C` | a lost block |
| `HEAL` | `#8EF0C0` | blocks being repaired, REPAIR status |
| `T1` - `T4` | `#F4F6FA` `#4DA6FF` `#B572F5` `#FFCE50` | halo tiers (DIRECTION_LOG 5: white, blue, violet, gold). Always paired with the numeral chip I-IV |
| `T0` | `#3B3F5C` | an empty core socket, a part with no cores |

### Loot rarity

| Token | Hex | Note |
|---|---|---|
| `R_COMMON` | `#AEB4C2` | |
| `R_UNCOMMON` | `#62BE4B` | |
| `R_RARE` | `#4DA6FF` | the same blue as T2 |
| `R_EPIC` | `#B572F5` | the same violet as T3 |
| `R_LEGENDARY` | `#FF9A2E` | flare orange, **not** gold, so it never reads as the CTA yellow or T4 |

A rarity shows as three cues together: a 7 px band along the card's bottom, a corner flag at the top right and a pale
tint on the card. The tints are `#EEF7E8`, `#EAF3FF`, `#F4ECFD` and `#FFF3DF`. Common cards stay plain paper.

### Scrims

| Token | Value | Use |
|---|---|---|
| `SCRIM_INK` | `INK` at .74 | an overlay that keeps the match visible behind it (inventory, ESC menu, death recap) |
| `SCRIM_MODAL` | `INK` at .60 | a confirm modal over a menu |

These are the only translucent colours left in the kit.

## 3. Type

The fonts already in the repo (`game/assets/fonts/`, SIL OFL 1.1, compiled into the binary by `ui_kit/text.rs`):

- **Barlow Condensed** 500 / 600 / 700: display, labels, numbers, buttons;
- **Barlow** 400 / 500 / 600 / 700 and Italic: body copy.

**Recommended addition:** **Barlow Condensed ExtraBold (800) and Black (900)**. They are the same family under the same
OFL, so the existing `OFL.txt` covers them. They give the chunky, inked headlines (screen titles, EXTRACTED, map names,
the big countdown) without a second family. That is two TTF files, about 110 KB each.

Considered and not recommended: **Rubik** (OFL; rounder and friendlier, but it softens the tactical half of the brief),
**Russo One** (OFL; chunky sci-fi, but it has only one weight and no condensed cut, so it is too wide for the HUD) and
**Lilita One** (OFL; too toy-like for a shooter). None of them is in the repo.

| Role | Face | Size / tracking | Case | Use |
|---|---|---|---|---|
| Display | Condensed 700 (800 once added) | 40-44 / .06 em | UPPER | screen titles, map name, extract stamp (104) |
| Title | Condensed 700 | 26 / .08 em | UPPER | card titles, gun name, values |
| Heading | Condensed 700 | 18-20 / .10 em | UPPER | sections, tab heads, rows |
| Button | Condensed 700 | 16 / 21 / 28 (S / M / L) / .10 em | UPPER | buttons, tabs |
| Label | Condensed 600 | 14 / .14 em | UPPER | field labels, stat keys |
| Micro | Condensed 600 | 12 / .16 em | UPPER | hints, captions (`ON_*_MID` or `_LOW`) |
| Body | Barlow 400 | 15 / 1.45 | Sentence | descriptions, tooltips |
| Numbers | Condensed 700, tabular | as the role | – | timers, scores, salvage |

Rules:

- Use at most three sizes per panel.
- Display type on paper is ink. On the scene it is paper on a slab.
- Inked display type is paper letters with an ink outline and drop, like the logo and the EXTRACTED stamp. It is made
  as an **image** in game, never as live text with eight shadows.
- Live text on the scene gets one hard ink `TextShadow` (2, 2) only when it cannot sit on a slab, such as a distance
  under a compass marker.

## 4. Surfaces and geometry

| Thing | Value |
|---|---|
| Outline | 3 px `INK` (panels, buttons, cards); 2 px (chips, cells, keycaps, icons) |
| Drop | hard, no blur: 4 px panels, 3 px buttons and HUD pieces, 5-7 px hero (selected card, tooltip, primary L) |
| Radius | 6 px panels and buttons; 4 px chips, cells and tab heads; round for avatars, switches and ring sockets |
| Lip | paper: a 5 px `PAPER_3` shade band along the bottom inside; ink: a 3 px `INK_3` lit band along the top inside |
| Gaps | an 8 px grid: 8 / 12 / 16 / 24 / 32 |
| Screen margin | 48 px for menus; 28 px for the HUD (plus SAFE AREA) |

The lip is the cel band: lit on top for slabs and shaded at the bottom for paper. It is the one "lighting" cue the UI
borrows from the shader.

**Tab head.** A card's title sits on its top edge as a small tab: an ink tab with paper text, or a yellow tab for the
screen's main card. It replaces a header row and saves 40-50 px on every card.

**Backdrops.**
- Menus use a flat sky in four steps (`SKY` → `SKY_4`, as the harbour sky shader steps it), with flat clouds and a
  strip of flat-colour harbour skyline along the bottom.
- In-raid overlays use the live game under `SCRIM_INK`.
- Map art is real renders for built maps and flat ink-and-cel illustrations until a map exists.

## 5. Components

### Buttons
- **Primary**: `CRANE` fill, ink text. One per screen.
- **Secondary**: `PAPER` fill.
- **Danger**: `CORAL`. Use it for LEAVE, STOP HOSTING and DELETE.
- **On ink**: `INK_3` fill, paper text.
- **Ghost**: no fill and no drop, for RESET and CLOSE.
- Sizes: S 38 px, M 50 px, L 64 px. An optional keycap sits inside, after the label.
- States are in section 8.

### Tabs
- Top bar: an ink strip with paper tabs. The active tab is a yellow block with an ink outline. It rises 6-10 px above
  its neighbours and joins the yellow rule under the bar.
- Side rail (Settings): rows 56 px tall. Active is yellow with an ink outline and a drop; hover is `PAPER_2`.
- Q / E (and the bumpers) switch tabs. Show it once on the screen.

### Segments, switch, slider, stepper
- **Segment**: a joined row of cells inside one outline. The selected cell is ink with yellow text. A disabled cell is
  hatched.
- **Switch**: a pill with a round knob. On is `ALLY`, off is `PAPER_3`.
- **Slider**: a 12 px track filled with `SKY` and a yellow block knob with an ink drop.
- **Stepper**: – value + in one outline.

### Tooltips
- A paper card with a 5 px drop, 300-420 px wide, and a pointer (an ink triangle) toward the thing it explains.
- It opens on the side with room, never covering the hovered element or its own column's controls.
- An item tooltip has a rarity-coloured band header (name and rarity chip), then the body, a dashed rule and the
  key hints.

### Item cards (inventory cells)
- A cell is 64 px with 4 px gaps. Empty cells are `PAPER_2` with a `PAPER_3` keyline. In a dark grid the cells are
  `INK` with an `INK_3` keyline.
- An item is a paper card with a 2 px outline, its art centred at 70 %, and the rarity band, flag and tint.
- A stack count or a rough count sits top left, in condensed 700:
  - `×4` for stacks;
  - `~40` and `<10` for loose rounds in a raid (INVENTORY.md: to the nearest 10);
  - exact counts only in the stash.
- A short name shows bottom left on items of 2 cells or more.
- **Unsearched**: an ink hatch with a `?`. The scan reveals cells in order.
- **Magazines never show a count.** A pouch shows the estimate word (FULL, MORE THAN HALF, ABOUT HALF, LOW, EMPTY). LOW
  is in `CRANE_DEEP` and EMPTY is greyed.
- **Drag targets** use dashed 3 px outlines on a pale tint:
  - `ALLY` means it fits;
  - `CRANE` means merge, swap or fit onto a gun;
  - `CORAL` means there is no room.
  These replace the old teal and amber.

### Health and shield per zone (HUD vitals)
The structure stays as `hud.rs` built it. This is a re-skin:
- One row per zone: HEAD, TORSO, ARMS, LEGS.
- On each row: the tier numeral chip in the tier colour, a thin shield bar (its length is the part's shield capacity,
  its fill is what is left), and under it the health blocks, **one block per 10 HP**, so a zone's length is its health.
- Block states:
  - `HP_OK` for health left;
  - `HP_DMG` for the recent-damage trail;
  - `HP_CRIT` when the zone is critical;
  - `HP_GONE` for lost blocks;
  - `HEAL` for blocks being repaired.
- Shield states:
  - full or partial is the tier fill;
  - broken is an ink-dashed bar;
  - no cores is a dashed outline only.
- A body figure on the left repeats the zone states (paper / orange / red) for a glance from the corner of the eye.
- Status chips sit above the slab, such as ARMS CRITICAL (orange) and REPAIR ARMS · 3 S (ink with mint text).
- The header gives the halo weight class (LIGHT / MEDIUM / HEAVY, with 1-3 squares).
- HEALTH NUMBERS (a setting) adds numbers after the blocks. It is off by default.

### Weapon readout (no exact ammo)
- An ink slab, bottom right, with:
  - the gun name and fire mode;
  - the optic chip;
  - the gun's flat silhouette;
  - the **last mag check**: the estimate word and a soft gauge whose end is a dashed fade, so it cannot be counted;
  - "checked 6 s ago";
  - spare magazines as mag icons (whole magazines, not rounds);
  - the CHECK and RELOAD key hints.
- The gauge fades out after about 8 s with no new check. The word stays.
- With MAG CHECK on EXACT (DIRECTION_LOG 18: a host match setting in TDM and FFA, a personal toggle on the range, off
  by default), the word becomes the exact count in the same place, so the layout never changes.

### Compass
- An ink strip at top centre, 720 x 46. Ticks every 5° (major every 15°) and the cardinal letters; N is yellow.
- A yellow heading box with a pointer hangs under the middle.
- Markers ride under the strip at their bearing:
  - objective diamond (yellow);
  - extract beam (sky);
  - pings (ally colour);
  - danger (coral).
- Each marker carries its distance on a small ink tag.
- It is new in the HUD. Today only the royale's circle warning speaks in compass words.

### Hit markers (drawn on the target, `render/hit_fx.rs`)
Four short diagonal ticks, each paper on a fatter ink stroke, so they read on concrete and on sky alike.

| Hit | Ticks | Extra |
|---|---|---|
| Body | paper | – |
| Head | yellow, thicker | – |
| Shield | the part's tier colour | a small tier diamond in the middle |
| Shield break | – | tier-coloured shards fly outward |
| Kill | `ENEMY` | a ring |

They pop in with a 1.2x overshoot over 60 ms and are gone in 350 ms.

### Kill feed
- Top right, one ink pill per line. Names are in team colours; the weapon is a paper silhouette; a headshot is a
  yellow reticle glyph.
- Assists read KILLER + HELPER.
- **Your own lines are paper pills**, so they stand out without extra colour.
- Streak milestones are yellow pills.
- New lines slide in from the right (120 ms) and fade at the end of their time.

### Extract (uplink) countdown
- Top centre under the compass: an ink slab with a round progress ring in `SKY` around the beam glyph.
- It shows the station's name and **UPLINK IN 0:07** in display type, the seconds in yellow, plus one line of rules
  ("Stay inside the ring · frame, rig and pack go up", the lore of DIRECTION_LOG 43).
- States:
  - opens in (grey glyph);
  - uplink in progress (sky ring);
  - paused or blocked (a coral slab);
  - done (the result screen).
- In the world, the beam station's ring is a dashed `SKY` ellipse on the ground with faint light columns.

### Objectives (the PvE campaign)
- **Tracker**: an ink slab on the right under the kill feed, with a yellow tab head naming the act and the operation.
  Each line has a box:
  - done: a mint box with a check, the text struck through;
  - live: a yellow box with a chevron, plus a yellow sub-line;
  - todo: an `INK_3` box;
  - optional: a dashed box, mid text, "Optional · bonus" and its distance.
  A counter (3/3) sits on the right.
- **World markers**: a tag above a symbol.
  - Main objective: a yellow diamond with an ink drop.
  - Optional objective: an ink diamond with a yellow rim, plus an OPTIONAL chip.
  - Done: a mint check disc.
  - Extract: the sky beam glyph.
  - Danger: a coral warning triangle.
  Every marker shows its distance in metres. Markers shrink and lose their tag beyond 150 m and clamp to the screen
  edge as arrows.
- They feed `MinimapObjectives` (FRONTLINE's posts already use it).

### Minimap
- A square ink slab, top left, 300 px. The map is drawn in the **map's own flat paints** (water `SEA`, quay
  `CONCRETE`, boxes in their box colours, roads `ASPHALT`), so it looks like the world from above.
- On top:
  - you are a paper arrow with an ink outline;
  - mates are `ALLY` dots;
  - the extract is a dashed sky ring;
  - objectives are diamonds;
  - a yellow N tab marks north.
- Under it: a zone chip (HARBOUR YARD · NORTH QUAY) and the raid clock in a yellow chip.
- Squad rows follow below: each mate's name, a tiny overall health bar and a DOWN state.

### Map, mode and party cards (PLAY)
- **Mode tiles**: 252 x 74 paper tiles with an icon disc, the name and a rule line (5 V 5 · FIRST TO 50).
  - Selected: the tile turns ink with yellow text and lifts.
  - Not available yet: hatched (EXTRACTION · SOON).
- **Map cards**: a 16:9 picture on top and a 66 px caption (name and one rule line).
  - The index chip (01) at top left is the keyboard order.
  - A status chip at top right reads READY (mint), NEW or PREVIEW (yellow) or COMING (ink with a lock).
  - Selected: the caption turns yellow and the card lifts 3 px onto a 7 px drop.
  - Hover: it lifts 1 px.
  - COMING maps keep their art under an ink halftone and get a hatched caption. They still open a detail view.
- **CAMPAIGN** is a double-width card with an ink caption, so it reads as a different kind of thing.
- **Detail panel** (right): a big picture, the name, chips, two lines of copy, the host settings (as `menu/host.rs` has
  them) and the yellow CREATE LOBBY.
- **Party**: avatar slots with dashed INVITE slots.

### Result screens
- **EXTRACTED** is a paper stamp on yellow tape, tilted -4°, with an inked image title. **LINK LOST** (death in a raid)
  uses the same layout with a coral tape and shows what the link pocket brought home.
- Cards: SQUAD (each with EXTRACTED / LINK LOST), BROUGHT HOME (the loot grid, salvage total, NEW chips), THE RAID (the
  stats and the frame's state on return), PROGRESS (frame XP: old XP sky and new XP yellow; campaign ops as blocks), and
  TIMELINE (events on an ink line).
- One yellow CONTINUE.
- The TDM / FFA death recap (`death.rs`) keeps its content and takes the ink slab with the killer card's `ENEMY` left
  edge.

### Keycaps and hints
- A keycap is a paper key, 28 px, with a 2 px outline and a 3 px drop *under* it, so it looks pressable. A yellow
  keycap is the confirm key.
- Hint bars run along the bottom: keycaps and a label in heading type.

## 6. Icons

- **Glyphs** (24 px grid): one flat colour with a 2 px ink keyline and round joins. Use a solid silhouette before any
  outline drawing. They are tinted per use: yellow objective, sky beam, mint ping, coral danger.
- **Item art** (48 px grid): flat fills from the palette, a 2.5 px ink outline and one lit band on the top face (the
  cel look). In game, item icons are **rendered from the item models** (DIRECTION_LOG 41). Render them through the cel
  material and the ink pass so they match the world. The SVGs in `src/icons.js` are stand-ins.
- **Weapons**: side silhouettes, paper on ink, or slate on paper in wells.

## 7. Motion

| What | How | Time |
|---|---|---|
| Panel or card in | scale .96 → 1.02 → 1, a 2-step pop | 140 ms |
| Button hover | lift 1 px, drop 3 → 4 | instant (one frame) |
| Button press | sink 2 px, drop 3 → 1 | instant |
| Tab switch | yellow block slides to the new tab | 120 ms, stepped |
| Tooltip | appears after 250 ms of hover, no fade | – |
| Kill feed line | slides in from the right | 120 ms |
| Hit marker | 1.2x overshoot pop, then fades | 60 + 290 ms |
| Countdown seconds | the digit drops in 4 px | 80 ms a tick |
| EXTRACTED stamp | slams from 1.3x with a 2-frame shake | 180 ms |
| Damage | a zone's blocks flash `HP_DMG`, then the trail drains | 600 ms |

REDUCE FLASHING turns off every flash and shake and keeps the pops. The ESC menu, inventory and settings never animate
the world behind them.

## 8. States

| State | Paper elements | Ink elements |
|---|---|---|
| Idle | fill, 3 px outline, drop | fill, lip, drop |
| Hover | lift 1 px, drop +1, fill one step lighter (`PAPER` → white, `CRANE` → `CRANE_HI`) | `INK_3` → `INK_4` |
| Pressed | sink 2 px, drop 1 px, fill one step deeper | same |
| Selected / on | ink fill with yellow text (segments, mode tiles); yellow fill with ink text (tabs, captions) | yellow text or tab head |
| **Focus (gamepad / keys)** | the drop stays; a 4 px `CRANE` ring outside the outline, then a 3 px ink ring outside that | same ring |
| Disabled | hatched `PAPER_3` / `PAPER_2`, `ON_PAPER_LOW` text and outline, no drop, no hover | `INK_2` fill, `INK_3` line, low text |
| Locked / coming | the disabled look plus a lock chip; still focusable for info | – |
| New | a yellow NEW chip on the corner, gone after first view | – |
| Warning / danger | coral fill with ink text (one at a time) | coral slab |

**Focus rules.**
- Focus shows only while the keyboard or a gamepad is in use (as `loadout/focus.rs` does today).
- Exactly one element has the ring.
- The ring never changes the layout.
- A focused row in a list also gets a yellow bar on its left edge and a `PAPER_2` row tint.

## 9. Accessibility

- Body and label text pairs are at 4.5:1 or better (table in section 2). Low-contrast text is for decoration and
  disabled states only.
- **TEAM COLOURS presets** (DEFAULT, DEUTAN, PROTAN, TRITAN) keep working: `ALLY` and `ENEMY` are defaults that the
  settings override.
- Two new options are proposed for HUD & ACCESSIBILITY:
  - **UI OUTLINE** STANDARD / HEAVY (4 px lines and bigger drops);
  - **HUD SURFACES** SOLID / SEE-THROUGH (slabs at 85 %).
- TEXT SIZE (a later setting) scales the type roles, not the layout grid.

## 10. Hard rules this design keeps

- **No exact ammo counters** on guns or in the HUD. Estimates only, apart from the optional EXACT setting of
  DIRECTION_LOG 18, which reuses the same slot.
- **Per-zone health** stays the HUD's vitals (head, torso, arms, legs), with the halo's tiers per part.
- **No halo over players** (DIRECTION_LOG 42). Shields read from the hit flash and the hit markers. The SCAN is off
  (DIRECTION_LOG 45), so no scan card is drawn.
- Allies are identified the same way in every mode (DIRECTION_LOG 17): an ally tag and glow, no enemy tell. The FFA
  bounty marker is the one exception.
- Original designs only.

## 11. Do and don't

| Do | Don't |
|---|---|
| Put scene text on a slab, or give it a hard ink drop | Use glows, blurs or soft shadows |
| Use one yellow primary per screen | Use yellow for decoration |
| Use flat colour blocks and stepped gradients | Use smooth gradients and glass |
| Use real map renders as art | Use photo or painted-realistic art in the UI |
| Show estimates as words and soft gauges | Use segmented ammo bars you could count |
| Use rounded 6 px corners | Use cut corners (the old Night hangar shape) |
