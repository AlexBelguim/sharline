# Basement parking: the asset fixes (for the extension rebuild)

The user says the shader and texture problems are worst in the basement parking (ShowhomeFull,
`game/assets/maps/showhome_v3/extension/extension.glb`). A read-only diagnosis found these. The game-side fixes
(an interior lighting and fog volume, the sun's shadow distance, parallax cost) are being done in code by the lead
session. These are the parts that belong in your extension build. Put them in the pending rebuild.

1. **One featureless material everywhere.**
   - **Cause:** every basement surface uses `concrete_smooth`. Its albedo barely varies, its normal map is flat and
     its ORM is constant, and its only detail is a ±4 % blotch that repeats every 2 m. In game that reads as a grid
     of squares and radial streaks at grazing angles.
   - **Fix:** give the floor, walls, ceiling and columns their own materials:
     - an epoxy or asphalt-like floor with wear and tyre polish in the lanes;
     - printed or board-formed concrete on the walls;
     - a darker, rougher ceiling;
     - painted column bases (a yellow and black band is fine; no text).
   - Add large-scale macro variation (10–20 m) so no 2 m repeat can show. Generate the textures with the local
     Krea2 / Qwen (see the brief's "Local image models" section).
2. **Lighting.**
   - **Cause:** 13 work lamps, 27–36 m apart, with no exported range (Bevy uses 20 m), give about 930 lux under a
     lamp and about 4 lux between them. With no shadows, they also light through walls and slabs.
   - **Fix:**
     - About 40 lamps on the column grid, along the lanes.
     - An exported KHR light `range` of 22–25 m.
     - At least 1 m from walls and shafts.
     - Intensity about 2–3× the current value. The game lowers indoor ambient to about 110, so lamps matter more
       now.
     - Add lamps by the ramp, in the east wing (x 423–451), and in the north and south strips, which have none.
3. **Misplaced fixtures.**
   - `EXT_ParkingWorkLamp.010` at design (415, 761, −0.55) is half inside lift shaft 1's west wall, and its light
     sits on the wall face and lights the shaft. Move it to about x 413.5.
   - Six housings under buildings 0–2 (lamps 000, 001, 003, 004, 010, 011) have their tops at −0.25, but the
     ceiling there is the slab underside at −0.22, which leaves a 3 cm slot of light. Mount every housing at its
     local ceiling height (`parking_report.json` `temporary_work_lights`).
4. **Parking paint.**
   - **Cause:** `M_V3_BasementParkingPaint` reuses the cladding textures (soft contrast, about 1.6:1, and a blotch
     every 2.4 m).
   - **Fix:** a dedicated line paint, about 2–3× brighter than the floor, white and yellow, slightly worn.
5. **Better lighting, optional.** Bake ambient occlusion (or indirect light) onto a second UV set and export it as
   the material's `occlusionTexture` with `texCoord: 1`. Bevy reads it, and it darkens corners, under-slab edges
   and behind columns for every viewer. If you do this, tell the user, so the game's indoor ambient is not lowered
   twice.
6. **Optional:** lower the tops of walls and columns 1 mm under the deck's top face (coplanar faces, invisible now).

Validate with `cargo run -p vetf_sim --example build_mode_check -- showhome_v3` from `game/`. Re-export the
extension, and commit your own work (format and stage only the files you change).
