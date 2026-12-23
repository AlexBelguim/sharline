"""The orb rifle without its glass sight, a hologram floating above the ring instead: a picture for Alex to judge (2026-12-23). Changes no model.

  sh ../gunlib/blender_run.sh orb_rifle_holo.py     -> C:/vetf-target/guns/shots/orb_rifle_holo_*.png"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
_p = open(os.path.join(HERE, "orb_rifle_pictures.py"), encoding="utf-8").read()
exec(compile(_p[:_p.index("want = next(")], "orb_rifle_pictures.py", "exec"), globals())
gone = [o for o in bpy.data.objects if "Sight" in o.name or "_glass" in o.name]
print("[holo] hidden:", [o.name for o in gone], flush=True)
screws = [o.name for o in bpy.data.objects if o.type == "MESH"]
print("[holo] all:", screws, flush=True)
for o in gone:
    o.hide_render = True
m = bpy.data.materials.new("Holo")
m.use_nodes = True
nt = m.node_tree
nt.nodes.clear()
o_, mx, tr, em = (nt.nodes.new(t) for t in ("ShaderNodeOutputMaterial", "ShaderNodeMixShader", "ShaderNodeBsdfTransparent", "ShaderNodeEmission"))
em.inputs[0].default_value, em.inputs[1].default_value, mx.inputs[0].default_value = (0.25, 0.65, 1.0, 1), 3.0, 0.9
nt.links.new(tr.outputs[0], mx.inputs[1])
nt.links.new(em.outputs[0], mx.inputs[2])
nt.links.new(mx.outputs[0], o_.inputs[0])
haze = m.copy()
next(n for n in haze.node_tree.nodes if n.type == "MIX_SHADER").inputs[0].default_value = 0.012
Y, Z = -0.150, 0.196                                    # above the ring, on the eye's line


def ring(r, w, a0=0, a1=360, y=Y, n=64, mat=m):
    v, f = [], []
    for i in range(n + 1):
        t = math.radians(a0 + (a1 - a0) * i / n)
        v += [((r - w) * math.cos(t), y, Z + (r - w) * math.sin(t)), (r * math.cos(t), y, Z + r * math.sin(t))]
        if i:
            f.append((2 * i - 2, 2 * i - 1, 2 * i + 1, 2 * i))
    me = bpy.data.meshes.new("holo")
    me.from_pydata(v, [], f)
    me.materials.append(mat)
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("holo", me))


ring(0.0240, 0.0009)
ring(0.0205, 0.0004)
ring(0.0240, 0.0240, mat=haze)
for a in (0, 90, 180, 270):
    ring(0.0275, 0.0024, a - 9, a + 9, n=10)
    ring(0.0170, 0.0060, a - 1.4, a + 1.4, n=3)
ring(0.0011, 0.0011, n=20)
# the light it is made of, fanning up out of the ring
for sx in (-1, 1):
    me = bpy.data.meshes.new("holo_fan")
    me.from_pydata([(sx * 0.004, Y, 0.160), (sx * 0.0052, Y, 0.160), (sx * 0.0245, Y, Z - 0.004), (sx * 0.0237, Y, Z - 0.004)], [], [(0, 1, 2, 3)])
    fan = haze.copy()
    next(n for n in fan.node_tree.nodes if n.type == "MIX_SHADER").inputs[0].default_value = 0.12
    me.materials.append(fan)
    bpy.context.scene.collection.objects.link(bpy.data.objects.new("holo_fan", me))
# something to aim at: a picture of the harbour far in front, for the aiming view only
bpy.ops.mesh.primitive_plane_add(size=1, location=(-1.72, -9, 0.62), rotation=(math.radians(90), 0, math.radians(180)))
back = bpy.context.object
back.scale = (16, 9, 1)
bm = bpy.data.materials.new("Back")
bm.use_nodes = True
bn = bm.node_tree
bn.nodes.clear()
bo, be, bi = (bn.nodes.new(t) for t in ("ShaderNodeOutputMaterial", "ShaderNodeEmission", "ShaderNodeTexImage"))
bi.image = bpy.data.images.load(os.path.join(HERE, "../../../art/mocks/capture/frames_uplink/android_uplink.png"))
be.inputs[1].default_value = 0.8
bn.links.new(bi.outputs[0], be.inputs[0])
bn.links.new(be.outputs[0], bo.inputs[0])
back.data.materials.append(bm)
SHOTS["aim"] = ((0.0, 0.34, Z + 0.004), (0, -0.4, Z - 0.012), 40)
for v in (next((a.split("=")[1].split(",") for a in ARGS if a.startswith("--views=")), ("front", "back", "right", "aim"))):
    eye, at, fov = SHOTS[v]
    back.hide_render = v != "aim"
    if v == "aim":                      # bright day behind it: a deeper colour
        em.inputs[0].default_value, em.inputs[1].default_value = (0.0, 0.28, 1.0, 1), 1.3
    G.shoot(f"C:/vetf-target/guns/shots/orb_rifle_holo_{v}.png", eye, at, fov, (1920, 1080), 40)
sys.stdout.flush()
os._exit(0)
