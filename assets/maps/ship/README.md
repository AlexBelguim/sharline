# Rain's ship: the interior (menu hub)

Procedural Blender architecture for the hub in `art/briefs/ship_hub/LAYOUT.md` (v3), in style A, "lived-in
explorer": honey wood and fabric over painted metal, in sage, clay, cream and slate, with plants. No TRELLIS, no
ComfyUI. Every texture is made by `make_ship_textures.py` (PIL) or reused from `art/textures` and the Showhome v2
families. The galley units, fridge, armchair, rugs, dresser, bathroom fixtures and a few hold props come from the v3
furniture sets. They are placed closed and without stains, because Rain's ship is looked after.

## Files

| Path | What |
|---|---|
| `game/assets/maps/ship/ship_interior.glb` | The interior: one mesh per room and material, KHR_lights_punctual lights, and every socket as an empty. |
| `game/assets/maps/ship/textures/` | The GLB's images, with content-hashed names (the Showhome v3 scheme). |
| `game/assets/maps/ship/collision.json` | 207 convex volumes. Schema 1, design frame, inside `dot(n,p) <= d`, as in Showhome v3. |
| `game/assets/maps/ship/foliage.json` | 47 `FOL_` volumes (bush and climber) for the foliage system, schema 1 like Showhome v3. |
| `game/assets/maps/ship/sockets.json` | Every socket, with design and Bevy positions, forward and up vectors and extras, plus the light list. |
| `game/assets/maps/ship/ship_exterior.glb`, `ship_exterior_lod1.glb`, `ship_exterior_sockets.json` | The ship's outside, with LOD1 for far views (see "The exterior" below). |
| `game/assets/maps/ship/drop_pod.glb`, `drop_pod_sockets.json` | The drop pod (see "The drop pod" below). |
| `build_exterior.py`, `ship_exterior.py`, `ship_pod.py`, `render_exterior.py` | The exterior and pod builders and their renders. They write `ship_exterior.blend`, `drop_pod.blend` and `exterior_report.json`. |
| `assets/maps/ship/build_ship.py` | Builds everything and exports. Run it with `-- --render all` to also render. |
| `ship_lib.py`, `ship_shell.py`, `ship_cockpit.py`, `ship_living.py`, `ship_stations.py`, `ship_bays.py`, `ship_hold.py`, `ship_dressing.py` | The builders: library, shell and aisle, cockpit, lounge/galley/bunk/head, locker, the two bays, hold and hatch, small dressing. |
| `render_ship.py` | Renders into `renders/`. The planet, moons, suns and stars are render-only. |
| `verify_ship.py` | Checks the export. See "Checks" below. |
| `make_contact_sheet.py` | Writes `renders/_contact_sheet.jpg` and `art/briefs/ship_hub/_built_vs_concept.jpg`. |
| `ship_interior.blend` | The built scene (Git LFS). |

To rebuild, run these from the repo root:

```
"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/ship/build_ship.py -- --render all
python assets/maps/ship/verify_ship.py
python assets/maps/ship/make_contact_sheet.py
```

## Frame and conventions

- **Design frame (Blender, collision.json):**
  - metres, Z up, the deck at Z = 0;
  - **Y = LAYOUT's "metres from the canopy glass"**: 0 at the canopy base at the nose, 32 at the ramp. The nose
    faces -Y, as every asset does.
  - **X = -LAYOUT y**: starboard (Rain's right when she faces the nose) is -X, and port is +X.
- **Bevy:** `(x, y, z)_design -> (x, z, -y)_bevy`. The GLB root node is `SHIP_Interior`, at the origin.
- **Socket orientation:** each socket node's Bevy `Transform::forward()` (local -Z) is its facing or view
  direction, and its local +Y is up. A `CAM_*` node's GlobalTransform can therefore be copied straight onto a
  camera. `sockets.json` lists `forward_bevy` for every socket, and `verify_ship.py` checks it against the GLB.
- **Socket extras** (glTF node extras):
  - `kind`: station, camera, spawn_pad, hatch, gun_rest or target;
  - `key`: the LAYOUT marker key, e.g. F;
  - `tab`: the console tab the station opens;
  - `sit`: true at a sit spot;
  - `cam`: the station's camera node;
  - `fov_v_deg` or `fov_h_deg`: a suggested field of view;
  - `note`: what the socket is for.
- **Screens:** every in-world screen is a `SCREEN_*` mesh node with extras: `width_m`, `height_m`, `centre_design`
  and `centre_bevy`, `normal_design`, `right_design`, `up_design`, and `tab`. Use these to match the screen-space UI
  panel to the screen (LAYOUT section 3, implementation note). The screen textures are placeholder glyphs only, with
  no text.
- **Moving parts are their own nodes, with their origin at the pivot:**
  - `DOOR_head`, `DOOR_workbench`, `DOOR_hydroponics`: slide doors, closed. Extras: `slide_axis_design`,
    `slide_open_m`. Each has a collider whose `parent` is the door.
  - `DOOR_locker`: Rain's locker door, open 90°. It carries `SCREEN_locker` as a child.
  - `HATCH_drop_pod_cover`: the hatch grate, hinged on its port edge, `hinge_axis_design` [0,1,0].

## Sockets

### Stations and their cameras

| Socket | Key | Opens | Notes |
|---|---|---|---|
| `STATION_pilot_seat` | F | PLAY | Sit. The eye point is `BOOT_CAM`. Host only (`host_only`): a guest gets PLAY read-only and stays standing. |
| `CAM_pilot_seat` | | | Tilts down onto `SCREEN_pilot`, which fills about the lower 60%, with the canopy above (`fov_v_deg` 50). |
| `BOOT_CAM` | | | The opening view: the pilot's eye, 1.15 m up and 2.4 m behind the glass, pitched 5° up, no UI (`fov_h_deg` 90 suggested). |
| `STATION_copilot_seat` | F | (none) | Sit. The ride-along view. |
| `CAM_copilot_seat` | | | Looks out of the canopy. |
| `STATION_comms` | C | FRIENDS | Stand at the starboard cab wall. |
| `CAM_comms` | | | Square on to `SCREEN_comms`. |
| `STATION_log` | L | HISTORY | Stand at the port cab wall. The keepsake shelves are beside it, on the cab's rear wall. |
| `CAM_log` | | | Square on to `SCREEN_log`. |
| `STATION_sofa_0` .. `_3` | S | (none) | Four sit spots on the lounge bench under the long porthole, facing into the room. |
| `CAM_sofa_0` .. `_3` | | | AFK views of the bench and the window. |
| `STATION_galley_stool_0`, `_1` | F | (none) | Sit at the fold-down table. |
| `CAM_galley_stool_0`, `_1` | | | Idle views of the table and the galley porthole. |
| `STATION_bunk` | B | SETTINGS | Sit on the bunk edge. |
| `CAM_bunk` | | | Looks at `SCREEN_bunk`, beside the reading light. |
| `CAM_bunk_rest` | | | "Rest": lying down, with a view of the bunk porthole (`rest_cam`). |
| `STATION_locker` | K | LOADOUT | Rain stands on the mirror pad, facing the camera (`third_person`). `interact_design` is the spot in front of the locker. |
| `CAM_locker` | | | Third person: Rain left of centre, her halo and weight class readable, and the open locker door with `SCREEN_locker` on the right half. |
| `STATION_range` | G | (none) | The shooter's spot at the folding table. Extras: `lane_min_design` and `lane_max_design` (2D), `one_shooter`. |
| `CAM_range` | | | First person down the lane. |
| `STATION_range_stool` | F | (none) | Sit on the folding stool beside the table. |
| `CAM_range_stool` | | | An idle view of the lane. |

### Other sockets

| Socket | What |
|---|---|
| `SPAWN_PAD_0` .. `_7` | Guest pads in the aisle by the hatch: two columns 1 m apart (x = ±0.5), with rows at y = 20.6, 19.3, 18.0 and 16.7. Pad 0 is nearest the hatch. All face the nose. |
| `HATCH_drop_pod` | The belly hatch, at the front of the hold (y = 22). Guests climb up here and step off toward the nose. `cover` names the grate node, and `pod_top_design` is the docked pod's top, about 1 m below the deck. |
| `GUN_practice` | Where the practice gun rests on the folding table, muzzle down the lane. |
| `TARGET_range` | The centre of the target board's face (radius 0.4 m), facing the shooter. Shots are cosmetic. |

The pads sit 0.3 m nose-ward of the LAYOUT rows (17.0 to 20.9), so pad 0 clears the hatch ring.

## Lights

There are 24 KHR_lights_punctual lights, LAYOUT's budget. They are exported in RAW units: the intensity is the
Blender watts, so Bevy lumens = 4π × watts. Bevy spawns glTF lights unshadowed. The node extra `shadows: true` marks
the two that should cast shadows: `LIGHT_lounge_main` and `LIGHT_locker_key` (a spot on the mirror pad). All the
others are unshadowed:
- three in the aisle;
- the cockpit cab, comms and log;
- the lounge lamp;
- two in the galley;
- the bunk's reading light and main light;
- the locker fill;
- four in the hold, the target spot and the table light;
- two in each reserved bay: `LIGHT_workbench_main` and `_bench`, and `LIGHT_hydroponics_main` and `_grow` (the grow
  bars glow).

The bay lights carry the node extra `bay`, so the hub can switch a bay off while its door is shut. The suns are the
game's: the big white one is the only shadowed directional light (LAYOUT section 7). `verify_ship.py` fails if the
ship goes over 24 lights or 2 shadowed ones.

## Collision

There are 207 convex volumes, in the same format as `game/assets/maps/showhome_v3/collision.json`:
- **Walkable:**
  - every floor (the top is at Z = 0, down to -0.3);
  - the mirror pad;
  - the hatch grate (`COL_hatch_cover`, parented to the cover node);
  - `COL_hatch_frame` over the whole deck opening.
- **Walls, the hull, ceilings, the ramp and furniture:** one box or hull each.
- **Glass:** the canopy and the hull windows are `glass`, each with a coincident `player_clip`, as in Showhome.
- **Door colliders:** their `parent` is the door node.

`verify_ship.py` checks two things. First, every volume against the game's validation (allowed phys, at least 4
planes, unit normals, every vertex inside every plane). Second, 22 walk-route points: a standing capsule must fit
at each one, over a walkable floor. The points cover the cockpit, the aisle, every doorway and room, the mirror pad,
the hold lane and both sides of the hold.

Sit spots are the `STATION_*` sockets with `sit: true`.

## Foliage

Leafy plants follow the foliage system. Each plant is a `FOL_<name>` volume in `foliage.json` (`bush` or
`climber`, tint `sage_hedge`), plus a `FOL_<name>` node in the GLB that holds finished stylized leaves (a
double-sided leaf material). The pots, cords and soil are ordinary room geometry. If the hub turns on the foliage
system for these volumes, hide the `FOL_` nodes, as Showhome does with its hedge proxies. Otherwise they can stay
as they are.

## Budgets (build_report.json)

| | Ship | LAYOUT target |
|---|---|---|
| Triangles | 208k | about 350k |
| Mesh primitives (draw calls) | 347, of which 47 are `FOL_` plant nodes | under 400 |
| Lights | 24, 2 shadowed | about 24, at most 4 shadowed (the brief asks for one or two) |
| GLB | 15 MB of geometry with tangents, plus 9 MB of textures beside it | |

The heaviest rooms are the hold (39k triangles), the galley (25k, mostly the library units), the lounge (17k) and
the cockpit (17k).

## The exterior: `ship_exterior.glb` and `ship_exterior_lod1.glb`

This is concept 02's tug body with 01's bubble canopy, unarmed (DIRECTION_LOG 23; LAYOUT section 6b). It is
built by `ship_exterior.py` through `build_exterior.py`. It is painted in style A: cream and sage panels, a clay
stripe, a slate underside and a honey-gold canopy frame. It has no gun barrels and no sensor rods, only one short
antenna and a sensor dome on the cab roof.

It uses the interior's design frame and lines up with it:
- **Canopy:** the glass (`EXT_canopy_glass`) is the cockpit's glass surface, and the honey frame is the outside of
  the cockpit's ribs.
- **Cab and body:** the cab skin is the cockpit cab shell's outer surface, and the body clears every interior wall.
- **Greenhouse strip** (`EXT_greenhouse_glass`, x ±4.3, y 6.6 to 21.0): it covers the lounge and galley skylights
  at the front and the hydroponics bay under its rear half. Its planted deck has dark covers over the interior
  skylights (`EXT_skylight_covers`). Hide that node if the exterior is ever shown together with the interior.
- **Windows:** the lounge window and the galley and bunk portholes show on the hull where they are inside.
- **Belly:** the docking collar rings the hatch well, and cradle clamps hold the docked pod.
- **Engines:** the two engine pods sit on short pylons outboard of the hold.

| Socket | What |
|---|---|
| `POD_DOCK` | Where `drop_pod.glb`'s root goes when docked: (0, 22, -1.0), under `HATCH_drop_pod`. Its forward is the pod's nose and its up is the pod's top. |
| `CAM_launch_0` .. `_3` | Camera keys for the 3–4 s launch shot, with extras `t_s` (0, 1.0, 2.2, 3.5) and `fov_v_deg`. Key 0 is a wide shot with the pod docked. Key 1 is under the belly as the pod drops. Key 2 is above and behind the falling pod. Key 3 follows it down. The target body is below the ship (design -Z). |
| `POD_DROP_0` .. `_3` | The pod's root at the same times. Its forward is the nose and its up is its top: the pod tips nose-down as it falls, with its retro-thrusters firing from key 1. |
| `ENGINE_port`, `ENGINE_stbd` | The engine exhaust centres, thrust along +Y, for FX. |

Every socket also records `up_design` and `up_bevy` in `ship_exterior_sockets.json`, as the interior's sockets do.
LOD1 (`ship_exterior_lod1.glb`) is for far views. It has fewer segments, none of the small parts, and keeps only
`POD_DOCK`.

| | LOD0 | LOD1 |
|---|---|---|
| Triangles | 22k | 4.7k |
| Mesh primitives | 27 | 20 |
| GLB | 1.4 MB | 0.3 MB |

## The drop pod: `drop_pod.glb`

This is a one-seat capsule (concept exterior/04), built by `ship_pod.py`.
- **Size:** 3.2 m long, radius 0.85.
- **Local frame:** the origin is the docking point, which is the ship's `POD_DOCK`. The pod's axis runs along Y,
  0.9 m below the origin, with the nose at -Y and the top at +Z. Docked, the root's transform is `POD_DOCK`'s.
- **Fit:** the docking hatch (ring radius 0.46) meets the ship's collar, which has an inner radius of 0.8. The hull
  matches the stand-in seen through the ship's hatch grate: the same radius, length and clay bands.

| Node or socket | What |
|---|---|
| `DOOR_pod` | The side door on the port side, closed. It is hinged on its lower edge; rotate it about the pivot's +Y (design, the pod's axis) by up to +100° and it swings out and down. |
| `HATCH_pod_top` | The docking hatch on top. The pilot climbs down through it from the ship's well. Hinge axis X. |
| `GLASS_pod_nose` | The nose window. |
| `SEAT_pod` | Rain's seat, facing the nose window. |
| `CAM_pod_inside` | First person from the seat, looking out of the nose window (`fov_v_deg` 70). As the pod falls nose-down, the body rushes up through the window. |
| `THRUSTER_0` .. `_3` | The four retro-thruster nozzle exits. The plume points along the pod's +Y. |

The pod has one light, `LIGHT_pod_cabin` (14 W, unshadowed), plus a light strip along the cabin top. It is 7.8k
triangles and 23 primitives. The plumes in the renders are render-only.

To rebuild the exterior and the pod:

```
"C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/ship/build_exterior.py -- --render all
```

## Renders

The renders are in `renders/`, in Cycles. Only the space outside (planet, moons, the twin suns and stars) is
render-only; every interior light in them is an exported game light.
- `01_boot_view`
- `02_cockpit`
- `03_console`
- `04_comms_log`
- `04b_cab_rear`
- `05_lounge`
- `06_galley`
- `07_bunk`
- `08_locker`
- `09_workbench_bay`
- `10_hydroponics_bay`
- `11_hold_lane`
- `12_aisle`
- `13_overview` (a cutaway with the roof hidden)
- the exterior: `20_ext_side`, `21_ext_three_quarter`, `22_ext_rear_top`, `23_ext_belly_pod`, `25_ext_lod1`
- the launch shot keys: `24_launch_0` .. `_3`, rendered from the `CAM_launch_*` sockets with the pod at
  `POD_DROP_*`
- the pod: `30_pod`, `31_pod_door_open`, `32_pod_inside` (from `CAM_pod_inside`, the pod tipped nose-down)

`renders/_contact_sheet.jpg` shows them all. `art/briefs/ship_hub/_built_vs_concept.jpg` sets each room beside its
concept image.
