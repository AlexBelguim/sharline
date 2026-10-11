# Rain's ship: first room layout

This is the first room layout for the menu hub that DIRECTION_LOG item 22 asks for. It is a first pass, made for the user to react to. Read it together with
the concept art in this folder (`README.md`). Where an image and this layout disagree, the layout wins on
sizes and positions, and the images win on mood and materials.

![layout](layout/ship_layout.png)

The diagram is drawn by `layout/draw_ship_layout.py`, which writes `ship_layout.png` and `ship_layout.svg`.
It is to scale, in metres, with the nose on the left. In Blender, the ship's nose will face −Y like every
other asset (`art/STYLE_GUIDE.md`), so Rain's right, the starboard side, is −X.

## 1. Goals

- **Menus stay fast.** The interior is **32 m** from the canopy glass to the closed ramp and 10 m wide, on
  one deck. The longest walk, from the pilot seat to the range counter, is about 21 m: 3 s at sprint
  (7.0 m/s) or 8 s at walk (2.6 m/s, `movement.ron`).
- **Nothing has to be walked to.** The flat menu overlay (ESC / Tab) stays on top and opens every screen.
  The consoles are diegetic shortcuts into the same screens, never the only way in.
- **The main menu needs no walking.** Rain starts in the pilot seat. The menu camera sits behind her and
  looks out of the canopy at the planet, its moons and the twin suns. That view is the main menu backdrop.
  She stands up when the player moves (walk mode).
- **In the ship, Rain only walks and sprints.** She has no jetpack and no slide. She carries a gun only in
  the cargo hold.

## 2. Rooms (front to back)

| # | Room | Size (m) | Contents | Status |
|---|---|---|---|---|
| 1 | **Cockpit** | 6 × 7.2 | The canopy wraps about 180° around the pilot seat. It has a co-pilot seat, the flight console, the comms console and the ship's log. The menu camera is here. | build first |
| — | **Spine aisle** | 16 × 2 | It runs from the cockpit to the hold, and every room opens off it. | build first |
| 2 | **Lounge** | 6 × 4 (port) | A sofa bench under a long porthole that shows the planet, a low table and plants (in direction A). | build first |
| 3 | **Galley** | 4 × 4 (starboard) | A counter with a cooktop, cupboards and a kettle. Two stools. | build first |
| 4 | **Bunk** | 4 × 4 (starboard) | Rain's bunk in a wall alcove, with a curtain and a reading light. Walk mode starts here when the player leaves the seat through the overlay's "walk around". | build first |
| 5 | **Head** | 2 × 4 (starboard) | The washroom. Its door stays closed. It exists so the ship reads as a home. | shell |
| 6 | **Locker** | 4 × 4 (port) | The gear locker, a halo stand that shows the current tier, coverage and weight class, and a mirror pad for the third-person loadout preview. | build second |
| 7 | **Workbench bay** | 6 × 4 (port) | **Reserved for the hideout.** Today it is an empty shell: a workbench along the hull wall, empty shelves and a crane rail. | shell now |
| 8 | **Hydroponics bay** | 6 × 4 (starboard) | **Reserved for the hideout.** Two rows of grow racks go here later. | shell now |
| — | **Drop-pod hatch** | Ø 1.5 | A floor hatch at the front of the hold, over the belly-docked drop pod (see section 5). | with the exterior |
| 9 | **Cargo hold = gun range** | 10 × 10, 5 m high | A shooting counter across the hold, three lanes with targets at 5 and 8 m, crates along the port wall, the range console and the ramp at the tail. | build third |

**Further hideout rooms.** If the hideout needs more space than bays 7 and 8 ("and so on"), two more slots
are possible:
- a mezzanine above the front half of the hold, reached by a ladder next to the counter; the hold has 5 m of
  height to spare, so this adds 2 × (5 × 4) m without making the ship longer;
- a 4 m spine extension between the bays and the hold, which makes the ship 36 m long.

## 3. Consoles: which one does what

| Marker | Console | Where | Opens |
|---|---|---|---|
| F | **Flight console** | cockpit, in front of the pilot seat | **PLAY.** It shows a star map of the system, and you pick a destination (section 4). Host / Join → lobby (the lobby stays its own full screen, DIRECTION_LOG 15). |
| C | **Comms console** | cockpit, starboard | **FRIENDS:** friend list, friend codes, status, Invite / Join (DIRECTION_LOG 22). |
| L | **Ship's log** | cockpit, port | **MATCH HISTORY** (saved per player). |
| K | **Locker** | locker room | **LOADOUT.** The halo stand and the mirror pad give the third-person preview. |
| R | **Range console** | hold, at the end of the shooting counter | **Range options:** targets, lane distance and the personal exact-ammo toggle (DIRECTION_LOG 18; off by default). |
| — | Bunk shelf | bunk | Optional. Opens **PROFILE** (callsign, player ID). Also in the overlay. |
| — | Workbench | bay 7 | Reserved for hideout crafting. |
| — | Grow racks | bay 8 | Reserved for hideout farms. |

**Settings** and **Quit** live only in the overlay.

## 4. Game modes are places

Rain "visits a planet" for each mode. The flight console's star map shows the system's bodies, and each
body holds one or more modes or maps:

| Destination | Holds | Why it fits |
|---|---|---|
| **The big Earth-like planet** | **Extraction** raids (16 players, DIRECTION_LOG 21) | The extraction map is temperate countryside with rivers, woods and farms, and it reads as Earth. |
| **The ocean moon** (the second Earth-like body) | **TDM / FFA on Showhome** | Showhome is a half-built suburb of new 3D-printed homes, which reads as a young colony. |
| **The ice moon** | a future team map | It is free for new maps. |
| **The desert moon** | a future team map / FFA | It is free for new maps. |
| **The cargo hold** | **Gun range** (offline) | It needs no travel and no loading screen. |

The flight console can show a mode's maps as markers on the body's globe. Its first version can be a flat
list next to the star map.

## 5. Match start: the drop-pod launch

When the host starts the match, every player sees a 3–4 s exterior shot. The ship holds over the target
body, and a drop pod falls from its belly toward the planet. **The map loads behind this shot.** It
replaces a loading screen, and it gives the ship an identity from outside (see the exterior silhouettes in
`README.md`). The shot needs the same planet shader as the cockpit, the exterior ship model at a mid level
of detail, and one pod. It does not need the interior.

## 6. Performance budget

The hub has to cost less than a match. Target: under half of Showhome's frame time on the user's PC.

- **The planets are a shader sphere.** Each body is one sphere of about 2–5k triangles, with one shared
  planet material. The parameters are: palette, a continent or dune mask, a scrolling cloud layer, an
  atmosphere Fresnel rim, night-side darkening, and an ice-crack or crater mask for the moons. The bodies
  have no geometry detail, no physics and no shadows. They are drawn far away, on their own render layer
  (sky layer), and they rotate slowly. Five bodies cost about 20k triangles in 5 draw calls.
- **Stars:** one cubemap or a background shader. They have no geometry.
- **Twin suns:**
  - Sun A, the large warm white one, is the only shadow-casting directional light. It uses 2 cascades with a
    shadow distance of about 40 m, since the whole interior is 32 m.
  - **Sun B, the small orange one, has no shadows.** It is a second directional light with shadows off and
    a lower intensity, so it adds a warm rim and fill.
  - Both sun discs are billboards with bloom.
- **Interior lights:** at most 4 shadow-casting point or spot lights in the whole ship, and about 24 lights
  in total; the rest are unshadowed. The reserved bays have no lights while their doors are shut. Use
  emissive panels and baked or ambient fill where possible.
- **Geometry:** about 350k triangles and fewer than 400 draw calls for the whole interior. Reuse props from
  the v3 prop library (crates, shelves, kitchen units) at the prop quality bar (DIRECTION_LOG 21).
- **The range** reuses the existing target and range code. The long lanes out of the open ramp (25 / 50 /
  100 m drone targets in space, behind a shield membrane) come later (see the open questions in
  `README.md`).

## 7. Order of work

1. **The cockpit (main menu backdrop).** Block out the room. Add the pilot seat and the menu camera. Write
   the planet, moon and sun shaders and the starfield, using the planet-set references (README section 5). Wire the flight console to PLAY.
   The menu overlay sits on top. This step alone replaces the current main menu backdrop.
2. **The lounge, galley and bunk (the resting space).** Add walk mode (walk and sprint only), the spine
   aisle, the porthole with the planet, and the bunk as the walk-mode start.
3. **The consoles:** comms for FRIENDS, the ship's log for MATCH HISTORY, and the locker for LOADOUT, with
   the halo stand and the mirror pad. Each one opens a screen that already exists.
4. **The cargo hold range:** the counter, three short lanes and the range console. Later, the ramp opens
   onto the long lanes.
5. **The exterior ship and the drop-pod launch shot** for match start, which hides the map load.
6. **The hideout bays:** shells with closed doors now (bays 7 and 8), filled when the hideout is designed.
