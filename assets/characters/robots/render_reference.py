"""The A1 beside the user's picture: the frame stood like the robot in it, seen from the same side.

    blender -b --factory-startup --python-exit-code 1 assets/characters/robots/a1/a1.blend \
        -P assets/characters/robots/render_reference.py -- a1 [--samples 48]

Writes `art/briefs/player_robots/models/<id>_vs_reference.jpg`: the picture's robot (`<id>/reference.png`), the same
view, then the front three-quarter the picture does not show.
"""
import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import robot_lib as R  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("frame")
ap.add_argument("--samples", type=int, default=48)
A = ap.parse_args(sys.argv[sys.argv.index("--") + 1:])
rig = bpy.data.objects[f"{A.frame.upper()}_Rig"]
rig.animation_data.action = None
for ob in bpy.data.objects:
    if ob.type == "MESH" and (ob.name.endswith("_LOD1") or ob.name.endswith("_Arms")):
        ob.hide_render = True
R.studio(exposure=-0.75)
bpy.context.scene.view_settings.look = "None"
bpy.context.scene.view_settings.view_transform = "Standard"
R.a_pose(rig, deg=74.0, elbow=16.0, legs=4.0)
# The robot in the picture looks to its left; its fingers hang curled.
for bone, deg, axis in [("neck_01", 10, "Z"), ("head", 14, "Z")]:
    pb = rig.pose.bones[bone]
    h = Matrix.Translation(pb.head.copy())
    pb.matrix = h @ Matrix.Rotation(math.radians(deg), 4, axis) @ h.inverted() @ pb.matrix
    bpy.context.view_layer.update()
tmp = Path(bpy.app.tempdir)
C = Vector((0, 0.03, 0.86))
a = R.shoot(tmp / "ref_view.png", (1.0, 0.62, 0.03), C, 1.76, res=(700, 1560), lens=85, samples=A.samples)
b = R.shoot(tmp / "front_view.png", (0.62, -1.0, 0.05), C, 1.76, res=(700, 1560), lens=85, samples=A.samples)
ref = R.HERE / A.frame / "reference.png"
R.log("renders:", R.sheet([ref, a, b], R.RENDERS / f"{A.frame}_vs_reference.jpg", cols=3))
