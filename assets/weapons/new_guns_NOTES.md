# New guns: LF-3 Lanternfish and WR-8 Walrus (build notes)

DIRECTION_LOG 52 ("an energy beam rifle and a pump shotgun"). Original designs, flat ink-and-cel colours (no detail
textures). Axes: metres, Blender Z up, muzzle −Y, shooter's RIGHT = −X; origin = the pistol-grip hand position.
In glTF (what the game reads) the same points are (x, z, −y).

## Rebuild (CPU only, through the host agent)
```
B="C:/Program Files/Blender Foundation/Blender 5.2/blender.exe"
W="node F:/git/host-agent/tools/with-slot.mjs --cpu --label new-guns --"
$W "$B" -b --factory-startup --python-exit-code 1 -P assets/weapons/lf3_lanternfish/build_lanternfish.py
$W "$B" -b --factory-startup --python-exit-code 1 -P assets/weapons/wr8_walrus/build_walrus.py
$W "$B" -b --factory-startup --python-exit-code 1 -P art/mocks/new_guns/render_new_guns.py   # ink-and-cel views
python art/mocks/new_guns/make_sheet.py                                                     # new_guns_preview.png
```
`--no-export` skips the exports. Each build writes `<gun>.blend`, `<gun>_base.glb/.fbx`, `<gun>_base_lod1.glb`, its
part GLBs, `sockets.json`, `tri_counts.json`, and copies the GLBs to `game/assets/models/weapons/<lanternfish|walrus>/`.
The builds use `round5/r5lib.py` unchanged (rails, exports, LOD1, mesh checks) with their own flat materials.

## LF-3 Lanternfish (prefix `LANTERN`)
Bone body, charcoal details, teal glow. A long shroud with heat fins on both sides, a glowing coil strip under the
fins and three coil rings behind the lens, a vent hood over the fins, an octagonal cage at the front round a faceted
rime-glass crystal, a power cell slung under the receiver in a cradle (rear contact block + front hoop).

| socket | position (Blender) |
|---|---|
| `LANTERN_SOCKET_Optic` | (0, −0.0665, 0.1065) top rail |
| `LANTERN_SOCKET_Stock` | (0, 0.062, 0.054) receiver rear face |
| `LANTERN_SOCKET_Mag` | (0, −0.094, −0.016) cell well (the cell's rear face, cell axis) |
| `LANTERN_SOCKET_Under` / `_LeftHand` | (0, −0.3825, −0.0035) under rail |
| `LANTERN_SOCKET_Side_R` / `_L` | (∓0.0315, −0.467, 0.023) handguard side rails |
| `LANTERN_SOCKET_Muzzle` | (0, −0.660, 0.058) the crystal's front facet (the beam leaves here) |

Moving / driven nodes:
- `LANTERN_Trigger`: turn about local X, `pull_deg` 10 (pivot (0, −0.042, 0.006)).
- `LANTERN_Vents`: the vent hood (one mesh), slides **+Z (glTF +Y) by `stroke_m` 0.016** to open on overheat.
  Origin (0, −0.387, 0.090). Suggested row: `(node: "Vents", when: <overheat>, slide: (0.0, 0.016, 0.0), move_s: 0.12)`.
- `LANTERN_Coil` (side strips + collar rings) and `LANTERN_Lens` (the crystal, origin (0, −0.595, 0.058)) wear their
  own material named exactly **`LANTERN_glow`** (flat light teal 0.36/0.92/0.84 linear, NOT emissive in the export):
  the game sets the emissive from the heat.
- Cells: `LANTERN_cell_std` (capacity 60) and `LANTERN_cell_hc` (90, longer, with a deep booster block and a teal band).
  Each has `LANTERN_cell_<k>_Stack` (`capacity`, `segments` 8) with `_Stack_00`..`_07` glowing charge segments
  (material `LANTERN_glow`, 00 at the back), `min_rounds` = ceil((i+1)·cap/8): std 8, 15, 23, 30, 38, 45, 53, 60;
  hc 12, 23, 34, 45, 57, 68, 79, 90; `round_index` = i.
- `LANTERN_stock_std`: its own stock, origin at the Stock socket.
- Default build: base + cell_std + stock_std, 0.99 m long.

Tris: base 10,434 (LOD1 4,710), cell_std 600, cell_hc 856, stock_std 1,338; default 12,372.

## WR-8 Walrus (prefix `WALRUS`)
Shorter and much chunkier than the Bison: a deep-red slab receiver on a charcoal belly plate, a short thick barrel in a
heavy ported charcoal shroud, a squared gunmetal brake with three big ports and a brass bead, a very wide squared
charcoal pump with finger stops, transverse ribs and a brass front band, a thick red stock with a brass spacer and a
thick recoil pad. 8 gauge shells: r 0.0142, 0.064 long, pitch 0.067, brass head, yellow hull.

| socket | position (Blender) |
|---|---|
| `WALRUS_SOCKET_Optic` | (0, −0.072, 0.1255) top rail |
| `WALRUS_SOCKET_Stock` | (0, 0.058, 0.056) receiver rear face |
| `WALRUS_SOCKET_Mag` | (0, −0.200, 0.022) tube seat (receiver face, tube axis) |
| `WALRUS_SOCKET_Under` / `_LeftHand` | (0, −0.388, −0.0225) at rest, **children of `WALRUS_Pump`** |
| `WALRUS_SOCKET_Side_R` / `_L` | (∓0.035, −0.499, 0.070) shroud side rails |
| `WALRUS_SOCKET_Muzzle` | (0, −0.600, 0.070) brake face |

Moving nodes (same scheme as the Bison):
- `WALRUS_Trigger`: turn about local X, `pull_deg` 12 (pivot (0, −0.043, 0.006)).
- `WALRUS_Pump`: slides **+Y (glTF −Z) by `stroke_m` 0.10**; its children (front band, action bars, pump rail, the Under
  and LeftHand sockets) ride it. Origin (0, −0.388, 0.022).
- `WALRUS_Bolt`: rides the same stroke, `travel_m` 0.10.
- `WALRUS_LoadingGate`: turn about local X, `open_deg` 32 (hinge at its front edge, (0, −0.166, −0.0094)).
- Tubes: `WALRUS_tube_5` / `WALRUS_tube_7` with `WALRUS_tube_<n>_Stack` (`capacity`) and `_Stack_00`.. shell nodes,
  `min_rounds` = i+1 (00 nearest the receiver). Windows behind and in front of the pump; tube_7 reaches past the brake.
- `WALRUS_stock_std`: its own stock, origin at the Stock socket.
- Default build: base + tube_5 + stock_std, 0.91 m long (the Bison is ~1.01 m with a tube stock).

Tris: base 10,606 (LOD1 4,830), tube_5 1,996, tube_7 2,588, stock_std 1,938; default 14,540.

## Suggested poses (weapon_models.ron; unchanged from the guns they resemble, to be tuned in game)
- Walrus (the Bison's): `moving` as the Bison's with `turn_deg: 12.0` trigger, `slide: (0.0, 0.0, -0.10)` pump and bolt
  rows, `LoadingGate` `turn_deg: 32.0`.
  `hip: (pos: (0.16, -0.205, -0.32), yaw: 4.0, pitch: 2.0, roll: -5.0)`, `no_optic_eye: (height: 0.07, behind: 0.16)`,
  `hand: (0.2, 1.28, -0.24)`.
- Lanternfish (the Heron's, an own-stock long gun): `hip: (pos: (0.16, -0.215, -0.3), yaw: 2.5, pitch: 1.5, roll: -5.0)`,
  `no_optic_eye: (height: 0.07, behind: 0.16)`, `hand: (0.2, 1.28, -0.22)`; trigger `turn_deg: 10.0`.

## Preview
`art/mocks/new_guns/new_guns_preview.png` (both guns: right side + three-quarter), per-gun views
`<gun>_right.png`, `_left.png`, `_three_quarter.png`, and `<gun>_alt_right.png` (cell_hc / tube_7 fitted).
