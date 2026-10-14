# Fjord range: the gun range on the ice moon at polar night (phase 1 plan, built in phase 2)

**Status:** built (phase 2, 2026-10-13; `game/DESIGN_DELTAS.md` 87), art pass done (phase 3, DIRECTION_LOG 37;
DESIGN_DELTAS 89, section 6.3 below). The user's answers are DIRECTION_LOG 36. This plan stays as written below,
except where the build changed it:

| Plan | As built |
|---|---|
| Planet-lit polar night (the default) | **Deep polar night** (the user's pick). VIBRANT: a faint NE glow (650 lux) and sky light 90; the base's lamps and emissives carry the play spaces |
| Planet low and huge, gibbous | a **thin crescent** about 11° across over the fjord mouth (NE); the twin suns' twilight sits on the NE horizon under it; three small moons |
| Aurora painted into the sky first | **animated from the start**: three curtain bands on a sky sphere round the camera (`data/fjord_range.ron`) |
| Side ranges: 4 open-air walled yards | **4 indoor rooms** (12 x 35 m) off a corridor, in a 6 m roofed side hall |
| Nest spots over B1-B4 | over **B2-B5**: from B1, the 500 m left plate falls outside the portal |
| Kill house: west room roofed | **both rooms open-top**: the range modes place dummies by tracing down from above |
| Course jet gap: a fall resets you | a **3 m water inlet with steps out** (no reset volume in the game) |
| Lamps: ~47 | 59 unshadowed lamps, each given as lux at a distance |
| Far mountains: a painted band on a ring | **3D**: one faceted heightfield round the site (the mountainside, the slopes south, the far shore), snow-capped, up to 2 km out; the camera culls at 2.5 km on this map |
| Textures via the wrapper's `--tileable` (mirror quilt) | **no mirror tiling** (the user saw kaleidoscopes): generated plain, wrapped by a minimum-error cut; large-scale variation from vertex colours |
| Distance numbers drawn by the UI, never painted in | area and distance **signs** come from one atlas lettered in the game's own Barlow font |
| Holo consoles at every bay and booth | the game draws **one console per station** from the station data (DESIGN_DELTAS 88); the kit leaves their places clear |

The layout data (`diagrams/fjord_layout.py`) and the diagram show the map as built. The game's level is
`vetf_sim::maps::fjord_range`.

**Sources:**
- The user's words, which override this doc: `art/DIRECTION_LOG.md` 10 (theme B, the Nordic fjord), 11 (maps are a
  procedural Blender kit with Krea2 textures; no TRELLIS or image-to-3D) and 35 (the ice moon, polar night, the sky,
  the range modes, a tutorial later). Items 31–33 set the vibrant look, the lighting switch and the frame-rate bar.
- **Layout:** `diagrams/fjord_layout.png` (top-down, to scale), drawn from `diagrams/fjord_layout.py`. That file
  imports The Yard's `diagrams/layout_data.py`, so the parts the fjord keeps cannot drift apart.
- **Concepts:** `art/briefs/fjord_range/` (polar-night mood and sky images, `contact_sheet.jpg`), made from the theme B
  concepts in `concepts/themeB_*`.
- **The current range:** The Yard (`game/crates/vetf_sim/src/maps/range.rs`, `diagrams/site_layout.png`).

**Frame:** the same as The Yard's. Units are metres; X = east, Y = north (downrange), Z = up. The origin is the
centre of the main firing line at floor level. In Bevy, (x, y, z) = (X, Z, −Y).

**Working name:** map id `fjord_range` on the body `ice_moon` (`maps.ron` keeps that moon free; its blurb changes when
the map ships).

---

## 1. The idea

The theme B HQ sits on a fjord shore of the ice moon, in the half of the year when the twin suns never rise.
- **The sky:** the big planet hangs low and huge over the fjord mouth, lit like a full moon. Two or three small
  moons, a sea of stars and an aurora finish it.
- **The ground:** snow and ice, a bright surface that holds the little light there is.
- **The light:** every play space is lit by the facility itself: floodlight masts, the deck's teal strips, holo
  boards and holo targets. The world is dark; the places you shoot in are not.
- **The layout:** The Yard's proven layout, re-flowed to the concept. There is **one main range**: the deck with its
  8 bays, the field to 300 m, a lit tunnel in the cliff to 500 m, and the random-spawn **arena** beside it. **Four
  smaller side ranges** off the west concourse hold the Aim Lab drills. A **grenade yard** sits against the cliff, and
  the **movement course** runs along the shore.

## 2. What stays from The Yard, what changes, and why

| Part | The Yard (range moon) | Fjord range | Why |
|---|---|---|---|
| Setting | slate mesas, daylight | the ice moon at polar night, snow, the fjord | DIRECTION_LOG 35 |
| Ready Room | 36 × 30 m, 10 spawns, Ops Table, walls, benches | **unchanged inside**, in the concept's HQ shell; the Ops Table becomes a holo map of the range | proven; the HQ is the concept's hero building |
| Deck and bays | 8 bays × 3.5 m, Range Control, roof to y +2 | **unchanged**, plus teal roof strips, a downlight per bay and a **sniper nest** on the roof (N1–N4) | proven sizes; sniper mode gets a place of its own |
| Main field | 32 × 305 m between 4 m earth berms, earth backstop | **unchanged size**; snow berms, floodlight masts every 50 m, **holo lane lines to 100 m**; the backstop becomes the **north cliff** | the concept's spit between cliff and water; the lane lines are AR mode's corridors |
| Long range | 300 m line | 300 m line on the flanks plus a **lit tunnel to 500 m** (400 and 500 m lines) | the Warden reaches 500 m and the Heron 400 m; the tunnel is the concept's |
| Aim Lab | one 48 × 38 m indoor hall, 4 mode bays | **4 side ranges** (12 × 30 m, open-air, walled) on the same footprint and drill geometry | the user: "the smaller ranges can maybe have more aimlab like shooting experinces"; one main range with side ranges |
| Random-spawn round | – | **arena**, 46 × 60 m, with a raised stand and a holo scoreboard | DIRECTION_LOG 35 |
| Grenades | – | **grenade yard**, 52 × 44 m | DIRECTION_LOG 35: "a place to test the nades" |
| Movement course | 213 m loop, x 32..97 | **the same pieces**, moved 50 m east onto the shore; the jet-gap pit becomes a water inlet | proven; "a movement course by the water" in the concept |
| Recoil Lab | 2 enclosed lanes | **unchanged** | proven |
| Site | 185 × 385 m | 270 × 415 m outdoors, plus the 200 m tunnel inside the cliff | the arena, the grenade yard and the shore |

## 3. Zones and sizes

See `diagrams/fjord_layout.png`. Panel A shows the whole site with sight lines and the sky directions; panel B shows the
core on a 2 m grid.

### 3.1 Main range: deck, bays, field, tunnel, sniper nest

- **Deck:** x −20..30, y −10..0, roof to y +2 (underside 4 m). It is The Yard's deck, unchanged.
  - **8 bays**, B1–B8, each 3.5 m wide (x −14..14). Each has a bench (0.95 m), a holo lane console and a rack.
  - **Range Control** alcove at x 14..22 with the master console.
  - The **range board** on the west end wall becomes a holo board.
- **The lanes (per bay):**
  - A dummy track from 8 to 50 m. The presets are 10, 25 and 50 m; the dummy can stop anywhere on the track.
  - Plate trees at 10, 25 and 50 m, and a lane readout at 5 m.
  - **New: holo lane lines** run between the 8 lanes out to **100 m**. They are thin emissive strips on the snow, and they
    are the corridors for AR mode's bots.
- **Field:** x −16..16 (32 m), y 0..305, between 4 m snow berms.
  - The Yard's targets stay: the shared runner at 60 m, the **halo gallery** at 100 m (every valid tier and weight
    class) and the **core line** at 200 m.
  - The **300 m line moves to the flanks** (|x| 10–15 m). There it no longer blocks the tunnel's sight window
    (|x| < 9 m).
- **North cliff and the tunnel (the sniper lane past 300 m):**
  - The field ends at the cliff face (y 308). The **tunnel** is cut into it: 18 m wide and 8 m high, running y
    308..512.
  - It has a **400 m line** and a **500 m line** (dummies and big plates), and a backstop wall at 512 m.
  - It is lit inside: ceiling strips, plus a spot on each target line.
  - Every bay and every nest spot can see into it. The diagram's sight lines from B1, B8 and N1 all pass inside
    the portal.
- **Sniper nest:** on the deck roof above B1–B4 (x −20..−6, y −10..2, z 4.6).
  - It is open air with a 0.9 m parapet, and has 4 rest benches, N1–N4.
  - It is reached by a switchback stair in the deck's west end, or a jet hop.
  - From the roof you see over the near-field gear down the whole field and into the tunnel.
- **Is a sniper lane longer than 300 m worth it? Yes, as the tunnel, not as more open field.**
  - The Warden's `max_range_m` is 500 (6× and 12× scope) and the Heron's is 400, so a 300 m range never shows their
    reach. At 500 m through the 12× scope, a head is about 6 px tall at 1440p and a body about 50 px: hard, but
    honest.
  - The tunnel is the concept's own landmark. It is one lit box in the rock: almost free to draw, and it adds no
    terrain, masts or shadow reach.
  - At night, a **lit tunnel is the most readable 500 m backdrop there is**: bright targets in a lit frame,
    against dark rock.
  - An open 500 m field would cost 200 m more of cliff, berm and lights for the same shots.
  - The question list offers 300 m only, the tunnel (the default) or an open 500 m field.

### 3.2 Side ranges: the Aim Lab drills (4 ranges, 8 booths)

The side ranges sit off the main range's west end, between the west berm and the mountainside.
- **The west concourse** (x −76..−24, y −18..−6) is a covered hall with lit windows: the concept's low aim-training
  building. It joins the deck's west end (x −24..−20) and the Ready Room's west hall.
- **4 side ranges**, S1–S4 (x −72..−24), each **12 m wide × 30 m deep**:
  - **Booths:** two 6 m booths per range (A and B, with a glass divider), so 8 drill positions in all. That matches the
    8 bays and covers a full 10-player server with the deck.
  - **Pads:** the booth pads are under the concourse roof (y −10). Each pad is 1.6 m with a holo console.
  - **Yard:** the open-air target yard runs y −6..24. It has 5 m walls between the ranges and a **dark holo backdrop
    wall**, 8 m tall, at y 24..26.
- **The default drills** (west to east; any drill runs in any range, picked at the console):

| Range | Default drill | What it trains | Geometry (The Yard's drill numbers, kept) |
|---|---|---|---|
| S1 | GRIDSHOT | speed between static targets | 5 × 3 grid plane 10 m from the pad, 3 live targets, Ø 0.40 m, dark backing |
| S2 | FLICK (The Yard's PRECISION) | one-shot flicks to small heads at depth | heads Ø 0.22 m on rails at 15, 20 and 25 m, plus random flick spots |
| S3 | TRACKING | holding on a strafing body | a bot strafing ±2.4 m at 14 m; a second band at 22 m for long tracking |
| S4 | REACTION | reaction and peeks | a panel at 8 m, and peekers from behind two cover posts at 19 m |

- **Why open-air with walls:** the drills' targets are self-lit holograms, so they need no lamps and read best on
  a dark backdrop. The open roof keeps the planet and the aurora in view between rounds, and the walls stop drills
  and bots crossing into each other.
- **Alternatives** (question 5): four indoor rooms (a lab hall like The Yard), or six smaller booths with no walls.

### 3.3 Arena: the random-spawn round

This is the round from DIRECTION_LOG 35: bots spawn at random and die to one headshot, with a score and a bots-left
count.
- **Floor:** 46 × 60 m (x 30..76, y 0..60). It has 3 m side walls and a 6 m snow backstop at y 60..66. It sits east of
  the Recoil Lab, so the lab's walls and the field's east berm separate it from the lanes.
- **Stand:** raised 1.5 m and roofed (x 41..65, y −12..0). It holds 3 spots (main, left and right; for a solo or
  co-op round) and is reached from the deck by a covered bridge.
- **24 pop-up pads** (hatches that glow just before a bot rises), in distance bands from the main spot:
  - **close:** 6 pads, 8–16 m;
  - **mid:** 7 pads, 16–32 m;
  - **far:** 8 pads, 32–56 m;
  - **high:** 3 pads, on a 2.5 m platform and a 5 m tower.

  The pads spread about ±60° across the view, so the round trains flicks as much as distance.
- **Cover:** 9 low walls and crates (1.2 m), so a bot can pop up half hidden.
- **Holo scoreboard:** 24 m wide, floating at z 7–15 above the backstop. It faces the stand and is seen from the
  deck and the course.
  - It shows score, bots left, time and accuracy, plus the round's best, and it draws as glowing panels and bars.
  - A small copy rides on the stand's rail.
- **Size alternatives** (question 4): a compact 30 × 36 m (5–30 m, closer to the Valorant original), or a large
  60 × 90 m (out to 80 m, AR distances).

### 3.4 Grenade yard

- **Footprint:** 52 × 44 m in the south-west (x −80..−28, y −66..−22). It is backed by the cliff, so every throw lands
  against rock.
  - It is away from the lanes, so smoke domes (7.5 m radius) and blasts never touch them.
  - Its north-east corner is the concourse's south door.
- **Throw deck:** along the east side, 8 m wide, with throws going west. It has 5 throw spots:

| Spot | Use | Distances |
|---|---|---|
| T1 launcher | the UGL-40 and the GL-6: plates in the launcher lane | 15, 30, 45 m (the 40 mm arc is about 1 m low at 30 m) |
| T2 pitch | holo distance arcs on the snow | 5, 10, 15, 20, 30, 40 m (a tap lob is about 5 m, a quick throw about 15 m, a full charge about 30 m level) |
| T3 kill house | clear the house through its doors and windows | door about 18 m, window about 20 m |
| T4 lob wall | lob over a 3 m wall onto dummies behind it | wall 14 m, dummies 18 m |
| T5 balcony (+3.5 m) | throw down from height | — |

- **Blast pit:** a ring of dummies around a centre marker. The painted rings are the numbers in `throwables.ron`:
  full damage 0.9 m, molotov fire 3.0 m, grenade blast 4.5 m, smoke dome 7.5 m. You see at once what reaches whom.
- **Kill house:** 16 × 10 m in two rooms. The west room is roofed and the east room open-topped, to lob into.
  - Walls are 3.2 m. Openings: 3 doors (1.2 m) and 2 windows (1.2 m, sill 1.1 m).
  - Halo dummies stand inside.
  - It also takes the EMP and the corrosive gas (DESIGN_DELTAS 74): the gas's thin haze must stay see-through.
- **Smoke check:** the open pitch between T2 and the kill house is wide enough for a full smoke dome (15 m across,
  3.5 m tall), so you can check the sight rule from both sides.
- **Alternative sites** (question 6): east by the shore past the arena, or out on the main field at 100–150 m. That
  is closer to the lanes but costs the field.

### 3.5 Movement course

- **The loop:** The Yard's whole 213 m loop, piece for piece, moved 50 m east onto the shore (x 82..147, y −52..22).
  - Sprint 30 m, then a ramp, the slide chute and the slide tunnel (ceiling 1.3 m).
  - Three mantles (1.0, 1.5 and 2.0 m), the jet wall (5 m), the **10 m jet gap** and the 6 m tower.
  - The **52 m zipline** (8.5 → 3 m), the slide gate, the mantle box and the finish.
- **The jet gap is a water inlet:** a fall splashes and resets you, which reads better than an empty pit.
- **The edges:** teal and amber emissive strips on every platform edge, so the course reads at night with few lamps.
- **Option** (question 8): a water section. A zipline from the tower out to an ice floe 20 m offshore, then a jet hop
  back over floes.
- **Walk:** from spawn to the start is about 130 m (19 s at sprint). An optional zipline from the HQ roof to the
  start would make the walk part of the course (phase 2, if wanted).

### 3.6 Recoil Lab

Unchanged: 2 enclosed lanes (x 22..30, y 0..29), walls 4 m, and a pattern board on a carriage with stops at 10, 15 and
25 m. It is lit inside by its own strips (it counts as an interior).

### 3.7 Ready Room, spawn and the HQ

- **The Ready Room:** The Yard's room, unchanged inside (x −18..18, y −40..−10).
  - Ten spawns (SP1–SP10, facing north), and the Ops Table, which becomes a **holo table** showing the range.
  - The weapon wall and the halo wall with its Light, Medium and Heavy mannequins.
  - The loadout benches, the fitting mirror and the hall boards.
- **Doors:**
  - N → the deck.
  - W → the west hall → the concourse, the side ranges and the grenade yard.
  - E → the east hall → the arena stand and the course path.
- **The HQ shell** (54 × 50 m) is the concept's hero building: cream panels, graphite frames and teal light strips.
  Only the Ready Room and the halls are interior; the rest is façade.
- **Behind the HQ:** a drop-pod landing pad, as a backdrop for the arrival.

### 3.8 Range modes and their places

The modes are map-agnostic code with stations defined per map in data; another agent is building them. This is where
each one lives here (the anchor coordinates are in `fjord_layout.py`):

| Mode | Place | Stations |
|---|---|---|
| Standing bots, choice of distance | the bay's lane: the track 8–50 m, then the field lines 100–300 m and the tunnel's 400 and 500 m | `bay_1..8` at (bay centre, −0.4); lane x = bay centre − 0.4 |
| Strafing bots | the lane track (sideways in the 3.5 m lane) and the shared runner at 60 m | `bay_1..8` |
| Assault-rifle mode | the bay's lane corridor between the holo lane lines, 10–100 m: standing and strafing mixed | `bay_1..8` |
| Sniper mode | the nest N1–N4 (or any bay); bots 100–500 m in the field and the tunnel, each with its shooter's holo tag; the static gallery can hide while it runs | `nest_1..4` at z 4.6 |
| Random-spawn round | the arena: the stand's main spot, 24 pads in bands (+3 high), the scoreboard | `arena` |
| Aim-lab drills | side ranges S1–S4, booths A and B | `side_1..4` × A/B pads at y −10 |
| Grenade test | the grenade yard: throw spots T1–T5, the blast pit, the kill house, the lob wall, the launcher plates | `grenade_yard` |
| Holo scoreboard | over the arena (24 m), plus small holo boards per station (deck west wall, side ranges, the yard) | — |
| Recoil | R1 and R2 | `recoil_1..2` |
| Movement | the course: start grid, CP1–CP4, finish | `course` |

### 3.9 Distances and flow (sprint 7 m/s)

| From spawn to | Distance | Time |
|---|---|---|
| a bay | about 35 m | 5 s |
| the sniper nest (by the stair) | about 60 m | 9 s |
| the side-range pads | 40–80 m | 6–11 s |
| the grenade throw deck | 55–85 m | 8–12 s |
| the arena stand (by the east hall) | about 65 m | 9 s |
| the course start | about 130 m | 19 s |

The map is a loop around the HQ. The west wing holds the side ranges and the grenade yard, the north side the deck and
the main range, and the east wing the Recoil Lab, the arena and the shore course.

## 4. The polar-night lighting plan

### 4.1 The rule: a dark world, lit play spaces, self-lit targets

- **The world** (sky, cliffs, water, far snow) sits about **2½ stops under the VIBRANT day**.
- **The places you shoot in** get their own light. The deck has teal strips and a downlight per bay; the lanes have
  floodlight pools; the tunnel, arena and grenade yard have floods; the side ranges have holo targets.
- **Targets carry their own light.** The halos are already emissive. Range targets add a thin holo rim, and plates
  get a self-lit ring.
- **The exposure stays at EV100 9.7.** The halos, tracers and smoke are lit for it. So the night comes from less
  light, not from a darker camera, and every emissive glows about 2½ stops brighter against its surroundings. That
  is the "vibrant but dark" look of the concept: deep blue, with teal, amber and halo colours that pop.
- **No light ever comes from below the horizon.** The suns are below it: they only paint a faint glow on the southern
  sky.

### 4.2 How it maps onto `lighting.rs` / `lighting.ron`

The map gets its own entry `fjord_range` in `lighting.ron`, with both styles. Nothing in `lighting.rs` has to change
for the sun, ambient, fog, sky box and grade. Proposed starting values (phase 2 tunes them on screen):

```ron
"fjord_range": (
    // VIBRANT: planet-lit polar night. The "sun" is the planet's light (planet-shine) from the NE over the fjord,
    // low and cool; it is the only shadow caster. The play spaces are lit by their own lamps (section 4.3).
    vibrant: (
        sun: (color: (0.55, 0.72, 1.0), illuminance: 1600.0, azimuth_deg: 45.0, elevation_deg: 16.0,
              shadows: true, shadow_depth_bias: None, shadow_normal_bias: None),
        ambient: (color: (0.45, 0.58, 0.95), brightness: 150.0, interior_brightness: 900.0),
        fog: (color: (0.09, 0.14, 0.28), intensity: 1.0, start_m: 250.0, end_m: 1800.0),
        sky: (brightness: 900.0, image: Some("maps/fjord_range/sky/sky_cube_strip.png"), clear_color: (0.05, 0.08, 0.16)),
        grade: (tonemapping: TonyMcMapface, exposure_ev100: 9.7, post_saturation: 1.12, bloom: 1.4),
    ),
    // ORIGINAL (the map has no older look): a brighter, flatter night for anyone who wants it plain; the same
    // directions, about one stop more light, no extra saturation or bloom.
    original: (
        sun: (color: (0.7, 0.8, 1.0), illuminance: 3200.0, azimuth_deg: 45.0, elevation_deg: 16.0, shadows: true,
              shadow_depth_bias: None, shadow_normal_bias: None),
        ambient: (color: (0.6, 0.7, 1.0), brightness: 320.0, interior_brightness: 900.0),
        fog: (color: (0.12, 0.18, 0.32), intensity: 1.0, start_m: 300.0, end_m: 2000.0),
        sky: (brightness: 1100.0, image: Some("maps/fjord_range/sky/sky_cube_strip.png"), clear_color: (0.07, 0.1, 0.2)),
        grade: (tonemapping: TonyMcMapface, exposure_ev100: 9.7, post_saturation: 1.0, bloom: 1.0),
    ),
),
```

- **Sun = planet-shine.**
  - The planet stands opposite the hidden suns, so it is near full and the brightest thing in the sky. Its light comes
    from the **NE (azimuth 45°), 16° up**, cool blue-white.
  - Seen from the deck, targets facing the shooter are **back-lit and rim-lit from the right**: a free silhouette
    edge. The floodlights fill their fronts.
  - Bots' shadows stretch toward the shooter across the snow, so a shadow points at its bot.
  - **Shadows:** this light is the only shadow caster (2 cascades on MEDIUM, reach about 60 m: the deck and the near
    field). Far targets stand on a **soft dark blob** (a decal) under their pad instead.
- **Ambient:** a low navy-blue sky light (about a third of VIBRANT day). Shadows stay deep blue, never black.
  `interior_brightness` stays at 900, so the interior volumes (`interiors.ron`) tune the deck, the Ready Room, the
  halls, the tunnel and the Recoil Lab as they do elsewhere.
- **Fog:** deep navy, far out. It starts at 250 m and ends at 1800 m, so the 300 m line takes about 3 % and the
  500 m line about 16 %. It is depth for the far mountains, never a veil over targets.
- **Sky:** a painted cube strip (section 5) holds the stars, the aurora and the southern twilight glow. The planet and
  the moons are drawn on top (section 5).
- **Grade:** TonyMcMapface at EV 9.7, with a little more saturation (1.12) and bloom (×1.4). The holo signs, strips,
  halos and the aurora glow at BLOOM ON, and still read as flat bright colour at BLOOM OFF.
- **The twilight variant** (question 1, option C): the same entry, but the key comes from the S at 3° (the suns'
  glow, warm teal), with about twice the ambient and a sky strip with a bright southern horizon band.

### 4.3 Lamps (punctual lights; none casts shadows)

| Where | Lights | Kind | Aim |
|---|---|---|---|
| Field flood masts (12 m, on the berm tops, every 50 m from 25 to 275 m) | 12 | spot, about 50° cone, warm white 4000 K | pools of about 2 500–3 500 lux on the target lines: about twice the planet-shine, front-lighting what faces the deck |
| Tunnel (400 and 500 m lines) | 4 | spot | the same pool level as the field, framed by ceiling strips |
| Deck, one per bay | 8 | spot, narrow, downward | the bench and the shooter; keeps the gun readable under the roof |
| Arena corner masts | 4 | spot | the whole floor; pads add their own glow |
| Grenade yard | 3 + 2 points in the kill house | spot / point | the pitch, the pit and the kill house rooms |
| Movement course | 6 | spot | the tower, jet wall, gap and zipline ends; the edges glow on their own |
| Ready Room | 4 | point | as an interior |
| Side ranges (pads) | 4 | point | the pads only; the targets are holograms |
| **Total** | **about 47** (≤ 24 in any one view) | | |

- **Units:** Bevy gives a spot light's power in lumens and spreads it like a point light (I = lm / 4π, whatever the
  cone). So a mast that lights its pool at 3 000 lux from 30 m needs about 34 M lm. Phase 2 sets the lumens in data
  from the wanted lux at the pool.
- **The night look comes mostly from emissive surfaces, not lamps:** teal light strips on the HQ and the deck,
  amber hazard edges, holo signs, holo lane lines, the course's edge strips, the arena pads and the lit tunnel ribs.
  They cost nothing per pixel beyond their own surface.

### 4.4 Target readability at every range

| Range | What makes it read |
|---|---|
| 0–50 m (lanes, arena, drills) | front light from the deck downlights and floods; a range target's halo (tier colour; no halo shows over players, DIRECTION_LOG 42: their shield is read with the SCAN); a thin **holo rim** on range targets; drill targets are self-lit holo spheres and plates |
| 50–150 m | a flood pool on each target line; graphite targets against **bright snow**; the planet-shine back rim; halos |
| 150–300 m | flood pools, the snow, the plates' self-lit ring (red-orange, see 6.1); the dark blob shadow seats each target |
| 400–500 m (tunnel) | bright targets in a lit, dark-walled frame: the most readable spot on the map; halos |

- **The holo rim** is a range-only target rim, made from the ally-rim shader idea (`ally_rim.wgsl`) in the target
  colour. It must stay a thin line: concept 02 shows that a whole-body tint is too much (section 10).
  - It is on for all range targets and drills.
  - It is **off in the arena round** if the user wants that round to feel like a match (DIRECTION_LOG 17: in matches,
    enemies look plain).
- **Halos never change:** tier colours (T1 white-grey, T2 blue, T3 violet, T4 gold) and the weight-class size and shape,
  as in every map, so the range teaches the real read.
- **Snow as a bright ground:** packed snow with a light blue-white albedo of about 0.7, not 0.9, so it doesn't blow out
  under the floods. Under the planet-shine it reads as pale blue; in the flood pools, warm cream. Dark graphite
  dummies stand out against it like ink on paper. That is why the field, berms and arena floor are snow and the lanes
  carry no grey gravel (the concept's gravel becomes snow).

### 4.5 The aurora

- **As a vibrant accent: yes.** A teal-green aurora with violet crowns arcs from the NW over the north to the east,
  20–60° up.
  - It sits above the cliffs and the fjord, never behind the targets: they stand against the cliff and the tunnel, at
    0–5° elevation.
  - It ties the sky to the teal accent palette.
- **Phase 2a:** painted into the sky strip (no cost).
- **Phase 2b:** a few slow ribbon meshes on the sky layer with a scrolling noise shader, additive (about 6 meshes,
  under 0.1 ms).
- **It gives no light.** Its colour is in the sky only, and the ambient is tinted the faintest teal.
- Question 2 asks: none, painted, or animated.

### 4.6 Interiors (DIRECTION_LOG 31)

These are interior volumes: no planet-shine, lit by their own lamps and strips.
- the deck under its roof
- the Ready Room and the halls
- the concourse
- the Recoil Lab
- the kill house's roofed room
- the tunnel

## 5. The sky

- **The planet:** low and huge over the fjord mouth to the NE.
  - Size and position: about 32° across, centre at azimuth 45° and 15° up. Its lower third sinks behind the far
    mountains.
  - Phase: gibbous, lit from the SW (the suns are behind the viewer, under the southern horizon).
  - Look: the same planet as the hub's (`hub.ron`: Earthlike, seed 3.7, the same colours, slow clouds), with a bright
    blue atmosphere rim.
  - From the deck, it fills the right half of the downrange view above the fjord.
- **The moons:** three small ones. Ice-moon art is this moon itself, so it is not in its own sky.

| Moon | Azimuth | Elevation | Size |
|---|---|---|---|
| range moon (grey) | 300° | 28° | 3° |
| ocean moon (teal) | 110° | 38° | 4° |
| desert moon (orange) | 172° | 24° | 3.5° |

- **The twin suns:** 7° below the southern horizon, behind the HQ. They are not drawn: a faint warm-teal twilight band
  sits on the S horizon (polar night's noon glow).
- **Stars and the aurora:** a dense starfield and a faint galactic band (the hub's star look), plus the aurora (4.5).
- **How it is drawn (recommended):**
  - **Planet and moons:** the hub's sky system (`hub/sky.rs`, `shaders/hub_sky.wgsl`), with shader spheres on a sky
    render layer drawn by a sky camera at infinity. It is already written, matches the hub and turns slowly. The cost
    is one extra camera pass of about 6 meshes, with no shadows and no physics.
  - **Stars, aurora, twilight band and far haze:** a Krea2-painted equirect sky, processed into a cube strip like the
    Showhome's (`maps/showhome_v3/sky/PROMPT.md`).
  - The game view does not draw the sky layer today, so this is a phase 2 code task.
  - The cheaper fallback paints the planet and moons into the strip too: zero cost, but static.
- **Far scenery:** low-poly snowy mountains as a painted backdrop ring, across the fjord and up the valley. The
  fjord is one water plane with a dark blue painted surface and the planet's reflection streak (environment map, no
  screen-space reflections).

## 6. The look

### 6.1 Vibrant but true to the fjord, and "more futuristic"

- **Base night palette:** navy sky (#0E1A33 → #1C2E52), snow (lit #DCE8F5, shadow #6F86A8), granite (#3A4250 with snow
  ledges), dark water (#0F2236).
- **The facility** (from the concept): cream composite panels (#E8DFC9), graphite frames (#2B2F36), **teal light
  strips** (#3FE0D0, emissive), **amber** accents (#FFB23F) for hazard edges, steps and floodlight warmth.
- **Holo colours, by meaning:**
  - **Teal** = information: boards, consoles, lane lines and the scoreboard.
  - **Red-orange** (#FF5A2E) = **"shoot this"**: drill targets, plate rings and target rims. It is the complement of
    teal, so it pops against the navy and the snow. It is clearly apart from the T4 gold halo and is never used for
    allies (DIRECTION_LOG 17: allies are never red).
- **"More futuristic":**
  - The **holo scoreboard** over the arena, holo station consoles at every bay, booth, throw spot and the course start,
    and the holo ops table.
  - Floating holo distance signs over each field line, as glowing bars and markers. Distance numbers are drawn by
    the game's own UI font, never painted into textures.
  - The lit tunnel's ribs, and the course's edge strips.
- **What it is not:** sci-fi chrome. Clean painted surfaces, chunky bevels, near-future 2060s (DIRECTION_LOG 31).

### 6.2 Materials and textures to make with Krea2 (phase 2)

All are made with `tools/comfy_gen.py --tileable` (Krea2, no LoRA), stylized hand-painted, and graded to the vibrant
set. They are 2048 px unless noted. Each material gets its `phys` id (`art/briefs/MAP_MATERIALS_SPEC.md`).

| Texture | Use | `phys` |
|---|---|---|
| packed snow, wind-swept | field, arena floor, paths | `snow` (new, ask) or `sand` meanwhile |
| snow drift / sastrugi | berms, backstops, drifts against walls | `snow` / `soil` |
| granite with snow ledges (triplanar) | cliffs, the tunnel portal, the mountainside | `concrete` (rock stops) |
| shore ice with teal cracks | shore ice, frozen puddles, floes | `ice` (new, ask) or `paving` |
| frozen gravel and grit | the beach, path edges, the grenade yard floor | `gravel` |
| cream composite panel (seams, soft wear) | HQ, concourse, stand | `cladding` |
| graphite powder-coated metal | frames, masts, rails, benches | `metal_heavy` |
| dark anti-slip deck composite | deck, nest, stand, throw deck | `concrete` |
| cool cast concrete | kill house, lob wall, tunnel lining, Recoil Lab | `concrete` |
| ribbed tunnel panel | tunnel walls and ceiling | `sheet_metal` |
| course rubber, teal and amber | course pads and platforms | `plastic` |
| dark slate holo floor | side-range yards (a faint grid comes from the shader) | `concrete` |
| bone-painted target steel | plates and plate trees | `metal_heavy` |
| far mountains band (4096 × 1024, not tiling) | the backdrop ring | none |
| night sky panorama (4096 × 2048, equirect) | the sky strip: stars, aurora, southern glow | none |

- **Snow and ice need physical ids:** `MAP_MATERIALS_SPEC.md` asks before new ids are invented. Phase 2 asks the
  user for `snow` and `ice`; meanwhile it uses the closest ids.
- **Holograms are shader materials,** not textures: teal and red-orange emissive with scanlines and a soft edge.

### 6.3 The art pass (phase 3, DIRECTION_LOG 37: "the map feels kinda cheap")

The bar: the theme B concepts, the night concepts and the Showhome v3 kit's level of detail, within 700 k triangles.
The kit stays procedural (headless Blender, `assets/maps/fjord_range/src/`):

- **`kit_terrain.py`:** the land.
  - **Cliffs:** strata cliffs along the art's cliff foot. Rock bands with big flat facets and snowy ledges climb
    from a snow drift at the foot (it hides the collision's 2 m steps) to the mountainside. Facets that face up hold
    snow.
  - **The heightfield:** one faceted heightfield for the mountainside and far mountains.
  - **The snow ground:** smooth, with lumps, wall drifts, trodden paths and a tint that never repeats.
  - **Snow banks** on the berms and the backstop.
  - **The water,** the shore bank, shore ice and floes.
- **`kit_buildings.py`:** every brush dressed face by face.
  - Exterior walls: cream panels between chamfered dark pilasters, a plinth, a cornice, recessed lit windows and
    teal strips.
  - Interiors: a dark wainscot, cream panels, an acoustic band and a teal dado.
  - Roofs with wind-drifted snow, and ceilings with lights.
  - Area pieces:
    - the HQ's corner blocks, hangar door, entrance portals, antennas and landing-pad markings;
    - the deck's beams and bay light bars;
    - the tunnel's portal, lining, ribs, lights and the 400 and 500 m gantries;
    - the side rooms' holo target walls;
    - the arena's stand railing, downlights and scoreboard frame;
    - the grenade yard's rings and pit rim.
- **`kit_props.py`:** one detailed piece in each box of the level's prop list (`vetf_sim` `fjord_range::props`); the
  ones that are new to this pass bring their own collision. Plus signs, cable runs and steam.
- **Textures** (`gen_textures.py`, `process_textures.py`): new painted rock with strata, soft clean snow, trodden
  snow, ice, cream, graphite, concrete, fabric and a lit room interior for the windows, plus procedural hazard
  stripes, signs and steam.
- **Review renders:** `art/briefs/fjord_range/phase3/`, with the rock and snow before and after at close, 20 m and
  200 m.

## 7. The tutorial route (first sketch; built after the map)

DIRECTION_LOG 35: "this should be able to be used as the tutorial map". A new player walks one loop around the HQ. Each
station's holo console says what to do and waits until it is done. Every step can be skipped.

| # | Where | Teaches | Done when |
|---|---|---|---|
| 1 | Ready Room, spawn | look, walk, sprint, crouch; the loadout rack | the player reaches the holo ops table |
| 2 | Ready Room, halo wall | **the SCAN** (DIRECTION_LOG 42: no halo shows over players): hold the crosshair on a Light, a Medium and a Heavy mannequin about a second each; the readout shows its shield per body part (tier colours, cores) and its weight class; the cooldown (the scan reads players today: mannequins and range targets need it added) | the player has scanned all three |
| 3 | Deck, bay B1 | shoot a standing bot at 10 m, then 25 m; ADS; **the halo breaks before health**; a headshot | 3 kills |
| 4 | Deck, bay B1 | **mag check** (T): the gun turns its magazine window and an estimate card shows. **There is no counter.** Reload when it reads low | one check, then one reload |
| 5 | Deck, bay B1 | a strafing bot on the lane track; counter-strafe | 2 kills |
| 6 | Side range S1 | a 30 s GRIDSHOT round (aim speed) | the round ends |
| 7 | Grenade yard, T2 and T3 | tap vs hold throws; a smoke; a grenade through the kill house window | a dummy inside is hit |
| 8 | Grenade yard, blast pit | **health per zone:** step into a molotov briefly; the HUD shows burnt legs; heal with the heal ring (H), a dressing on the legs | the legs are healed |
| 9 | Movement course | sprint, slide under the gate, mantle, jet up the wall, jet over the water gap, ride the zipline | the finish line |
| 10 | Arena | the final: a short random-spawn round (headshots), on the scoreboard | the round ends |
| 11 | Sniper nest (optional) | a 300 m shot, then 500 m into the tunnel | one hit each |

The **range's EXACT ammo toggle** (DIRECTION_LOG 18: a personal toggle, off by default) stays **off** during the
tutorial, so new players learn the mag check.

## 8. Performance budget

- **The bar:** the user runs Showhome v3 at 270–320 fps and Valorant at close to 500 (i9-14900KF, RTX 5080). This
  map aims for **≥ 450 fps at the same settings**.
- **What drives the cost:** DESIGN_DELTAS 84 found the frame CPU-bound, paid per mesh entity, per view and per shadow
  cascade. So the fjord range is **built merged from the start** (one mesh per material per 32 m cell, the
  `map_perf` merge), not merged afterwards.

| Item | Budget | For scale (Showhome v3 / opt) |
|---|---|---|
| mesh entities drawn, any view | ≤ 600 (≤ 1 200 in the map) | 7 526 / 1 337 |
| triangles drawn | ≤ 700 k | 1.27 M |
| shadow casters | ≤ 300 entities, ≤ 400 k triangles; planet-shine only, 2 cascades, about 60 m | 979 (889 k) |
| punctual lights | ≤ 50 in the map, ≤ 24 in a view, **no shadowed punctual lights** | 1 |
| textures | ≤ 48 images, ≤ 600 MiB estimated; 2048 px max except the sky | 186, 2.2 GiB |
| alpha-blended meshes | ≤ 40 (holo panels, glass, aurora); no alpha-tested foliage near play | 150 |
| parallax | none (or only the deck floor on HIGH) | 2 738 meshes |
| decals | ≤ 60 (target blob shadows, hazard edges) | 169 |
| live bots at once | ≤ 32 across the map (arena ≤ 6 up at a time; drills use holo targets, not bots) | — |
| sky layer | ≤ 12 meshes (planet, moons, atmosphere, aurora ribbons) | — |
| main world per update (headless census) | ≤ 2 ms | 7.9 / 2.8 ms |

- **What keeps it cheap:**
  - Big simple forms (cliffs, berms, a box tunnel) and one water plane.
  - Emissive light instead of lamps.
  - Holo targets in the drills.
  - Few trees: a handful of snow-laden conifers far up the slopes, opaque low-poly.
  - The walls of the side ranges, the HQ and the arena hide most of the map from most places.
- A `map_perf` census test (as in delta 84) pins these counts in phase 2.

## 9. Building it (phase 2, for planning)

- **Kit:** a procedural modular kit in Blender (DIRECTION_LOG 11), never TRELLIS or image-to-3D.
  - Script-built from `fjord_layout.py`, like The Yard's blockout from `layout_data.py`.
  - Textured with the Krea2 set above, exported as merged `.glb` per zone (in LFS).
- **The map module:** a `vetf_sim` map (`maps/fjord_range.rs`) ported from `fjord_layout.py`. It carries the
  collision, spawns, ziplines, the water reset volume and the station anchors for the range modes' data.
- **Data:**
  - `lighting.ron` gets the `fjord_range` entry (4.2).
  - `maps.ron` gets the map on `ice_moon`.
  - The holo text uses the game's UI font.
- **Order:** blockout and collision first, so the user can playtest sizes. Then the kit and textures, then light and
  sky, then the holo dressing.

## 10. The concept images

Location: `art/briefs/fjord_range/`, with all of them on `contact_sheet.jpg`. They were made with Krea2 in ComfyUI,
and `gen_concepts.py` holds every prompt and seed.
- **Edits of the theme B concepts** (`--ref`, the wrapper's identity edit): the overviews and the deck views. They keep
  the concept's buildings and layout and change the season, the time and the sky.
- **Text-to-image for the new places:** the arena, the grenade yard, the side range, the scoreboard and the tunnel. They
  use the same style prompt the theme B concepts were made with. The identity edit keeps its reference's composition
  even at a low strength, so it could not draw a new place.

| Image | Shows |
|---|---|
| `01_overview_night.jpg` | the recommended look: planet-lit polar night, snow, the planet over the fjord, the aurora |
| `02_deck_view_night.jpg` | from a bay: flood pools, halos. The red-orange "holo rim" came out as a full red tint, far too strong |
| `02_deck_view_night_v2.jpg` | the same with no rim: dark graphite robots read clearly on the bright snow |
| `02b_deck_view_holo_board.jpg` | from a bay: floodlight masts, a holo board over the field, the planet |
| `03_arena_random_spawn.jpg` | the arena from the stand: bots rising from glowing hatches, the holo scoreboard, floods |
| `04_grenade_yard.jpg` | the throw deck, the kill house, dummies around a marker, a smoke dome on the ground |
| `05_side_range_drill.jpg` | a side range: a dark walled yard, a red-orange holo target grid, the sky above |
| `06_holo_scoreboard.jpg` | the holo scoreboard above the arena's backstop |
| `07_tunnel_sniper_lane.jpg` | the lit tunnel portal in the cliff with targets inside |
| `08_overview_twilight.jpg` | darkness option C: blue-hour twilight with the suns' glow on the horizon |
| `09_overview_deep_night.jpg` | darkness option A: deep night, the planet a crescent, lit only by the facility |
| `sky_01_planet_aurora.jpg` | the hub's planet huge over the fjord, three moons, stars, the aurora |
| `sky_02_planet_no_aurora.jpg` | the same sky without the aurora |

**What the images settle for phase 2:**
- **Snow carries the night:** in 01 and 02v2 the targets read on the snow without help.
- **The target rim must stay a thin line:** a whole-body tint (02) reads as a team colour. Phase 2 tries a 1–2 px rim
  past 100 m only, judged on screenshots.

## 11. Questions for the user

The coordinator asks these as popups. The images are under `art/briefs/fjord_range/`; the diagram is
`design/maps/range/diagrams/fjord_layout.png`. The default is the first option in each row.

| # | Question | Images | Options (default first) |
|---|---|---|---|
| 1 | How dark should the polar night be? | `01_overview_night.jpg`, `09_overview_deep_night.jpg`, `08_overview_twilight.jpg` | **planet-lit polar night** (01) / deep polar night (09) / blue-hour twilight (08) |
| 2 | Do you want the aurora? | `sky_01_planet_aurora.jpg`, `sky_02_planet_no_aurora.jpg`, `01_overview_night.jpg` | **yes, painted into the sky; animate it later if you like it** / yes, animated from the start / no aurora |
| 3 | How long should the sniper lane be? | `07_tunnel_sniper_lane.jpg`, `01_overview_night.jpg`, the diagram (panel A) | **300 m open field plus a lit tunnel to 500 m** / 300 m like The Yard / a 500 m open field |
| 4 | How big should the random-spawn arena be? | `03_arena_random_spawn.jpg`, `06_holo_scoreboard.jpg`, the diagram (panel B) | **46 × 60 m, bots at 8–56 m** / compact 30 × 36 m, 5–30 m / large 60 × 90 m, out to 80 m |
| 5 | Side ranges for the Aim Lab drills: how many, and how enclosed? | `05_side_range_drill.jpg`, the diagram (panel B) | **4 open-air ranges with walls, 2 booths each (8 spots)** / 4 indoor rooms / 6 open booths without walls |
| 6 | Where does the grenade yard go? | `04_grenade_yard.jpg`, the diagram (panel B) | **south-west, against the cliff, next to the side ranges** / east by the shore, past the arena / out on the main field at 100–150 m |
| 7 | What happens to The Yard (the current range moon map)? | `design/maps/range/diagrams/site_layout.png`, `01_overview_night.jpg` | **keep it as a second range for now; decide after you playtest the fjord** / the fjord range replaces it / keep both for good |
| 8 | How much of the movement course do you want? | `01_overview_night.jpg`, the diagram (panel B) | **all of it, moved onto the shore (the jet gap becomes water)** / a short loop: sprint, slide, jet, zipline / all of it plus a water section (zipline to an ice floe) |
