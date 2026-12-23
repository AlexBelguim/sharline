"""Pictures of the baked orb shotgun in the painting's light, from _work/rework/rework.blend (build_orb_shotgun.py makes it).

  sh ../gunlib/blender_run.sh orb_shotgun_pictures.py [--views=right,front,back,left,orb]     -> C:/vetf-target/guns/shots/orb_shotgun_*.png"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
from r5rework import G, R, bpy  # noqa: E402

ARGS = list(R.ARGS)
bpy.ops.wm.open_mainfile(filepath=os.path.join(HERE, "_work", "rework", "rework.blend"))
if "Glow" not in bpy.data.materials:        # baked with --no-pictures: the light is not in the file yet
    _b = open(os.path.join(HERE, "..", "orb_rifle", "build_orb_rifle.py"), encoding="utf-8").read()
    exec(compile(_b[_b.index("def principled("):_b.index("_studio = G.studio")].replace("ORBRIFLE", "ORBSHOT").replace("radius=0.043", "radius=0.046"), "build_orb_rifle.py", "exec"), globals())
    _studio = G.studio
    navy()
# the glow: strongest at the orb, gone before the ring
nt = bpy.data.materials["Glow"].node_tree
mr = next(n for n in nt.nodes if n.type == "MAP_RANGE")
mr.interpolation_type = "LINEAR"
mr.inputs[1].default_value, mr.inputs[2].default_value, mr.inputs[3].default_value, mr.inputs[4].default_value = 0.72, 0.03, 0.0, 1.0
pw, mul = nt.nodes.new("ShaderNodeMath"), nt.nodes.new("ShaderNodeMath")
pw.operation, mul.operation = "POWER", "MULTIPLY"
pw.inputs[1].default_value, mul.inputs[1].default_value = 2.2, 0.60
to = [k.to_socket for k in mr.outputs[0].links]
nt.links.new(mr.outputs[0], pw.inputs[0])
nt.links.new(pw.outputs[0], mul.inputs[0])
for t in to:
    nt.links.new(mul.outputs[0], t)
em = next(n for n in nt.nodes if n.type == "EMISSION")
em.inputs[0].default_value, em.inputs[1].default_value = (0.20, 0.50, 1.0, 1), 0.8
C = (0, -0.203, 0.055)
SHOTS = {"right": ((-1.55, C[1], C[2]), C, 31), "left": ((1.55, C[1], C[2]), C, 31), "front": ((-0.92, -1.10, 0.32), (0, -0.215, 0.045), 37),
         "back": ((-0.62, 0.72, 0.34), (0, -0.12, 0.06), 42), "orb": ((-0.34, -1.02, 0.16), (0, -0.43, 0.055), 28)}
want = next((a.split("=")[1].split(",") for a in ARGS if a.startswith("--views=")), list(SHOTS))
for v in want:
    eye, at, fov = SHOTS[v]
    G.shoot(f"C:/vetf-target/guns/shots/orb_shotgun_{v}.png", eye, at, fov, (1920, 1080), 48)
sys.stdout.flush()
os._exit(0)
