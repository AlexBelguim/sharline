"""The orb rifle's shot as a short film, for Alex to judge: energy leaves the orb, gathers in the open gap and is released.
From _work/rework/rework.blend. No game code; the numbers here are for the picture only.

  sh ../gunlib/blender_run.sh orb_rifle_shot.py [--frames=20,40,47]     -> C:/vetf-target/guns/shot/f_###.png; orb_rifle_film.py makes the film"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
_p = open(os.path.join(HERE, "orb_rifle_pictures.py"), encoding="utf-8").read()
exec(compile(_p[:_p.index("C = (0,")], "orb_rifle_pictures.py", "exec"), globals())
from mathutils import Vector  # noqa: E402

FRAMES, FIRE = 84, 48                       # 24 a second; the shot leaves at FIRE
CHARGE = 12
ZG, Y0, Y1 = 0.0905, -0.324, -0.560         # the gap's middle, the emitter's tip, the front ring
ORB = Vector((0, -0.1636, 0.0858))
rnd = random.Random(4)
for o in bpy.data.objects:
    if "Sight" in o.name or "_glass" in o.name:
        o.hide_render = True
halo_col = em.inputs[0]


def emit(name, col, strength, alpha=1.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree
    n.nodes.clear()
    o, mx, tr, e = (n.nodes.new(t) for t in ("ShaderNodeOutputMaterial", "ShaderNodeMixShader", "ShaderNodeBsdfTransparent", "ShaderNodeEmission"))
    e.inputs[0].default_value, e.inputs[1].default_value, mx.inputs[0].default_value = (*col, 1), strength, alpha
    n.links.new(tr.outputs[0], mx.inputs[1])
    n.links.new(e.outputs[0], mx.inputs[2])
    n.links.new(mx.outputs[0], o.inputs[0])
    return m, e.inputs[1], mx.inputs[0]


def ball(m, r=1.0):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=20, ring_count=12, radius=r)
    o = bpy.context.object
    o.data.materials.append(m)
    for f in o.data.polygons:
        f.use_smooth = True
    return o


CORE, core_s, core_a = emit("Core", (0.16, 0.50, 1.0), 4.2)
BLUE, blue_s, blue_a = emit("Blue", (0.02, 0.22, 1.0), 3.2)
bead, thread, bolt = ball(CORE), ball(CORE), ball(CORE)
sparks = []
for i in range(54):
    src = i % 3
    if src == 0:                            # out of the emitter behind the gap
        a = Vector((rnd.uniform(-0.004, 0.004), Y0 + 0.004, ZG + rnd.uniform(-0.004, 0.004)))
    else:                                   # off a tooth, above or below
        k = rnd.randrange(7)
        a = Vector((rnd.uniform(-0.006, 0.006), -(915 + 45 * k - 322) * 0.00058, ZG + (0.0058 if src == 1 else -0.0058)))
    sparks.append((ball(BLUE), a, rnd.uniform(CHARGE, FIRE - 9), rnd.uniform(6, 10), rnd.uniform(0, 6.28), rnd.uniform(0.0009, 0.0017)))
lamps = []
for loc in ((0, 0, 0), (0, 0, 0), (0, 0, 0)):
    d = bpy.data.lights.new("shot", "POINT")
    d.color, d.shadow_soft_size = (0.15, 0.45, 1.0), 0.006
    o = bpy.data.objects.new("shot", d)
    bpy.context.scene.collection.objects.link(o)
    lamps.append(o)
root = next(o for o in bpy.data.objects if o.name.startswith("ORBRIFLE_Root"))
loose = [(o, o.location.copy()) for o in bpy.data.objects if o.parent is None and o.type == "MESH" and (o.name.startswith("ORBRIFLE_orb") or o.name.startswith("Sphere") and len(o.data.vertices) > 1500)]
smooth = lambda x: (lambda t: t * t * (3 - 2 * t))(min(1, max(0, x)))


def put(o, at, s, on=True):
    o.hide_render = not on
    o.location = at
    o.scale = s if hasattr(s, "__len__") else (s, s, s)


def pose(f):
    ch = smooth((f - CHARGE) / (FIRE - CHARGE)) if f < FIRE else 0.0
    t = f - FIRE                            # since the shot
    left = math.exp(-t / 7.0) if t >= 0 else 0.0
    kick = 0.020 * math.exp(-t / 4.5) * min(1, (t + 1) / 1.5) if t >= 0 else 0.0
    dy = Vector((0, kick, 0))
    root.location = dy
    for o, at in loose:
        o.location = at + dy
    mul.inputs[1].default_value = 0.22 + 0.55 * ch - (0.18 * left if t >= 0 else 0)       # the orb brightens, then is spent for a moment
    by = Y0 - 0.012 - (abs(Y1 - Y0) * 0.42) * ch
    shake = 0.0006 * ch
    put(bead, Vector((rnd.uniform(-shake, shake), by, ZG + rnd.uniform(-shake, shake))), 0.0008 + 0.0068 * ch ** 1.4 * (1 + 0.07 * math.sin(f * 1.9)), 0 < ch)
    ln = (Y0 - by) / 2
    put(thread, Vector((0, by + ln, ZG)), (0.0005 + 0.0016 * ch, ln, 0.0005 + 0.0016 * ch), 0 < ch)
    for o, a, born, life, ph, r in sparks:
        u = (f - born) / life
        if not 0 <= u <= 1 or f >= FIRE:
            o.hide_render = True
            continue
        e = u * u * (3 - 2 * u)
        aim = Vector((0, by, ZG))
        p = a.lerp(aim, e)
        w = 0.0036 * math.sin(math.pi * u)
        put(o, p + Vector((w * math.cos(ph + 5 * u), 0, w * math.sin(ph + 5 * u) * 0.8)), (r, r * (1 + 2.5 * math.sin(math.pi * u)), r))
    if 0 <= t <= 5:                         # the release: a bolt from the gap through the ring and away
        far = (0.30, 1.6, 3.2, 5.0, 7.0, 9.0)[t]
        near = (0.0, 0.0, 0.0, 0.05, 0.5, 3.0)[t]
        w = (0.0070, 0.0062, 0.0048, 0.0034, 0.0022, 0.0014)[t]
        put(bolt, Vector((0, Y0 - (near + far) / 2, ZG)), (w, (far - near) / 2, w))
    else:
        bolt.hide_render = True
    lamps[0].location, lamps[0].data.energy = (0, by + kick, ZG), 0.9 * ch ** 1.5 + 0.10 * left * (t >= 0)
    lamps[1].location, lamps[1].data.energy = (0, Y1 - 0.05, ZG), 5.0 * math.exp(-t / 1.6) if t >= 0 else 0.0
    lamps[2].location, lamps[2].data.energy = ORB + dy + Vector((-0.045, 0, 0)), 0.05 + 0.22 * ch
    bpy.context.view_layer.update()


only = next(([int(v) for v in a.split("=")[1].split(",")] for a in ARGS if a.startswith("--frames=")), range(FRAMES))
OUT = "C:/vetf-target/guns/shot"
os.makedirs(OUT, exist_ok=True)
sc = bpy.context.scene
sc.render.use_persistent_data = True
for f in range(FRAMES):                     # every frame is posed, so the random shake stays the same whatever is asked for
    pose(f)
    if f in only:
        G.shoot(f"{OUT}/f_{f:03d}.png", (-0.66, -0.98, 0.21), (0, -0.375, 0.062), 36, (1280, 720), 24)
sys.stdout.flush()
os._exit(0)
