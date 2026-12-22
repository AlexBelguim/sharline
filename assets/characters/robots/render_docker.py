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
tiles = [R.shoot(out.with_name(f"{out.stem}_{n}.png"), d, at, h, res=(760, 1060), lens=85, samples=smp) for n, d, at, h in views]
R.sheet(tiles, out, cols=4)
