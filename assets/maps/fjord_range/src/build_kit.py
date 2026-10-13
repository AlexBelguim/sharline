"""Builds the fjord range's art kit in headless Blender from the map's own collision brushes and prop list
(DIRECTION_LOG 11, 35, 36, 37).

Run (from the repository root):
  cd game && cargo run -p vetf_sim --example export_brushes -- fjord_range ../assets/maps/fjord_range/_work/brushes.json assets/maps/fjord_range
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/maps/fjord_range/src/build_kit.py

Inputs: brushes.json (the collision and the kit's prop boxes, design frame), the textures in
game/assets/maps/fjord_range/textures/ (gen_textures.py + process_textures.py).
Output: game/assets/maps/fjord_range/kit.glb, its images referenced by name from textures/ (not embedded).

The pieces (phase 3, the art pass):
- kit_props.py: one detailed piece per prop box (benches, dividers, columns, masts, racks, roof plant, canopies,
  counters, lockers, cover, sandbags, barriers, crates, cases, pines), the signs and cable runs;
- kit_buildings.py: every other brush dressed face by face (facades, interiors, roofs with snow, ceilings), and the
  HQ's corner blocks and hangar door, the deck's beams and lights, the tunnel, the side rooms' target walls, the
  arena's stand and scoreboard, the grenade yard's rings;
- kit_terrain.py: the strata cliffs, the mountainside and far mountains, the snow ground, the snow banks, the water.
Meshes are joined per material in 64 m cells (the far terrain in 256 m cells); every face has a vertex colour (the
game multiplies it in). Materials are M_FJ_*, each with its `phys` (art/briefs/MAP_MATERIALS_SPEC.md). Procedural
only: no image-to-3D.
"""
import json
import math
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import bpy  # noqa: E402

import kit_buildings as B  # noqa: E402
import kit_layout as LY  # noqa: E402
import kit_props as P  # noqa: E402
import kit_terrain as T  # noqa: E402
import kitlib as K  # noqa: E402

BRUSHES = os.path.join(HERE, "..", "_work", "brushes.json")
# `-- <out.glb>` writes elsewhere (a review copy); its folder needs the textures beside it to render
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
OUT = ARGS[0] if ARGS else os.path.join(K.GAME_MAP, "kit.glb")


def field_lines(acc):
    """The field's painted lines: holo lane lines to 100 m, amber distance lines, the tunnel's lines."""
    for k in range(LY.BAY_COUNT + 1):
        lx = LY.BAY_X0 + LY.BAY_WIDTH * k
        K.box(acc, "LaneLine", lx - 0.04, 0.6, 0.0, lx + 0.04, 100.0, 0.008, skip=("bottom",))
    for d in LY.DISTANCE_LINES:
        K.box(acc, "StripAmber", -16.0, d - 0.08, 0.0, 16.0, d + 0.08, 0.008, skip=("bottom",))
    for d in LY.TUNNEL_LINES:
        K.box(acc, "StripAmber", -9.0, d - 0.08, 0.0, 9.0, d + 0.08, 0.008, skip=("bottom",))


def main():
    t_start = time.time()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    doc = json.load(open(BRUSHES, encoding="utf-8"))
    brushes, props = doc["brushes"], doc.get("props", [])
    acc = K.Acc()
    # props first: their brushes are not dressed again
    built = P.build_props(acc, props)
    P.extras(acc)
    solids = B.Solids(brushes)
    B.dress_brushes(acc, brushes, solids, built)
    B.hq(acc)
    B.deck(acc)
    B.tunnel(acc)
    B.side_rooms(acc)
    B.arena(acc)
    B.grenade_yard(acc)
    field_lines(acc)
    n_built = acc.tris
    # the land: snow ground, banks, cliffs, the mountainside and the far mountains, the water
    slabs = [(b["min"][0], b["min"][1], b["max"][0], b["max"][1]) for b in brushes
             if b["look"] == "Snow" and abs(b["max"][2]) < 1e-3 and b["min"][2] <= LY.GROUND_BOTTOM + 0.01]
    T.snow_ground(acc, slabs, T.WallField(brushes))
    for b in brushes:
        if b["look"] == "Snow" and b["kind"] == "solid" and b["max"][2] > 0.5:
            (x0, y0, _), (x1, y1, z1) = b["min"], b["max"]
            T.snow_bank(acc, x0, y0, x1, y1, z1, int(abs(x0) * 7 + abs(y0)) % 97)
    cols = T.make_columns()
    T.cliffs(acc, cols)
    T.outer_terrain(acc, cols)
    T.water(acc)
    T.shore(acc)
    objs = acc.build()
    tris = sum(sum(len(p.vertices) - 2 for p in o.data.polygons) for o in objs)
    by_mat = {}
    for o in objs:
        m = o.data.materials[0].name
        by_mat[m] = by_mat.get(m, 0) + sum(len(p.vertices) - 2 for p in o.data.polygons)
    print(f"FJORD KIT: {len(objs)} meshes, {tris} triangles ({n_built} built, {tris - n_built} land), "
          f"{len(K._mat_cache)} materials, {time.time() - t_start:.0f}s")
    print("FJORD KIT by material:", ", ".join(f"{k[5:]} {v}" for k, v in sorted(by_mat.items(), key=lambda kv: -kv[1])))
    K.export(objs, OUT)
    print("FJORD KIT EXPORTED", OUT, os.path.getsize(OUT))


if __name__ == "__main__":
    main()
