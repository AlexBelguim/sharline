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


def ball(m, r=1.0, fine=1):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=20 * fine, ring_count=12 * fine, radius=r)
    o = bpy.context.object
    o.data.materials.append(m)
    for f in o.data.polygons:
        f.use_smooth = True
    return o


def plasma(name, lo, hi, strength, scale):
    """Boiling energy: bright veins over deep blue, see-through between them. Returns the noise's moving W input and the strength."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, L = m.node_tree, m.node_tree.links
    n.nodes.clear()
    N = lambda t: n.nodes.new(t)
    out, mx, tr, e, no, ramp, tc, lw, add = (N(t) for t in ("ShaderNodeOutputMaterial", "ShaderNodeMixShader", "ShaderNodeBsdfTransparent", "ShaderNodeEmission", "ShaderNodeTexNoise", "ShaderNodeValToRGB",
                                                            "ShaderNodeTexCoord", "ShaderNodeLayerWeight", "ShaderNodeMath"))
    no.noise_dimensions = "4D"
    no.inputs["Scale"].default_value, no.inputs["Detail"].default_value, no.inputs["Distortion"].default_value = scale, 5, 1.6
    L.new(tc.outputs["Object"], no.inputs["Vector"])
    r = ramp.color_ramp
    r.elements[0].position, r.elements[0].color = 0.40, (*lo, 1)
    r.elements[1].position, r.elements[1].color = 0.66, (*hi, 1)
    L.new(no.outputs[0], ramp.inputs[0])
    L.new(ramp.outputs[0], e.inputs[0])
    e.inputs[1].default_value = strength
    add.operation, add.use_clamp = "MULTIPLY_ADD", True            # denser where the noise is high, thin at the rim
    lw.inputs[0].default_value = 0.35
    L.new(no.outputs[0], add.inputs[0])
    add.inputs[1].default_value = 2.6
    sub = N("ShaderNodeMath")
    sub.operation, sub.inputs[0].default_value = "SUBTRACT", -0.45
    L.new(lw.outputs["Facing"], sub.inputs[1])
    L.new(sub.outputs[0], add.inputs[2])
    L.new(add.outputs[0], mx.inputs[0])
    L.new(tr.outputs[0], mx.inputs[1])
    L.new(e.outputs[0], mx.inputs[2])
    L.new(mx.outputs[0], out.inputs[0])
    return m, no.inputs["W"], e.inputs[1]


CORE, core_s, core_a = emit("Core", (0.35, 0.68, 1.0), 6.0)
BLUE, blue_s, blue_a = emit("Blue", (0.02, 0.22, 1.0), 4.0)
HAZE, haze_w, haze_s = plasma("Haze", (0.0, 0.008, 0.22), (0.008, 0.16, 1.0), 2.6, 3.4)
BOIL, boil_w, boil_s = plasma("Boil", (0.0, 0.03, 0.60), (0.06, 0.38, 1.0), 3.4, 3.0)
core, boil, haze, bolt, sleeve = ball(CORE, 1, 5), ball(BOIL, 1, 5), ball(HAZE, 1, 5), ball(CORE), ball(BOIL, 1, 3)
tex = bpy.data.textures.new("lump", "CLOUDS")
tex.noise_scale, tex.noise_depth = 0.9, 1                                  # soft swells, no facets
wob = []
for o, k in ((core, 0.35), (boil, 0.55), (haze, 0.7)):               # lumpy, never a clean ball: the noise is read off an empty that travels
    e0 = bpy.data.objects.new("travel", None)
    bpy.context.scene.collection.objects.link(e0)
    d = o.modifiers.new("lump", "DISPLACE")
    d.texture, d.strength, d.mid_level, d.texture_coords, d.texture_coords_object = tex, k, 0.5, "OBJECT", e0
    wob.append(e0)
bpy.ops.mesh.primitive_torus_add(major_radius=1, minor_radius=0.05, major_segments=48, minor_segments=8, rotation=(math.pi / 2, 0, 0))
shock = bpy.context.object
bpy.ops.object.transform_apply(rotation=True)
shock.data.materials.append(HAZE)


def strand(m, thick):
    c = bpy.data.curves.new("arc", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution = "3D", thick, 1
    c.materials.append(m)
    o = bpy.data.objects.new("arc", c)
    bpy.context.scene.collection.objects.link(o)
    return o


def draw(o, pts, on=True):
    o.hide_render = not on
    o.data.splines.clear()
    if not on:
        return
    s = o.data.splines.new("POLY")
    s.points.add(len(pts) - 1)
    for i, (q, p) in enumerate(zip(s.points, pts)):
        q.co, q.radius = (*p, 1), 1.0 - 0.6 * i / len(pts)


def jag(a, b, r, amp, n=9):
    """A lightning line from a to b."""
    return [a.lerp(b, i / n) + Vector([r.uniform(-1, 1) * amp * math.sin(math.pi * i / n) for _ in range(3)]) for i in range(n + 1)]


arcs = [strand(CORE if i % 3 == 0 else BLUE, 0.00045 if i % 3 else 0.0007) for i in range(12)]
ringarcs = [strand(BLUE, 0.0006) for _ in range(5)]
coils = [strand(BLUE, 0.0010) for _ in range(3)]
sparks = [(ball(BLUE), rnd.uniform(CHARGE, FIRE - 6), rnd.uniform(5, 9), rnd.uniform(0, 6.28), rnd.uniform(0.0010, 0.0022), rnd.randrange(7), rnd.choice((-1, 1))) for _ in range(70)]
embers = [(ball(BLUE), Vector((rnd.uniform(-0.020, 0.020), rnd.uniform(Y1, Y0), ZG + rnd.uniform(-0.006, 0.006))), Vector((rnd.uniform(-0.0012, 0.0012), rnd.uniform(-0.003, 0.001), rnd.uniform(0.0002, 0.0014))),
           rnd.uniform(8, 26), rnd.uniform(0.0007, 0.0015)) for _ in range(40)]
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
    kick = 0.032 * math.exp(-t / 4.5) * min(1, (t + 1) / 1.5) if t >= 0 else 0.0
    dy = Vector((0, kick, 0))
    rs = random.Random(f)
    dy += Vector([rs.uniform(-1, 1) * 0.0007 * ch ** 2 for _ in range(3)])                 # the gun trembles as it fills
    root.location = dy
    for o, at in loose:
        o.location = at + dy
    mul.inputs[1].default_value = 0.22 + 0.55 * ch - (0.18 * left if t >= 0 else 0)       # the orb brightens, then is spent for a moment
    r = random.Random(1000 + f // 2)                                                      # lightning jumps every second frame
    mid = (Y0 + Y1) / 2 + 0.012 * (1 - ch)
    half = 0.020 + 0.082 * ch ** 0.8                                                      # grows until it fills the gap from the emitter to the front ring
    beat = 1 + 0.06 * math.sin(f * 1.7) + 0.05 * r.uniform(-1, 1) * ch
    squeeze = 1 - 0.45 * smooth((f - FIRE + 5) / 5) if f < FIRE else 1.0                  # drawn tight just before it lets go
    on = 0 < ch
    c0 = Vector((0, mid, ZG))
    put(core, c0, (0.0052 * ch * beat, half * 0.72, 0.0040 * ch * beat), on)
    put(boil, c0, (0.0135 * ch * beat * squeeze, half * 0.92, 0.0080 * (0.4 + 0.6 * ch) * beat), on)
    put(haze, c0, (0.0230 * ch * beat * squeeze, half * 1.08, 0.0125 * (0.4 + 0.6 * ch) * beat), on)
    for i, e0 in enumerate(wob):
        e0.location = (0, 0.06 * f + i, 0.05 * f)
    haze_w.default_value, boil_w.default_value = f * 0.10, f * 0.16
    for i, o in enumerate(arcs):                                                          # off the teeth, over the outside, into the energy
        k, up, side = r.randrange(7), r.choice((-1, 1)), r.choice((-1, 1, -1))
        a = Vector((side * 0.0062, -(915 + 45 * k - 322) * 0.00058, ZG + up * 0.0075))
        z = Vector((side * 0.012 * ch, mid + r.uniform(-0.8, 0.8) * half, ZG + r.uniform(-0.004, 0.004)))
        draw(o, jag(a, z, r, 0.0065), on and r.random() < 0.25 + 0.75 * ch)
    for i, o in enumerate(ringarcs):                                                      # from the orb to its ring
        t2 = r.uniform(0, 6.28)
        a, z = ORB + Vector((-0.004, 0.012 * math.cos(t2), 0.012 * math.sin(t2))), ORB + Vector((-0.016, 0.043 * math.cos(t2 + 0.3), 0.043 * math.sin(t2 + 0.3)))
        draw(o, [p + dy for p in jag(a, z, r, 0.006, 7)], on and r.random() < ch)
    for i, o in enumerate(coils):                                                         # three threads wind around the energy, tighter and faster
        ph, w = i * 2.094 + f * (0.25 + 0.5 * ch), 1 + 0.5 * (1 - ch)
        draw(o, [Vector((0.0165 * ch * w * squeeze * math.cos(ph + 9 * u) * math.sin(math.pi * u) ** 0.5, mid + half * (1.9 * u - 0.95), ZG + 0.0095 * ch * math.sin(ph + 9 * u) * math.sin(math.pi * u) ** 0.5)) for u in [j / 40 for j in range(41)]], ch > 0.12)
    for o, born, life, ph, rad, k, up in sparks:
        u = (f - born) / life
        if not 0 <= u <= 1 or f >= FIRE:
            o.hide_render = True
            continue
        a = Vector((0.020 * math.cos(ph), -(915 + 45 * k - 322) * 0.00058, ZG + up * 0.0085))
        put(o, a.lerp(c0, u * u) + Vector((0.006 * math.cos(ph + 5 * u), 0, 0.003 * math.sin(ph + 5 * u))) * (1 - u), (rad, rad * (1 + 3 * u), rad))
    for o, a, v, life, rad in embers:                                                     # what is left drifts off
        put(o, a + v * max(t, 0) * 1.6, rad * max(0.05, 1 - t / life), 0 <= t < life)
    if 0 <= t <= 7:                         # the release: a thick bolt from the gap through the ring and away, in a sleeve of the same energy
        far = (0.60, 2.4, 4.5, 6.5, 8.0, 9.0, 9.5, 10.0)[t]
        near = (0.0, 0.0, 0.0, 0.0, 0.05, 0.4, 1.4, 3.4)[t]
        w = (0.0078, 0.0076, 0.0066, 0.0052, 0.0038, 0.0026, 0.0017, 0.0010)[t]
        put(bolt, Vector((0, Y0 - (near + far) / 2, ZG)), (w, (far - near) / 2, w))
        put(sleeve, Vector((0, Y0 - (near + far) / 2, ZG)), (w * 2.3, (far - near) / 2, w * 1.35))
        put(shock, Vector((0, Y1 - 0.035 - 0.030 * t, ZG)), 0.016 + 0.012 * t ** 0.7, t <= 5)
    else:
        for o in (bolt, sleeve, shock):
            o.hide_render = True
    lamps[0].location, lamps[0].data.energy = (-0.030, mid + kick, ZG), 0.8 * ch ** 1.5 * beat + 0.25 * left * (t >= 0)
    lamps[1].location, lamps[1].data.energy = (0, Y1 - 0.05, ZG), 9.0 * math.exp(-t / 2.4) if t >= 0 else 0.0
    lamps[2].location, lamps[2].data.energy = ORB + dy + Vector((-0.045, 0, 0)), 0.05 + 0.34 * ch * beat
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
