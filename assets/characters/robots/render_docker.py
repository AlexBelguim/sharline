"""Studio pictures of a docker or the boss from its .blend.
blender -b FILE.blend --factory-startup -P render_docker.py -- PREFIX OUT.jpg [samples]"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402
import robot_lib as R  # noqa: E402

P, out, smp = (sys.argv[sys.argv.index("--") + 1:] + ["32"])[:3]
out, smp = Path(out), int(smp)
rig = bpy.data.objects[f"{P}_Rig"]
for ob in bpy.data.objects:
    if ob.type == "MESH":
        ob.hide_render = ob.name != f"{P}_LOD0"
R.studio(exposure=-0.75)  # as the white frame's comparison picture
bpy.context.scene.view_settings.look = "None"
bpy.context.scene.view_settings.view_transform = "Standard"
R.a_pose(rig, deg=62.0)
top = max((bpy.data.objects[f"{P}_LOD0"].matrix_world @ v.co).z for v in bpy.data.objects[f"{P}_LOD0"].data.vertices)
c = Vector((0, 0, top * 0.51))
views = [("f", (0.42, -1, 0.07), c, top * 1.08), ("s", (-1, -0.35, 0.06), c, top * 1.08), ("b", (-0.35, 1, 0.08), c, top * 1.08),
         ("bust", (-0.45, -1, 0.08), Vector((0, 0, top * 0.80)), top * 0.42)]
tiles = [] if "--ref-only" in sys.argv else [R.shoot(out.with_name(f"{out.stem}_{n}.png"), d, at, h, res=(760, 1060), lens=85, samples=smp) for n, d, at, h in views]
if tiles:
    R.sheet(tiles, out, cols=4)
# The approved picture's own angle and stance, for a side by side.
if "--ref" in sys.argv or "--ref-only" in sys.argv:
    import math
    from mathutils import Matrix

    def turn(bone, ang, axis):
        pb = rig.pose.bones[bone]
        h = pb.head.copy()
        pb.matrix = Matrix.Translation(h) @ Matrix.Rotation(math.radians(ang), 4, axis) @ Matrix.Translation(-h) @ pb.matrix
        bpy.context.view_layer.update()

    R.a_pose(rig, deg=76.0, elbow=0.0, legs=5.0)
    turn("upperarm_r", 14, "X"), turn("lowerarm_r", -78, "X"), turn("lowerarm_r", 30, "Z")
    turn("upperarm_l", -12, "X"), turn("lowerarm_l", -38, "X"), turn("lowerarm_l", -18, "Z")
    turn("neck_01", 12, "Z"), turn("head", 14, "Z")
    R.shoot(out.with_name(f"{out.stem}_ref.png"), (-0.50, -1, 0.02), c, top * 1.04, res=(900, 1400), lens=85, samples=smp)
    R.shoot(out.with_name(f"{out.stem}_head.png"), (-0.50, -1, 0.04), Vector((0, 0, top * 0.935)), top * 0.20, res=(800, 800), lens=85, samples=smp)
