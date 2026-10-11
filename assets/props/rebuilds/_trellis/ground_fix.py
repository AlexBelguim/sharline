"""Level a TRELLIS model's underside before process_vehicle.py (2026-10-11, the caravan).

  blender -b --factory-startup -P assets/props/rebuilds/_trellis/ground_fix.py -- <in.glb> <out.glb> <y0> <y1>

process_vehicle.py grounds the lowest point and then checks the tyres at the four corners of the footprint, which suits
a car. A caravan has its axles in the middle and a jockey wheel at the drawbar: TRELLIS left the jockey wheel 7 cm
below the main tyres, and the corner check then sank the model 19 cm into the ground. This script takes the lowest
point of the band y0..y1 (fractions of the length from the front, -Y; the main wheels) as the ground and lifts every
vertex below it up to it (the jockey wheel gets a flat spot). Run process_vehicle.py through run_vehicle.py with
VEH_NO_TYRE_SHIFT=1 afterwards, so the corner check does not move the model again.
"""
import sys

import bpy
import numpy as np

argv = sys.argv[sys.argv.index("--") + 1:]
src, dst, f0, f1 = argv[0], argv[1], float(argv[2]), float(argv[3])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=src, merge_vertices=True)
meshes = [o for o in bpy.data.objects if o.type == "MESH"]
for o in meshes:
    mw = o.matrix_world.copy()
    o.parent = None
    o.matrix_world = mw
for o in [o for o in bpy.data.objects if o.type != "MESH"]:
    bpy.data.objects.remove(o, do_unlink=True)
bpy.ops.object.select_all(action="DESELECT")
for o in meshes:
    o.select_set(True)
bpy.context.view_layer.objects.active = meshes[0]
if len(meshes) > 1:
    bpy.ops.object.join()
ob = bpy.context.view_layer.objects.active
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
P = np.array([tuple(v.co) for v in ob.data.vertices])
lo, hi = P.min(0), P.max(0)
band = (P[:, 1] >= lo[1] + f0 * (hi[1] - lo[1])) & (P[:, 1] <= lo[1] + f1 * (hi[1] - lo[1]))
zg = float(P[band, 2].min())
n = 0
for v in ob.data.vertices:
    if v.co.z < zg:
        v.co.z = zg
        n += 1
ob.data.update()
print("GROUND_FIX lowest %.4f, band ground %.4f (%.1f%% of the height above it), %d vertices lifted" % (
    lo[2], zg, 100 * (zg - lo[2]) / (hi[2] - lo[2]), n))
bpy.ops.export_scene.gltf(filepath=dst, export_format="GLB", use_selection=False)
