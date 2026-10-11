# Rain's ship: first room layout

This is the first room layout for the menu hub that DIRECTION_LOG item 22 asks for. It is a first pass, made for the user to react to. The art direction is **A, "lived-in
explorer"** (the user's pick). Read it together with the concept art in this folder (`README.md`). Where an
image and this layout disagree, the layout wins on sizes and positions, and the images win on mood and
materials.

![layout](layout/ship_layout.png)

The diagram is drawn by `layout/draw_ship_layout.py`, which writes `ship_layout.png` and `ship_layout.svg`.
It is to scale, in metres, with the nose on the left. In Blender, the ship's nose will face −Y like every
other asset (`art/STYLE_GUIDE.md`), so Rain's right, the starboard side, is −X.

## 1. Goals

- **One ship console UI with two ways in.** There is no separate flat menu (section 3).
- **Walking is optional and short.** The interior is **32 m** from the canopy glass to the closed ramp and
  10 m wide, on one deck. Every station is a few seconds away (section 4), but the player never has to walk:
  ESC opens the same console anywhere.
- **The game opens looking out of the cockpit window** (the boot camera, section 3). There is no UI, only the
  planet, moons and twin suns. From there the player presses ESC for the console, or turns around and walks
  the ship. This replaces the old main menu.
- **In the ship, Rain only walks and sprints.** She has no jetpack and no slide. She holds a gun only on the
  hold's practice lane.

## 2. Rooms (front to back)

| # | Room | Size (m) | Contents | Status |
|---|---|---|---|---|
| 1 | **Cockpit** | 6 × 7.2 | The canopy wraps about 180° around the pilot seat. It has the flight console with the main console screen, a co-pilot seat, the comms console (starboard) and the ship's log (port). | build first |
| — | **Spine aisle** | 16 × 2 | It runs from the cockpit to the hold, and every room opens off it. | build first |
| 2 | **Lounge** | 6 × 4 (port) | A sofa bench under a long porthole onto the planet, a low table and plants. | build first |
| 3 | **Galley** | 4 × 4 (starboard) | A counter with a cooktop, a kettle, cupboards and open shelves, a fold-down table and two stools. | build first |
| 4 | **Bunk** | 4 × 4 (starboard) | Rain's bunk in a wall alcove, with a curtain, a blanket and a reading light. | build first |
| 5 | **Head** | 2 × 4 (starboard) | The washroom. Its door stays closed. It exists so the ship reads as a home. | shell |
| 6 | **Locker** | 4 × 4 (port) | The gear locker, a halo stand and a mirror pad. | build second |
| 7 | **Workbench bay** | 6 × 4 (port) | **Reserved for the hideout.** Today it is an empty shell: a workbench along the hull wall, empty shelves and a crane rail. | shell now |
| 8 | **Hydroponics bay** | 6 × 4 (starboard) | **Reserved for the hideout.** Two rows of grow racks go here later. | shell now |
| — | **Drop-pod hatch** | Ø 1.5 | A floor hatch at the front of the hold, over the belly-docked drop pod (section 6). It is also where guests board (section 4b). | with the exterior |
| 9 | **Cargo hold** | 10 × 10, 5 m high | **Cargo storage**: crates and cases strapped under nets along both walls, and the closed ramp at the tail. **One improvised practice lane** about 8 m long runs between the stacks: a folding table with the practice gun at the near end, and one round target board on a stand in front of sandbags at the far end. | build third |

**The full gun range is not in the ship.** It lives on its own **range moon** (section 5), and players
reach it from PLAY like any other place. The hold's lane is only for a quick feel of the current loadout.
The range options, including the personal exact-ammo toggle (DIRECTION_LOG 18), belong to the range moon.

**Further hideout rooms.** If the hideout needs more space than bays 7 and 8 ("and so on"), two more slots
are possible:
- a mezzanine above the front half of the hold, reached by a ladder; the hold has 5 m of height, so this adds
  2 × (5 × 4) m without making the ship longer;
- a 4 m spine extension between the bays and the hold, which makes the ship 36 m long.

## 3. Boot camera and the ship console

### Boot camera (what the game opens on)

- **Where:** Rain sits in the pilot seat. The view is first person from her eye point, about 1.15 m above
  the cockpit floor, 2.4 m behind the canopy glass, pitched about 5° up.
- **What fills the frame:** the canopy, with the big planet in the lower right, the moons spread across the
  middle and the two suns in the upper left: a big white sun with a small orange companion.
- **Edges:** only a little of the flight console and the canopy frame shows, along the bottom edge and the
  sides.
- **No UI at all:** no logo, no prompts, no menu.
  - **ESC hint (default):** a faint "ESC" hint fades in at the bottom edge after **8 s** idle, and fades out
    on any input.
  - The user can change this (setting `ui.boot_esc_hint_delay_s`, where 0 = off). It is still open for the
    user's final word.
  - The concept image shows no hint.
- **From here:**
  - **ESC** opens the ship console on PLAY. The camera tilts down about 0.4 s onto the console screen.
  - **F**, looking at the console, does the same.
  - **Moving** stands Rain up and starts walk mode.
- **Idle:** the planet turns slowly, clouds drift, and the companion sun's warm rim light slides across the
  cockpit. This is the "attract" screen.

### The ship console: one UI, two ways in

Every menu function lives in **one ship console UI**. It is styled like the cockpit screens: style A's
honey wood and slate bezel, cream and sage panels, and one violet accent for the selected item.

- **Navbar** across the top: **PLAY · LOADOUT · FRIENDS · HISTORY · SETTINGS · QUIT**.
  - PLAY holds the star map (planets, modes, maps) and leads to Host / Join and the lobby.
  - The lobby stays one full screen inside the console (DIRECTION_LOG 15).
- **Way in 1: ESC, anywhere in the ship.** The console opens on the last-used tab. ESC again, or the back
  key, closes it. Nobody ever has to walk.
- **Way in 2: walk up to a station and press F.** The same console opens on that station's tab, and the
  camera frames the station (table below). Closing it returns the camera to first person where Rain stands.
- **In a match, ESC** opens the existing in-match ESC menu (DIRECTION_LOG 18 and the mockups). It is not
  the ship console.

| Station | Marker | Opens the console on | Camera framing while it is open |
|---|---|---|---|
| **Pilot seat** | F | **PLAY** | Rain sits, in first person. The camera tilts down from the boot view onto the flight console: the console screen fills the lower 60% of the view, and the canopy with the planet, moons and suns fills the top. |
| **Comms console** | C | **FRIENDS** | Standing, square on to the comms screen, which fills about 70% of the view. The co-pilot seat and canopy edge sit at the frame's sides. |
| **Ship's log** | L | **HISTORY** | Standing, square on to the log screen. A wall shelf with keepsakes from past matches sits beside it. |
| **Locker + mirror pad** | K | **LOADOUT** | The camera pulls out to **third person** in front of Rain on the mirror pad, with her halo, weapon and weight class readable. The loadout panel sits on the right half, mounted on the open locker door. |
| **Bunk** | B | **SETTINGS** | Rain sits on the bunk edge. The view is first person, looking at a small wall screen beside the reading light. "Rest" lies down: an idle view of the porthole. |
| **Sofa** | S | (none, rest only) | Rain sits. An idle view out of the long porthole at the planet: an AFK spot while waiting for friends. |
| **Practice gun** | G | (none) | Pick up the gun from the folding table, in first person with the weapon. Put it back, or walk 2 m off the lane, and it returns to the table. |

**Implementation note.** For crisp text, the console should keep drawing as screen-space UI (the existing
`bevy_ui` screens, restyled), not as a render texture. At a station, the camera blends over about 0.4 s to
a fixed framing where the in-world screen's rectangle matches the UI panel's rectangle. Players see a
diegetic screen, and the existing UI code can be reused. With ESC (way in 1), the same panel opens over a
gently blurred first-person view, with the same frame and bezel art around it.

## 4. Walking routes

The speeds are from `movement.ron`: walk 2.6 m/s, sprint 7.0 m/s. A dedicated ship walk speed of about
4 m/s would make every route under 6 s at walking pace; that number belongs in the data files.

| From the pilot seat to | Path | Distance | Walk | Sprint |
|---|---|---|---|---|
| Comms console (C) | across the cockpit | ~3.5 m | 1.3 s | 0.5 s |
| Ship's log (L) | across the cockpit | ~3.5 m | 1.3 s | 0.5 s |
| Sofa (S) | cockpit → aisle → lounge | ~9 m | 3.5 s | 1.3 s |
| Bunk (B) | cockpit → aisle → bunk | ~12 m | 4.6 s | 1.7 s |
| Locker (K) | cockpit → aisle → locker | ~14 m | 5.4 s | 2.0 s |
| Practice lane table (G) | cockpit → aisle → hold | ~21 m | 8.1 s | 3.0 s |

Every door off the aisle is an open archway or an auto-slide door, so no "open door" interaction is needed.
Bays 7 and 8 are closed for now.

## 4b. Friends in your ship

**Decided by the user:** while friends are in your lobby, they appear in **your** ship as Rain characters and
walk around.

- **Whose ship:**
  - A lobby lives in the **host's ship**.
  - When you join a friend's lobby, the game loads their ship and you board it.
  - When you leave the lobby, or the match ends without a lobby, you are back in your own ship, in the
    pilot seat with the boot view.
- **Boarding and spawn:**
  - The ship is in orbit, so guests come aboard through the **belly hatch**, the same hatch the drop pod
    uses (x ≈ 22 m, where the aisle meets the hold). The fiction: their shuttle pod docks underneath.
  - A guest appears on the hatch with a short climb-up and a hatch-hiss sound, then steps off toward the nose.
  - There are **8 spawn pads** in the aisle between the reserved bays (x 16–22 m, two columns of four, 1 m
    apart). Each guest walks from the hatch to a free pad, or spawns straight onto it if the climb-up is
    skipped.
  - Extra guests (the 16-player extraction raids) use the same pads in a second wave, 1 s later. Since
    players don't collide, an occupied pad never blocks.
  - The host never spawns: they are already in their ship.
- **Where guests walk:** everywhere the host can, except the reserved bays 7 and 8 (closed) and the head.
  - Every guest walks and sprints only.
  - Players don't collide with each other; they pass through softly with a small push. The 2 m aisle never
    blocks.
  - Above each guest's halo floats a callsign tag, the same one as in matches.
- **Stations with guests:**
  - **ESC and every console tab work for every player.** The console is local UI, so guests use their own
    loadout, friends list and history.
  - **PLAY / the lobby:** only the host picks the destination and starts. Guests see the host's pick
    read-only, plus their own Ready toggle.
  - **Pilot seat:** the host's seat. If a guest presses F there, they get the console on PLAY (read-only),
    but they don't sit.
  - **Co-pilot seat:** a guest can sit in it and look out of the canopy, the "ride-along" view.
  - **Sofa, bunk edge, galley stools, folding table:** sit spots for anyone. One player per spot; a taken
    spot shows no F prompt.
  - **Practice lane:** one shooter at a time. Shots are cosmetic: they mark the target but never damage
    players. The gun returns to the table when the shooter steps off the lane.
- **Netcode:** the ship is a no-combat scene on the host's listen server.
  - Only movement, the seat and sit states, the lane shooter and the Ready flags are replicated.
  - Position updates run at a low rate (10–20 Hz) with interpolation, which is cheap next to a match.
  - Up to 16 Rains fit (the extraction raid size). The aisle and the hold take the crowd.

## 5. Game modes are places

Rain "visits a planet" for each mode. PLAY's star map shows the system:
- **Twin suns:** one big white main sun and a small orange companion.
- **Bodies:** a big Earth-like planet with **invented** continents (never real Earth geography) and four
  moons.

The user confirmed this mapping. The bodies' names are still open.

| Destination | Holds | Why it fits |
|---|---|---|
| **The big Earth-like planet** | **Extraction** raids (16 players, DIRECTION_LOG 21) | The extraction map is temperate countryside with rivers, woods and farms, and it reads as Earth-like. |
| **The ocean moon** (a second Earth-like body) | **TDM / FFA on Showhome** | Showhome is a half-built suburb of new 3D-printed homes, which reads as a young colony. |
| **The range moon** (slate-grey rock, mesas) | **The full gun range** (the Yard: lanes, aim lab, course, recoil lab) | The user wants the range on its own moon. The Yard's open, dusty site fits a rocky moon. |
| **The ice moon** | a future team map | It is free for new maps. |
| **The desert moon** | a future team map / FFA | It is free for new maps. |

The star map can show a mode's maps as markers on the body's globe. Its first version can be a flat list
next to the map.

## 6. Match start: the drop-pod launch replaces the loading screen

**Decided by the user:** there is **no loading screen**. The drop-pod launch is the loading screen.

1. The host presses Start in the lobby. Every player's view cuts from the ship to the exterior shot.
2. **The 3–4 s shot:**
   - the ship holds over the target body (the extraction planet, the ocean moon, the range moon and so on);
   - the belly hatch opens and the pod drops, its retro-thrusters fire, and it falls toward the body;
   - the twin suns are in the sky.
   - It plays the same for everyone, so it hides the map load for host and guests alike.
3. **If the map is still loading after the shot** (on a slow disk, or a guest syncing), the shot holds on a
   loop: the pod falls through cloud layers over the target body, with a small, unobtrusive progress mark.
   The loop never shows a separate screen.
4. When the map is ready and the shot has played for at least 3 s, the view cuts to the player's spawn.
5. **Coming back:** after a match, the view cuts straight back to the ship, to the pilot seat with the boot
   view. Guests come back to the host's ship while the lobby persists. A reverse "pod docking" shot is a
   later nice-to-have.

**What the shot needs:**
- the same planet shader as the cockpit;
- the **exterior ship model** at a mid level of detail;
- one drop pod;
- one camera path per body, or a single path with the body swapped.

It does not need the interior. Each body's colour comes from its planet-shader parameters, so the target
reads at a glance.

## 6b. The exterior: the chosen design

**Decided by the user:** the body of exterior **02** (tug with a greenhouse strip) with the **bubble canopy
of 01**, **unarmed**. See `exterior/05_chosen_merged_side.jpg` and `06_chosen_merged_three_quarter.jpg`.

How the outside maps onto this layout (nose to tail, 32 m interior inside a hull about 35 m long):

| Exterior feature | Interior room |
|---|---|
| Round glass bubble canopy with a light frame, at the nose | Cockpit (1): the boot view looks out through it |
| Raised cab behind the canopy | Cockpit rear: comms and the ship's log |
| Long glass greenhouse strip along the back | Lounge (2) and galley (3) skylights at the front; **hydroponics bay (8)** under its rear half, so the farm gets the light |
| Two big round engine pods on short side pylons, near the rear | Outboard of the bays and the hold; no interior space |
| Belly hatch with the docked drop pod | Drop-pod hatch at the front of the hold (x ≈ 22 m), which is also where guests board |
| Flat tail with a closed cargo ramp | Cargo hold (9) and its ramp (closed in orbit) |

**Modelling notes:**
- The concepts still show thin sensor rods at the nose and under the belly. Leave them out, or keep at most
  one short antenna, so nothing reads as a gun.
- The hull is A's paint: cream and sage panels, clay-red stripes, a slate-grey underside.
- The silhouette must read at 64 px: the bubble nose, the greenhouse spine and the two engine pods.

## 7. Performance budget

The hub has to cost less than a match. Target: under half of Showhome's frame time on the user's PC.

- **The planets are a shader sphere.** Each body is one sphere of about 2–5k triangles, with one shared
  planet material. The parameters are: palette, a continent / dune / mesa mask, a scrolling cloud layer, an
  atmosphere Fresnel rim, night-side darkening, and an ice-crack or crater mask for the moons. The bodies
  have no geometry detail, no physics and no shadows. They are drawn far away, on their own render layer
  (sky layer), and they rotate slowly. Six bodies cost about 25k triangles in 6 draw calls.
- **Stars:** one cubemap or a background shader. They have no geometry.
- **Twin suns:**
  - The **big white sun** is the only shadow-casting directional light. It uses 2 cascades with a shadow
    distance of about 40 m, since the whole interior is 32 m.
  - The **small orange companion has no shadows.** It is a second directional light with shadows off and
    a lower intensity, so it adds a warm rim and fill.
  - Both sun discs are billboards with bloom.
- **Interior lights:** at most 4 shadow-casting point or spot lights in the whole ship, and about 24 lights
  in total; the rest are unshadowed. The reserved bays have no lights while their doors are shut. Use
  emissive panels and baked or ambient fill where possible.
- **Geometry:** about 350k triangles and fewer than 400 draw calls for the whole interior. Reuse props from
  the v3 prop library (crates, shelves, kitchen units) at the prop quality bar (DIRECTION_LOG 21).
- **The console UI** is screen-space `bevy_ui`, so it costs about the same as the current menus.

## 8. Order of work

1. **The cockpit, the boot camera and the ship console.**
   - Block out the room, the pilot seat, the boot camera (looking out, no UI) and the tilt down to the
     console.
   - Write the planet, moon and sun shaders and the starfield, using the planet-set references (README).
   - Build the ship console UI with its navbar. Wire PLAY, LOADOUT, FRIENDS, HISTORY, SETTINGS and QUIT to
     the existing screens, opened with ESC or from the seat.
   - This step alone replaces the current main menu.
2. **The lounge, galley and bunk (the resting space).** Add walk mode (walk and sprint only), the spine
   aisle, the porthole with the planet, the sofa rest spot and the bunk station (SETTINGS).
3. **The stations:** comms (FRIENDS), the ship's log (HISTORY) and the locker (LOADOUT, third-person mirror
   view), each with its camera framing.
4. **The cargo hold:** the crates and the one practice lane with the gun on the folding table.
5. **Friends in your ship:** guests board through the belly hatch onto the aisle's spawn pads, walk and sit
   around, and the host's ship is the lobby space (section 4b).
6. **The exterior ship (02 body + 01 canopy) and the drop-pod launch shot**, which replaces the loading
   screen (section 6).
7. **The range moon** as a PLAY destination: the existing range map, reached from the star map.
8. **The hideout bays:** shells with closed doors now (bays 7 and 8), filled when the hideout is designed.
