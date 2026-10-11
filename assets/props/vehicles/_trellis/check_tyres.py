"""Tyre contact check for catalog vehicles (Blender 5.2, headless, CPU only).

  blender -b --factory-startup -P assets/props/vehicles/_trellis/check_tyres.py -- <glb> [<glb> ...]

The lowest point of a TRELLIS vehicle is not always a tyre (a stray sliver under the body would set it), so the
check measures the tyres themselves: rays shot upward on a grid under each corner zone (front and rear 30 % of the
length, outer 35 % of the width each side) find the lowest surface there, and the tyre contact is the median of the
four corner minima. It should be Z = 0 (within 1.5 cm). The collision hulls' lowest point is reported too.
process_vehicle.py runs the same measurement (tyre_contact) and moves the model down when a stray part held it up.
Prints one [TYRES] line per glb and exits 1 if any is off.
"""
import json
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree


def tyre_contact(verts, polys):
    """(median corner minimum, the four corner minima) of the underside, in the verts' frame (front -Y, Z up)."""
    P = np.asarray(verts, dtype=float)
    bvh = BVHTree.FromPolygons([tuple(v) for v in P], [tuple(p) for p in polys])
    lo, hi = P.min(axis=0), P.max(axis=0)
    L, W = hi[1] - lo[1], hi[0] - lo[0]
    corners = []
    for ya, yb in ((lo[1], lo[1] + 0.3 * L), (hi[1] - 0.3 * L, hi[1])):
        for xa, xb in ((lo[0], lo[0] + 0.35 * W), (hi[0] - 0.35 * W, hi[0])):
            zs = []
            for y in np.linspace(ya, yb, 12):
                for x in np.linspace(xa, xb, 6):
                    hit = bvh.ray_cast(Vector((float(x), float(y), float(lo[2]) - 1.0)), Vector((0, 0, 1)))[0]
                    if hit is not None and hit.z < lo[2] + 0.5 * (hi[2] - lo[2]):
                        zs.append(hit.z)
            corners.append(min(zs) if zs else None)
    found = [c for c in corners if c is not None]
    return (float(np.median(found)) if found else None), corners


def main():
    bad = 0
    for glb in sys.argv[sys.argv.index("--") + 1:]:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        bpy.ops.import_scene.gltf(filepath=glb)
        V, F, off = [], [], 0
        for o in bpy.data.objects:
            if o.type != "MESH" or o.name.startswith("COL_"):
                continue
            m = o.matrix_world
            V += [tuple(m @ v.co) for v in o.data.vertices]
            F += [tuple(i + off for i in p.vertices) for p in o.data.polygons]
            off += len(o.data.vertices)
        z, corners = tyre_contact(V, F)
        zmin = min(v[2] for v in V)
        col = Path(glb).parent / "collision.json"
        czmin = None
        if col.exists():
            czmin = min(v[2] for c in json.load(open(col))["volumes"] for v in c["vertices"])
        ok = z is not None and abs(z) <= 0.015
        bad += not ok
        print("[TYRES] %-22s tyre contact %s  corners %s  mesh min %.3f  collision min %s  %s" % (
            Path(glb).stem, "%.3f" % z if z is not None else "none",
            [round(c, 3) if c is not None else None for c in corners], zmin,
            "%.3f" % czmin if czmin is not None else "-", "OK" if ok else "OFF"), flush=True)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
