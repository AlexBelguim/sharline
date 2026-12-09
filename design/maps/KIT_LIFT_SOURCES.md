# Code worth lifting into kit pieces

The art passes stopped when the story layouts were approved (DIRECTION_LOG 66-72). Their building and set-piece code is
worth lifting into kit pieces (MAP_KIT 8.1, phases 3 and 5) rather than writing new ones. Each pass's own list, from its
final report. Paths are under `game/crates/maps/<map>/art/src/`.

**A rule to carry over:** trim never shares a plane with the collision prism or with other trim. Backs sunk 2-5 cm at
distinct depths, ends inset about 1.2 cm (LANTERN REEF went from several hundred `no_faces_flicker` hits to zero).
The shared `fighting_faces` measures plane offsets from the origin, which gives false hits a kilometre out (f32);
HOLLOW SUN checks its mesh in 16 m tiles moved to the origin. The shared check should do the same.

## RIMEWELL (`rimewell/`)

`station.rs` (cladding with seams and ribs, plinth, framed windows, doors with canopies and steps, roller doors, roof
caps, stairs and railings, pipe racks, cable trays, lights), `surface.rs` (ground decals that follow the ground: blue ice,
ruts, paths, tracks), `props.rs` (drifts, ridges, drums on pallets, survey lines, instrument masts, huts, snowcats,
sleds, snow fences, flag line), `wreck.rs` (the plane), `halls.rs` (wall band and rail, cable tray, wall fittings, oil
stains, drain channel, chain hoists).

## HOLLOW SUN (`hollow_sun/`)

- `dress.rs`: `Frame` (oriented box: `obox`, `drum`, `mark`); `wall()` with `WallLook` (plinth, ribs, eaves band, stripe);
  `roof_in` (fascia, parapet, seams, vents, hatch); window and door frames with sill, canopy, sunshade; `glass`, `planks`,
  `housing`, `truck` and `car` (wheel arches), `ac_unit`, `sign_board`, `lamp_post`.
- `fill.rs`: `buildings()` (pieces grouped into one building with one look, openings); pylons (lattice tower, insulators,
  sagging cables); the plane wreck; pipe runs with valves; dish, mast, mirror rows, conveyor, transformer, boat; post-and-
  rail and chain-link fences; boulders and scrub as vertex-coloured rock.
- `halls.rs`: industrial hall (roof trusses, pilasters with crane corbels, gantry crane with cab, turbine sets, cable
  tray, hung and wall lamps, lined walls with door holes).
- `dam.rs`: a sloped concrete face in pours (columns, courses, joints, streaks, wet line); spillway piers and radial gates;
  `clip()`.
- `vent_fx.rs`: steam plume and surge/foam ribbon as time-posed effects. `kit::fit_prop` drops zero-area faces.

## LANTERN REEF (`lantern_reef/`)

- `dress.rs`: `outer` / `inner` / `roof` with `Style` and `House` (a wall recipe from a five-colour style); `porthole`,
  `barnacles`, `weed`, `railing`, `plume`; `wreck` (the ship); `Fr` (the local-frame helper).
- `fill.rs`: `pod` (cargo container), `pipe` and `saddle`, `hut_wall` / `hut_roof`, `pump`, `membrane_rack`; furniture
  (`counter`, `shelves`, `sofa`, `bed`, `kitchen`, `partition`, `table`, `lab_bench`, `display_case`, `cold_chest`,
  `kiosk`, `terrace`); `lump` (rocks, mounds, bushes), `sea_fan`, `anemone`.
- `interiors.rs`: `turbine`, `pelican` (submarine, with `loft` and `hull_ring`), `capsule`, `trusses`, `drawers`,
  `long_counter`, `catwalk`, `shop_sign`, `grow_bed` / `crops`, `planter`, `pot_plant`.
- `seabed.rs`: `bommie`, `chimney`, `pipe_road`, `valve_house`, `pen_anchor`, `buoy`, `cables`.
- `kelp.rs`: `clump` / `stipe`.

## SKYFOOT (`plumb_line/`)

- `town.rs`: `FaceFrame` (face-local frame with per-paint trim insets); `window`, `door`, `roller`, `awning`, `sign`,
  `shop`; `massing_block` (a facade varied by building type: storeys, string courses, cornice, downpipes); `roof_kit`.
- `kit.rs`: balcony, roof tank, head house.
- `halls.rs`: a whole warehouse/hangar dresser (clerestory, fascia and stripe, sliding leaves or roller doors, trusses with
  hanging lamps, purlins, ridge vents, guard rail, `hangar_floor` marks).
- `base.rs`: the lattice collar (ring beams, X-braces, gussets, guy cables), the octagonal Lamp House, the Processional's
  paving with lamps.
- `far.rs`: the fogless skyline mesas (pre-hazed paints, inside the sky dome).
- `desert.rs`: `blob`, `stones`, `ruts`, `wire` (natural ground detail only).
- Paint note: trim on layer-0 paints (SignalOrange) fights what it sits on; trim paints need layer 1.

## HULLFALL

Added when its pass reports.
