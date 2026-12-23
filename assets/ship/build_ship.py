"""The Ship page's pictures (design/systems/SHIP_WORKSHOP.md): the deck at each jar level, and everything that stands on it.

  blender -b --factory-startup -P assets/ship/build_ship.py -- [--only furnace,deck_1] [--samples 96]

Writes game/assets/ui/ship/<name>.png (the decks as .jpg) and square.png, the mark the page tints.

THE VIEW, shared with the page (`menu/ship.rs`): a square is one unit, drawn as a 2 : 1 diamond. A floor square (x, y)
runs x to the picture's lower right and y to its lower left, so floor x is Blender Y and floor y is Blender X. A machine
faces Blender +X (lower left); its `_turned` picture is the same model turned a quarter, facing the lower right.
- Things: 640 x 720, a square TILE px wide, the middle of the footprint at (320, 520), on a clear ground.
- Decks: 1920 x 1080, the floor's middle at DECK_AT, a square DECKS[level] px wide. Behind the hull: space.
"""
import math
import os
import random
import sys

import bpy
from mathutils import Euler, Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "assets", "items", "src"))
import items_lib as L  # noqa: E402
import palette as P  # noqa: E402

OUT = os.path.join(ROOT, "game", "assets", "ui", "ship")
TILE = 160
# (squares, px a square)
DECKS = {1: (8, 130), 2: (10, 118), 3: (12, 107), 4: (14, 98)}
DECK_AT = (790, 600)
argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
ONLY = argv[argv.index("--only") + 1].split(",") if "--only" in argv else None
SAMPLES = int(argv[argv.index("--samples") + 1]) if "--samples" in argv else 96

EXTRA = {
    "cream": ((0.80, 0.69, 0.53), 0.55, 0.0),
    "cream_dim": ((0.52, 0.45, 0.36), 0.6, 0.0),
    "deck": ((0.66, 0.55, 0.41), 0.6, 0.0),
    "deck_b": ((0.58, 0.48, 0.355), 0.6, 0.0),
    "brown": ((0.085, 0.066, 0.056), 0.5, 0.0),
    "brown_mid": ((0.17, 0.135, 0.115), 0.45, 0.2),
    "brain": ((0.95, 0.40, 0.36), 0.45, 0.0),
}


def mat(swatch):
    if swatch in EXTRA:
        c, r, m = EXTRA[swatch]
        glow = (1.0, 0.22, 0.20) if swatch == "brain" else None
        return L.flat_material("S_" + swatch, c, r, m, glow, 0.35)
    _n, c, r, m, e = P.SWATCHES[P.INDEX[swatch]]
    if swatch == "teal_glow":
        e = (0.02, 0.62, 0.42)
    return L.flat_material("S_" + swatch, c, r, m, e, 1.15)


class Kit:
    """Builds the parts of one thing: the items' primitives, painted straight from the palette."""

    def __init__(self, name):
        self.root = bpy.data.objects.new(name, None)
        bpy.context.scene.collection.objects.link(self.root)

    def add(self, ob, swatch):
        ob.data.materials.clear()
        ob.data.materials.append(swatch if not isinstance(swatch, str) else mat(swatch))
        ob.parent = self.root
        return ob

    def box(self, size, loc, swatch, rot=(0, 0, 0), bev=0.02):
        return self.add(L.box("p", size, loc=loc, rot=rot, bev=bev, seg=2), swatch)

    def cyl(self, r, h, loc, swatch, rot=(0, 0, 0), bev=0.0, verts=32, r2=None):
        return self.add(L.cyl("p", r, h, loc=loc, rot=rot, verts=verts, bev=bev, seg=2, r2=r2), swatch)

    def lathe(self, profile, loc, swatch, rot=(0, 0, 0), steps=48):
        return self.add(L.lathe("p", profile, loc=loc, rot=rot, steps=steps), swatch)

    def torus(self, R, r, loc, swatch, rot=(0, 0, 0)):
        return self.add(L.torus("p", R, r, loc=loc, rot=rot, major=48, minor=12), swatch)

    def slab(self, w, d, h, r, loc, swatch, bev=0.02):
        """A plate with rounded corners, `loc` at its middle."""
        return self.add(L.prism("p", L.rounded_rect(w, d, r, 6), h, loc=loc, bev=bev, seg=2), swatch)

    def pipe(self, pts, r, swatch, smooth=True):
        cu = bpy.data.curves.new("pipe", "CURVE")
        cu.dimensions, cu.bevel_depth, cu.bevel_resolution, cu.use_fill_caps = "3D", r, 5, True
        sp = cu.splines.new("BEZIER" if smooth else "POLY")
        ps = sp.bezier_points if smooth else sp.points
        ps.add(len(pts) - 1)
        for p, co in zip(ps, pts):
            if smooth:
                p.co, p.handle_left_type, p.handle_right_type = co, "AUTO", "AUTO"
            else:
                p.co = (*co, 1)
        ob = bpy.data.objects.new("pipe", cu)
        bpy.context.scene.collection.objects.link(ob)
        return self.add(ob, swatch)

    def bolts(self, spots, r=0.03, swatch="gunmetal"):
        for p in spots:
            self.cyl(r, 0.03, p, swatch, verts=6)

    def ring_bolts(self, n, R, z, r=0.028, swatch="gunmetal"):
        self.bolts([(R * math.cos(2 * math.pi * i / n), R * math.sin(2 * math.pi * i / n), z) for i in range(n)], r, swatch)

    def base(self, w, d):
        """The foot every machine shares: a dark skid, a cream plate, corner feet with bolts and an orange lip."""
        self.slab(w - 0.16, d - 0.16, 0.10, 0.16, (0, 0, 0.05), "brown")
        self.slab(w - 0.30, d - 0.30, 0.08, 0.14, (0, 0, 0.13), "cream")
        for sx in (-1, 1):
            for sy in (-1, 1):
                x, y = sx * (w / 2 - 0.17), sy * (d / 2 - 0.17)
                self.slab(0.22, 0.22, 0.15, 0.05, (x, y, 0.075), "gunmetal")
                self.cyl(0.045, 0.05, (x, y, 0.165), "brown", verts=6)


def screen(k, loc, w=0.30, h=0.18, glow="teal_glow"):
    """A small lit panel facing +X."""
    k.box((0.05, w + 0.08, h + 0.08), loc, "brown", bev=0.02)
    k.box((0.02, w, h), (loc[0] + 0.025, loc[1], loc[2]), "teal_deep", bev=0.01)
    for i, f in enumerate((0.8, 0.5, 0.65)):
        k.box((0.01, w * f, h * 0.12), (loc[0] + 0.038, loc[1] - w * (1 - f) / 2 + 0.01, loc[2] + h * (0.28 - i * 0.28)),
              glow, bev=0)


def furnace(k):
    k.base(2, 2)
    # the drum
    k.cyl(0.74, 0.16, (0, 0, 0.25), "brown", bev=0.03, verts=48)
    k.lathe([(0, 0.32), (0.70, 0.32), (0.74, 0.40), (0.74, 0.80), (0.69, 1.00), (0.56, 1.17), (0.40, 1.27), (0, 1.27)],
            (0, 0, 0), "cream")
    k.torus(0.745, 0.030, (0, 0, 0.44), "orange")
    k.torus(0.735, 0.022, (0, 0, 0.86), "brown_mid")
    k.ring_bolts(16, 0.60, 1.135, 0.024)
    for a in (40, -40, 140, 220):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        k.box((0.10, 0.12, 0.62), (0.73 * c, 0.73 * s, 0.56), "brown_mid", rot=(0, 0, a), bev=0.03)
        k.box((0.12, 0.16, 0.10), (0.75 * c, 0.75 * s, 0.30), "orange", rot=(0, 0, a), bev=0.02)
    # the fire door
    k.box((0.20, 0.66, 0.54), (0.68, 0, 0.60), "brown", bev=0.08)
    k.box((0.10, 0.50, 0.38), (0.765, 0, 0.60), "fire_glow", bev=0.05)
    for i in range(4):
        k.box((0.05, 0.035, 0.42), (0.825, -0.165 + i * 0.11, 0.60), "brown", bev=0.01)
    k.box((0.24, 0.72, 0.06), (0.80, 0, 0.30), "gunmetal", bev=0.02)
    k.box((0.08, 0.74, 0.07), (0.79, 0, 0.90), "orange", bev=0.02)
    # the hopper with its scrap
    k.cyl(0.36, 0.14, (0, 0, 1.33), "brown", bev=0.03)
    k.add(L.cyl("p", 0.34, 0.42, loc=(0, 0, 1.58), rot=(0, 0, 45), verts=4, r2=0.74, bev=0.02, seg=2), "gunmetal")
    for sx, sy, w, d in ((1, 0, 0.09, 1.12), (-1, 0, 0.09, 1.12), (0, 1, 1.12, 0.09), (0, -1, 1.12, 0.09)):
        k.box((w, d, 0.12), (sx * 0.52, sy * 0.52, 1.80), "orange", bev=0.025)
    k.box((0.98, 0.98, 0.05), (0, 0, 1.76), "brown", bev=0)
    rnd = random.Random(4)
    for i in range(34):
        s = [rnd.uniform(0.08, 0.26) for _ in range(3)]
        s[rnd.randrange(3)] *= 0.35
        k.box(s, (rnd.uniform(-0.36, 0.36), rnd.uniform(-0.36, 0.36), 1.80 + rnd.uniform(0, 0.13)),
              rnd.choice(("steel", "gunmetal", "slate", "copper", "orange", "steel")),
              rot=[rnd.uniform(0, 180) for _ in range(3)], bev=0.008)
    # the flue, and a side pipe with its valve
    k.pipe([(-0.55, -0.45, 0.75), (-0.78, -0.62, 0.90), (-0.80, -0.64, 1.3), (-0.80, -0.64, 2.05)], 0.10, "brown_mid")
    k.cyl(0.14, 0.10, (-0.80, -0.64, 1.30), "orange", bev=0.02)
    k.cyl(0.16, 0.12, (-0.80, -0.64, 2.06), "brown", bev=0.02)
    k.pipe([(0.30, 0.68, 0.95), (0.42, 0.86, 0.90), (0.44, 0.86, 0.55), (0.44, 0.84, 0.18)], 0.055, "copper")
    k.torus(0.10, 0.018, (0.44, 0.94, 0.62), "red", rot=(90, 0, 0))
    k.cyl(0.02, 0.10, (0.44, 0.90, 0.62), "gunmetal", rot=(90, 0, 0))
    # the gauge
    k.cyl(0.11, 0.06, (0.44, -0.62, 0.80), "brown", rot=(0, 90, -48), bev=0.01)
    k.cyl(0.085, 0.07, (0.445, -0.625, 0.80), "amber_glow", rot=(0, 90, -48))


def coil(k):
    k.base(1, 1)
    k.cyl(0.30, 0.10, (0, 0, 0.20), "brown", bev=0.02)
    k.cyl(0.15, 0.62, (0, 0, 0.56), "teal_glow")
    for i in range(9):
        k.torus(0.215, 0.027, (0, 0, 0.32 + i * 0.056), "copper")
    k.cyl(0.29, 0.07, (0, 0, 0.27), "gunmetal", bev=0.02)
    k.cyl(0.29, 0.07, (0, 0, 0.84), "gunmetal", bev=0.02)
    k.lathe([(0, 0.87), (0.27, 0.87), (0.29, 0.93), (0.24, 1.03), (0.12, 1.09), (0, 1.09)], (0, 0, 0), "cream")
    k.torus(0.285, 0.020, (0, 0, 0.915), "orange")
    k.cyl(0.05, 0.08, (0, 0, 1.12), "brown", bev=0.01)
    k.lathe([(0, 0), (0.06, 0.03), (0.075, 0.08), (0.05, 0.13), (0, 0.15)], (0, 0, 1.14), "teal_glow")
    for a in (45, 135, 225, 315):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        k.box((0.05, 0.07, 0.62), (0.29 * c, 0.29 * s, 0.55), "cream", rot=(0, 0, a), bev=0.015)
        k.box((0.06, 0.08, 0.08), (0.30 * c, 0.30 * s, 0.30), "orange", rot=(0, 0, a), bev=0.012)
    k.box((0.10, 0.22, 0.17), (0.36, 0, 0.26), "brown_mid", bev=0.02)
    k.box((0.02, 0.12, 0.04), (0.415, 0, 0.28), "teal_glow", bev=0)
    k.pipe([(-0.20, 0.10, 0.92), (-0.34, 0.24, 0.80), (-0.36, 0.28, 0.45), (-0.30, 0.30, 0.18)], 0.028, "rubber")


def robot_arm(k, foot, elbow, hand):
    """An arm of the constructor, from its shoulder over an elbow to its tool."""
    f, e, h = map(Vector, (foot, elbow, hand))
    for a, b, r in ((f, e, 0.075), (e, h, 0.055)):
        mid, d = (a + b) / 2, b - a
        ob = k.cyl(r, d.length, mid, "cream", bev=0.015, verts=24)
        ob.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
        rod = k.cyl(r * 0.35, d.length * 0.9, mid + Vector((0, 0, r + 0.03)), "gunmetal", verts=12)
        rod.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
    for p, r in ((f, 0.15), (e, 0.115), (h, 0.08)):
        k.cyl(r, r * 1.7, p, "brown", rot=(0, 90, 0), bev=0.02, verts=28)
        k.cyl(r * 0.62, r * 1.9, p, "orange", rot=(0, 90, 0), bev=0.01, verts=28)
    d = (h - e).normalized()
    for s in (-1, 1):
        fin = k.box((0.03, 0.035, 0.16), h + d * 0.13 + Vector((0, 0, s * 0.04)), "gunmetal", bev=0.008)
        fin.rotation_euler = d.to_track_quat("Z", "Y").to_euler()
    tip = k.cyl(0.018, 0.10, h + d * 0.17, "fire_glow", verts=10)
    tip.rotation_euler = d.to_track_quat("Z", "Y").to_euler()


def constructor(k):
    k.base(3, 2)
    # the turntable the frame stands on
    k.cyl(0.66, 0.10, (0.45, 0, 0.21), "brown", bev=0.03, verts=48)
    k.torus(0.60, 0.028, (0.45, 0, 0.265), "teal_glow")
    k.cyl(0.50, 0.08, (0.45, 0, 0.28), "brown_mid", bev=0.02, verts=48)
    # the gantry behind it
    for s in (-1, 1):
        k.box((0.34, 0.26, 2.05), (-0.72, s * 0.66, 1.18), "cream", bev=0.05)
        k.box((0.40, 0.32, 0.26), (-0.72, s * 0.66, 0.30), "brown", bev=0.04)
        k.box((0.37, 0.29, 0.12), (-0.72, s * 0.66, 0.62), "orange", bev=0.03)
        k.box((0.04, 0.10, 0.70), (-0.535, s * 0.66, 1.25), "brown", bev=0.015)
        k.box((0.02, 0.035, 0.60), (-0.515, s * 0.66, 1.25), "teal_glow", bev=0)
    k.box((0.44, 1.72, 0.34), (-0.70, 0, 2.30), "cream", bev=0.07)
    k.box((0.46, 0.34, 0.36), (-0.70, 0.72, 2.30), "orange", bev=0.06)
    k.box((0.46, 0.34, 0.36), (-0.70, -0.72, 2.30), "orange", bev=0.06)
    screen(k, (-0.475, 0, 2.30), 0.52, 0.16)
    k.box((0.16, 1.06, 1.60), (-0.86, 0, 1.25), "brown", bev=0.03)
    for i in range(6):
        k.box((0.04, 0.92, 0.10), (-0.77, 0, 0.62 + i * 0.25), "brown_mid", bev=0.02)
    k.pipe([(-0.90, -0.4, 2.35), (-1.10, -0.45, 2.45), (-1.22, -0.5, 1.7), (-1.20, -0.5, 0.2)], 0.06, "rubber")
    k.pipe([(-0.90, -0.15, 2.35), (-1.12, -0.2, 2.40), (-1.25, -0.2, 1.5), (-1.22, -0.2, 0.2)], 0.045, "copper")
    robot_arm(k, (-0.45, 0.70, 1.95), (0.05, 0.86, 1.62), (0.40, 0.52, 1.42))
    robot_arm(k, (-0.45, -0.70, 1.95), (0.15, -0.88, 2.10), (0.48, -0.40, 1.86))
    # the console and a rack of parts
    k.box((0.26, 0.40, 0.55), (1.15, 0.66, 0.44), "cream", bev=0.05)
    k.box((0.30, 0.44, 0.07), (1.15, 0.66, 0.72), "orange", rot=(0, 18, 0), bev=0.02)
    k.box((0.20, 0.32, 0.02), (1.165, 0.66, 0.765), "teal_glow", rot=(0, 18, 0), bev=0)
    k.box((0.36, 0.42, 0.30), (1.12, -0.66, 0.32), "brown_mid", bev=0.03)
    for i, c in enumerate(("steel", "cream", "copper")):
        k.cyl(0.05, 0.30, (1.02 + i * 0.10, -0.66, 0.50), c, rot=(90, 0, 0), bev=0.01)
    # the frame being built: the game's own white one
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(ROOT, "game", "assets", "characters", "a1", "a1.glb"))
    new = [o for o in bpy.data.objects if o not in before]
    for o in new:
        o.animation_data_clear()
        if o.type == "MESH" and "LOD0" not in o.name:
            o.hide_render = True
        if o.type == "ARMATURE":
            for b in o.pose.bones:
                b.matrix_basis = Matrix.Identity(4)
    pose(new)
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    pts = [o.matrix_world @ v.co for o in new if o.type == "MESH" and "LOD0" in o.name
           for v in o.evaluated_get(dg).data.vertices]
    lo, hi = (Vector([f(p[i] for p in pts) for i in range(3)]) for f in (min, max))
    print("[ship] frame", lo, hi)
    s = 1.72 / (hi.z - lo.z)
    hold = bpy.data.objects.new("frame", None)
    bpy.context.scene.collection.objects.link(hold)
    for o in new:
        if o.parent is None:
            o.parent = hold
    # it faces -Y; the machine faces +X
    hold.matrix_world = Matrix.Translation((0.45, 0, 0.32 - lo.z * s)) @ Matrix.Rotation(math.radians(90), 4, "Z") \
        @ Matrix.Scale(s, 4)
    hold.parent = k.root


def pose(objs):
    """Arms down and a little out, whatever pose the frame was exported in."""
    arm = next((o for o in objs if o.type == "ARMATURE"), None)
    if arm is None:
        return
    for side in ("l", "r"):
        up = arm.pose.bones.get("upperarm_" + side)
        low = arm.pose.bones.get("lowerarm_" + side)
        if not up or not low:
            continue
        bpy.context.view_layer.update()
        have = (low.head - up.head).normalized()
        want = Vector((0.30 * (1 if have.x > 0 else -1), -0.05, -1)).normalized()
        q = have.rotation_difference(want)
        up.matrix = Matrix.Translation(up.head) @ q.to_matrix().to_4x4() @ Matrix.Translation(-up.head) @ up.matrix


def jar(k):
    k.slab(1.84, 1.84, 0.08, 0.30, (0, 0, 0.04), "brown")
    k.cyl(0.88, 0.07, (0, 0, 0.10), "cream", bev=0.02, verts=64)
    for i in range(8):
        a = i * 45
        k.add(L.arc_band("p", 0.78, 0.13, 0.03, a + 4, a + 26, loc=(0, 0, 0.145)), "orange")
    k.lathe([(0, 0.12), (0.62, 0.12), (0.60, 0.20), (0.42, 0.34), (0.38, 0.62), (0.46, 0.80), (0.60, 0.88), (0, 0.88)],
            (0, 0, 0), "brown")
    for i in range(6):
        a = math.radians(i * 60 + 15)
        c, s = math.cos(a), math.sin(a)
        k.pipe([(0.70 * c, 0.70 * s, 0.14), (0.56 * c, 0.56 * s, 0.30), (0.50 * c, 0.50 * s, 0.60),
                (0.56 * c, 0.56 * s, 0.86)], 0.065, "brown_mid")
        k.cyl(0.10, 0.07, (0.70 * c, 0.70 * s, 0.16), "brass", bev=0.015)
    k.cyl(0.66, 0.10, (0, 0, 0.92), "brass", bev=0.025, verts=64)
    k.cyl(0.64, 0.09, (0, 0, 1.01), "orange", bev=0.02, verts=64)
    k.cyl(0.60, 0.08, (0, 0, 1.09), "brown", bev=0.02, verts=64)
    k.cyl(0.50, 0.03, (0, 0, 1.14), "teal_glow", verts=64)
    # the fluid and the glass
    fluid = bpy.data.materials.new("S_fluid")
    fluid.use_nodes = True
    nt = fluid.node_tree
    out = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
    glass, clear, mix, fres = (nt.nodes.new("ShaderNode" + t)
                               for t in ("BsdfPrincipled", "BsdfTransparent", "MixShader", "LayerWeight"))
    glass.inputs["Base Color"].default_value = (0.02, 0.42, 0.36, 1)
    glass.inputs["Roughness"].default_value = 0.08
    glass.inputs["Emission Color"].default_value = (0.04, 0.75, 0.58, 1)
    glass.inputs["Emission Strength"].default_value = 0.35
    clear.inputs["Color"].default_value = (0.90, 1.0, 0.98, 1)
    fres.inputs["Blend"].default_value = 0.22
    nt.links.new(fres.outputs["Facing"], mix.inputs["Fac"])
    nt.links.new(clear.outputs[0], mix.inputs[1])
    nt.links.new(glass.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs["Surface"])
    k.cyl(0.55, 1.40, (0, 0, 1.84), fluid, verts=96)
    # the lid
    k.cyl(0.60, 0.09, (0, 0, 2.55), "brown", bev=0.02, verts=64)
    k.cyl(0.62, 0.08, (0, 0, 2.62), "orange", bev=0.02, verts=64)
    k.lathe([(0, 2.66), (0.63, 2.66), (0.64, 2.74), (0.56, 2.88), (0.34, 2.99), (0.16, 3.02), (0, 3.02)], (0, 0, 0),
            "cream")
    k.cyl(0.13, 0.13, (0, 0, 3.06), "cream", bev=0.03)
    k.cyl(0.14, 0.05, (0, 0, 3.10), "orange", bev=0.015)
    for i in range(3):
        a = math.radians(-15 + i * 34)
        k.box((0.03, 0.14, 0.08), (0.625 * math.cos(a), 0.625 * math.sin(a), 2.76), "brown", rot=(0, -24, math.degrees(a)),
              bev=0.01)
    # the Greeter (the intro's little machine): a white capsule with a green eye, on the jar's near side
    def at(out, side, z):
        a = math.radians(8)
        return ((0.60 + out) * math.cos(a) - side * math.sin(a), (0.60 + out) * math.sin(a) + side * math.cos(a), z)
    k.box((0.16, 0.16, 0.34), at(-0.02, 0, 0.86), "brown_mid", rot=(0, 0, 8), bev=0.03)
    k.box((0.30, 0.44, 0.86), at(0.18, 0, 0.86), "cream", rot=(0, 0, 8), bev=0.145)
    k.cyl(0.135, 0.05, at(0.325, 0, 1.04), "brown", rot=(0, 90, 8), bev=0.012)
    k.cyl(0.095, 0.06, at(0.335, 0, 1.04), "teal_glow", rot=(0, 90, 8), bev=0.01)
    k.cyl(0.032, 0.065, at(0.342, 0.035, 1.075), "white_glow", rot=(0, 90, 8))
    k.box((0.03, 0.26, 0.07), at(0.325, 0, 0.70), "orange", rot=(0, 0, 8), bev=0.01)
    k.cyl(0.05, 0.05, at(0.18, 0.10, 1.31), "orange", bev=0.012)
    # cables over the floor
    for pts in ([(-0.5, 0.45, 0.35), (-0.72, 0.66, 0.12), (-0.86, 0.86, 0.06)], [(0.3, 0.55, 0.4), (0.45, 0.78, 0.13), (0.85, 0.88, 0.06)],
                [(0.55, -0.3, 0.4), (0.76, -0.62, 0.13), (0.88, -0.86, 0.06)]):
        k.pipe(pts, 0.05, "rubber")
    brain(k, (0, 0, 1.74))


def brain(k, at):
    """Two folded halves, the small brain under them and a stem."""
    import bmesh
    from mathutils import noise
    for s in (-1, 1):
        bm = bmesh.new()
        bmesh.ops.create_icosphere(bm, subdivisions=6, radius=1.0)
        for v in bm.verts:
            p = v.co.copy()
            q = p * 2.3 + Vector((s * 7.0, 3.1, 1.7))
            q += 0.55 * Vector((noise.noise(q * 1.1), noise.noise(q * 1.1 + Vector((9, 0, 0))), noise.noise(q * 1.1 + Vector((0, 9, 0)))))
            fold = abs(noise.noise(q * 1.25))
            d = min(fold / 0.13, 1.0)
            r = 0.90 + 0.12 * math.sqrt(d)
            p = p * r
            v.co = Vector((p.x * 0.36, p.y * 0.205, p.z * 0.27))
            if v.co.z < -0.12:
                v.co.z = -0.12 + (v.co.z + 0.12) * 0.4
            if s * v.co.y < -0.135:
                v.co.y = -s * 0.135
        ob = L._obj("brain", bm, loc=(at[0], at[1] + s * 0.145, at[2] + 0.04))
        L.smooth(ob, 80)
        k.add(ob, "brain")
    k.lathe([(0, -0.10), (0.10, -0.08), (0.15, 0), (0.10, 0.08), (0, 0.10)], (at[0] - 0.20, at[1], at[2] - 0.14), "brain")
    k.pipe([(at[0] - 0.06, at[1], at[2] - 0.10), (at[0] - 0.12, at[1], at[2] - 0.28), (at[0] - 0.08, at[1], at[2] - 0.44)],
           0.05, "brain")


def vial(k, loc, glow, h=0.20, r=0.045):
    """A shield vial: its fluid between two caps."""
    x, y, z = loc
    k.cyl(r, h, (x, y, z), glow, verts=20)
    k.cyl(r * 1.25, h * 0.22, (x, y, z - h * 0.52), "gunmetal", bev=0.006, verts=20)
    k.cyl(r * 1.25, h * 0.22, (x, y, z + h * 0.52), "orange", bev=0.006, verts=20)


def vial_still(k):
    """A copper pot over a burner, a coiled condenser beside it, and a rack the vials are filled in."""
    k.base(2, 1)
    # the burner and the pot
    k.cyl(0.33, 0.16, (-0.48, 0, 0.24), "brown", bev=0.03, verts=40)
    for i in range(10):
        a = math.radians(i * 36)
        k.box((0.04, 0.07, 0.07), (-0.48 + 0.325 * math.cos(a), 0.325 * math.sin(a), 0.25), "fire_glow", rot=(0, 0, i * 36), bev=0.01)
    k.lathe([(0, 0.32), (0.27, 0.32), (0.36, 0.42), (0.38, 0.62), (0.32, 0.82), (0.17, 0.95), (0.11, 1.02), (0.10, 1.20), (0, 1.20)],
            (-0.48, 0, 0), "copper")
    k.torus(0.375, 0.022, (-0.48, 0, 0.60), "brass")
    k.torus(0.18, 0.020, (-0.48, 0, 0.95), "brass")
    for i in range(12):
        a = math.radians(i * 30)
        k.cyl(0.018, 0.02, (-0.48 + 0.392 * math.cos(a), 0.392 * math.sin(a), 0.60), "brown", rot=(0, 90, i * 30), verts=8)
    k.cyl(0.13, 0.07, (-0.48, 0, 1.22), "orange", bev=0.015)
    # the gauge and the peephole on the pot
    k.cyl(0.085, 0.06, (-0.13, -0.15, 0.62), "brown", rot=(0, 90, -22), bev=0.01)
    k.cyl(0.062, 0.07, (-0.125, -0.152, 0.62), "amber_glow", rot=(0, 90, -22))
    # the swan neck into the condenser: a glass column of fluid with a copper coil round it
    k.pipe([(-0.48, 0, 1.24), (-0.46, 0, 1.52), (-0.20, 0, 1.66), (0.08, 0, 1.56), (0.12, 0, 1.36)], 0.055, "copper")
    k.cyl(0.075, 0.06, (-0.46, 0, 1.44), "brass", bev=0.012)
    k.cyl(0.22, 0.10, (0.12, 0, 0.22), "brown", bev=0.02, verts=40)
    k.cyl(0.125, 0.92, (0.12, 0, 0.76), "teal_glow", verts=40)
    for i in range(11):
        k.torus(0.165, 0.021, (0.12, 0, 0.36 + i * 0.078), "copper")
    k.cyl(0.21, 0.09, (0.12, 0, 0.30), "gunmetal", bev=0.02, verts=40)
    k.lathe([(0, 1.20), (0.20, 1.20), (0.22, 1.26), (0.16, 1.36), (0, 1.38)], (0.12, 0, 0), "cream")
    k.torus(0.212, 0.016, (0.12, 0, 1.235), "orange")
    for a in (60, 180, 300):
        c, d = math.cos(math.radians(a)), math.sin(math.radians(a))
        k.cyl(0.018, 0.94, (0.12 + 0.215 * c, 0.215 * d, 0.76), "cream", verts=12)
    # the filling rack at the front: a tray, a bridge with nozzles, three vials
    k.box((0.40, 0.80, 0.16), (0.66, 0, 0.25), "cream", bev=0.03)
    k.box((0.34, 0.72, 0.03), (0.66, 0, 0.34), "brown", bev=0.01)
    k.box((0.05, 0.78, 0.05), (0.865, 0, 0.29), "orange", bev=0.012)
    for y in (-0.36, 0.36):
        k.box((0.10, 0.07, 0.42), (0.62, y, 0.54), "cream", bev=0.02)
    k.box((0.16, 0.82, 0.10), (0.62, 0, 0.78), "brown_mid", bev=0.025)
    k.box((0.02, 0.60, 0.03), (0.705, 0, 0.79), "teal_glow", bev=0)
    for y in (-0.22, 0, 0.22):
        k.cyl(0.03, 0.10, (0.66, y, 0.69), "brass", verts=16)
        k.cyl(0.075, 0.03, (0.68, y, 0.365), "gunmetal", bev=0.008)
        vial(k, (0.68, y, 0.50), "white_glow")
    k.pipe([(0.30, 0.02, 0.34), (0.42, 0.05, 0.36), (0.44, 0.10, 0.70), (0.55, 0.10, 0.80)], 0.03, "copper")
    k.pipe([(-0.80, 0.26, 0.16), (-0.86, 0.30, 0.40), (-0.78, 0.22, 0.56)], 0.04, "rubber")
    k.torus(0.075, 0.015, (0.12, -0.27, 0.50), "red", rot=(90, 0, 0))
    k.cyl(0.018, 0.10, (0.12, -0.24, 0.50), "gunmetal", rot=(90, 0, 0))


def cartridge(k, loc, s=1.0, lying=False):
    """One round, standing (or on its side, its nose to +X)."""
    prof = [(0, 0), (0.035, 0), (0.035, 0.012), (0.028, 0.018), (0.034, 0.024), (0.034, 0.15), (0.022, 0.175), (0.022, 0.20)]
    rot = (0, 90, 0) if lying else (0, 0, 0)
    k.lathe([(r * s, z * s) for r, z in prof] + [(0, 0.20 * s)], loc, "brass", rot=rot, steps=20)
    o = 0.19 * s
    at = (loc[0] + o, loc[1], loc[2]) if lying else (loc[0], loc[1], loc[2] + o)
    k.lathe([(0.021 * s, 0), (0.020 * s, 0.03 * s), (0.012 * s, 0.065 * s), (0, 0.08 * s)], at, "copper", rot=rot, steps=20)


def ammo_press(k):
    """A heavy ram between two posts, a dial of rounds under it, a powder hopper, and a belt of finished rounds."""
    k.base(2, 2)
    # the bed
    k.box((1.16, 1.36, 0.34), (-0.18, 0, 0.34), "cream", bev=0.06)
    k.box((1.20, 1.40, 0.08), (-0.18, 0, 0.25), "brown", bev=0.02)
    k.box((1.00, 1.20, 0.05), (-0.18, 0, 0.53), "gunmetal", bev=0.015)
    for i in range(4):
        k.box((0.03, 0.12, 0.20), (0.405, -0.42 + i * 0.16, 0.38), "brown", bev=0.01)
    # the posts and the head
    for y in (-0.50, 0.50):
        k.cyl(0.105, 1.26, (-0.34, y, 1.12), "steel", bev=0.01, verts=36)
        k.cyl(0.16, 0.13, (-0.34, y, 0.60), "orange", bev=0.03, verts=36)
        k.cyl(0.16, 0.11, (-0.34, y, 1.42), "brown", bev=0.025, verts=36)
        k.cyl(0.13, 0.12, (-0.34, y, 1.98), "brass", bev=0.03, verts=36)
    k.box((0.62, 1.44, 0.44), (-0.34, 0, 1.68), "cream", bev=0.09)
    k.box((0.64, 0.24, 0.46), (-0.34, 0.50, 1.68), "orange", bev=0.07)
    k.box((0.64, 0.24, 0.46), (-0.34, -0.50, 1.68), "orange", bev=0.07)
    screen(k, (-0.015, 0, 1.72), 0.42, 0.18)
    # the ram and its cylinder
    k.cyl(0.21, 0.40, (-0.34, 0, 2.02), "brown_mid", bev=0.05, verts=44)
    k.torus(0.212, 0.022, (-0.34, 0, 2.06), "orange")
    k.cyl(0.08, 0.10, (-0.34, 0, 2.25), "brass", bev=0.02)
    k.cyl(0.13, 0.42, (-0.30, 0, 1.32), "steel", verts=36)
    k.box((0.44, 0.66, 0.16), (-0.24, 0, 1.12), "brown", bev=0.04)
    k.box((0.02, 0.50, 0.05), (-0.015, 0, 1.12), "amber_glow", bev=0)
    for y in (-0.20, 0, 0.20):
        k.cyl(0.04, 0.12, (-0.10, y, 1.00), "gunmetal", verts=20)
    # the dial with its rounds
    k.cyl(0.40, 0.07, (-0.06, 0, 0.59), "brown_mid", bev=0.015, verts=56)
    k.cyl(0.36, 0.05, (-0.06, 0, 0.64), "steel", bev=0.01, verts=56)
    k.cyl(0.10, 0.12, (-0.06, 0, 0.70), "orange", bev=0.02)
    for i in range(12):
        a = math.radians(i * 30 + 10)
        cartridge(k, (-0.06 + 0.28 * math.cos(a), 0.28 * math.sin(a), 0.665), 1.05)
    # the hopper on the left, with a feed into the head
    k.cyl(0.05, 0.60, (-0.62, 0.80, 0.42), "brown_mid", verts=20)
    k.cyl(0.24, 0.52, (-0.42, 0.80, 1.02), "brown", bev=0.03, verts=40)
    k.cyl(0.20, 0.36, (-0.42, 0.80, 1.03), "amber_glow", verts=40)
    for i in range(6):
        a = math.radians(i * 60)
        k.box((0.035, 0.045, 0.44), (-0.42 + 0.235 * math.cos(a), 0.80 + 0.235 * math.sin(a), 1.03), "brown", rot=(0, 0, i * 60), bev=0.008)
    k.cyl(0.27, 0.08, (-0.42, 0.80, 1.32), "orange", bev=0.02, verts=40)
    k.cyl(0.09, 0.36, (-0.42, 0.80, 0.60), "gunmetal", r2=0.20, verts=32)
    # the belt of finished rounds, out of the front, and the crate it fills
    k.box((0.52, 0.30, 0.10), (0.62, -0.42, 0.52), "brown", bev=0.02)
    for y in (-0.59, -0.25):
        k.box((0.54, 0.035, 0.15), (0.62, y, 0.54), "orange", bev=0.012)
    k.box((0.10, 0.24, 0.34), (0.80, -0.42, 0.32), "brown_mid", bev=0.02)
    for i in range(4):
        cartridge(k, (0.44 + i * 0.115, -0.52, 0.575), 0.95)
        cartridge(k, (0.44 + i * 0.115, -0.33, 0.575), 0.95)
    k.box((0.46, 0.62, 0.32), (0.66, 0.38, 0.34), "slate", bev=0.03)
    k.box((0.38, 0.54, 0.03), (0.66, 0.38, 0.50), "brown", bev=0)
    k.box((0.48, 0.08, 0.34), (0.66, 0.38, 0.34), "orange", bev=0.02)
    rnd = random.Random(9)
    for i in range(5):
        for j in range(2):
            cartridge(k, (0.50 + j * 0.05 + rnd.uniform(-0.01, 0.01), 0.17 + i * 0.105, 0.545 + j * 0.05), 1.0, True)
    # hoses at the back and the side
    k.pipe([(-0.60, -0.30, 1.90), (-0.82, -0.34, 1.86), (-0.88, -0.36, 1.2), (-0.86, -0.36, 0.18)], 0.05, "rubber")
    k.pipe([(-0.34, -0.72, 1.62), (-0.34, -0.88, 1.52), (-0.32, -0.88, 0.9), (-0.30, -0.80, 0.18)], 0.045, "copper")
    k.cyl(0.075, 0.07, (-0.33, -0.88, 1.10), "brass", bev=0.012)


def gear(k, loc, r, teeth, swatch, rot=(0, 0, 0)):
    """A toothed wheel lying flat, before it is turned."""
    turn = Euler([math.radians(a) for a in rot]).to_matrix()
    put = lambda v: tuple(Vector(loc) + turn @ Vector(v))
    k.cyl(r, 0.06, loc, swatch, rot=rot, bev=0.008, verts=36)
    k.cyl(r * 0.36, 0.08, loc, "gunmetal", rot=rot, verts=20)
    for i in range(teeth):
        a = math.tau * i / teeth
        m = turn @ Euler((0, 0, a)).to_matrix()
        k.box((r * 0.30, r * 0.26, 0.055), put((r * 1.08 * math.cos(a), r * 1.08 * math.sin(a), 0)), swatch,
              rot=tuple(math.degrees(v) for v in m.to_euler()), bev=0.006)


def recycler(k):
    """An open hopper over two toothed rollers; scrap falls into a bin in front, and good parts come out on a tray."""
    k.base(2, 2)
    # the body
    k.box((1.20, 1.24, 0.72), (-0.26, 0.12, 0.54), "cream", bev=0.08)
    k.box((1.24, 1.28, 0.10), (-0.26, 0.12, 0.23), "brown", bev=0.02)
    k.box((1.24, 0.16, 0.74), (-0.26, 0.58, 0.54), "orange", bev=0.05)
    k.box((1.24, 0.16, 0.74), (-0.26, -0.34, 0.54), "orange", bev=0.05)
    screen(k, (0.35, 0.36, 0.72), 0.24, 0.18)
    # the rollers' frame: two walls, and the rollers with their teeth between them
    for x in (-0.80, 0.28):
        k.box((0.12, 1.16, 0.34), (x, 0.12, 1.05), "brown_mid", bev=0.03)
    for y in (-0.42, 0.66):
        k.box((1.18, 0.10, 0.34), (-0.26, y, 1.05), "brown", bev=0.03)
    k.box((0.98, 0.98, 0.04), (-0.26, 0.12, 0.92), "gunmetal", bev=0)
    for side, y in ((1, -0.12), (-1, 0.36)):
        k.cyl(0.15, 0.96, (-0.26, y, 1.12), "steel", rot=(0, 90, 0), bev=0.01, verts=32)
        for i in range(7):
            x = -0.66 + i * 0.133
            for j in range(6):
                a = math.radians(j * 60 + i * 17 * side)
                k.box((0.07, 0.10, 0.10), (x, y + 0.17 * math.sin(a), 1.12 + 0.17 * math.cos(a)), "gunmetal",
                      rot=(-math.degrees(a), 0, 0), bev=0.012)
    # the hopper's flared walls: low in front, so the rollers show
    k.box((0.07, 1.34, 0.62), (-0.93, 0.12, 1.46), "cream", rot=(0, -14, 0), bev=0.025)
    k.box((1.30, 0.07, 0.56), (-0.30, -0.56, 1.42), "cream", rot=(14, 0, 0), bev=0.025)
    k.box((1.30, 0.07, 0.40), (-0.30, 0.78, 1.36), "cream", rot=(-14, 0, 0), bev=0.025)
    k.box((0.10, 1.44, 0.08), (-1.00, 0.12, 1.77), "orange", bev=0.025)
    k.box((1.34, 0.10, 0.08), (-0.32, -0.63, 1.70), "orange", bev=0.025)
    k.box((1.34, 0.10, 0.08), (-0.32, 0.83, 1.56), "orange", bev=0.025)
    # what is going in
    rnd = random.Random(4)
    k.box((0.34, 0.24, 0.20), (-0.56, 0.10, 1.38), "slate", rot=(18, 24, 30), bev=0.03)
    k.cyl(0.07, 0.62, (-0.24, 0.14, 1.42), "copper", rot=(58, 20, 10), verts=20)
    gear(k, (-0.30, -0.18, 1.40), 0.14, 9, "brass", (50, 20, 0))
    k.box((0.30, 0.20, 0.05), (-0.42, 0.44, 1.36), "teal", rot=(-30, 16, 12), bev=0.01)
    # the big drive wheels on the right side, and the motor under them
    gear(k, (-0.50, 0.80, 1.00), 0.20, 12, "brass", (90, 0, 0))
    gear(k, (-0.06, 0.80, 0.86), 0.27, 16, "steel", (90, 0, 0))
    k.cyl(0.17, 0.34, (-0.56, 0.84, 0.46), "brown_mid", rot=(0, 90, 0), bev=0.03, verts=36)
    k.cyl(0.175, 0.05, (-0.56, 0.84, 0.46), "orange", rot=(0, 90, 0), bev=0.01, verts=36)
    # the chute and the bin of scrap
    k.box((0.42, 0.44, 0.06), (0.46, -0.02, 0.62), "gunmetal", rot=(0, 32, 0), bev=0.012)
    for y in (-0.25, 0.21):
        k.box((0.44, 0.04, 0.14), (0.46, y, 0.66), "orange", rot=(0, 32, 0), bev=0.012)
    k.box((0.46, 0.66, 0.30), (0.70, -0.02, 0.32), "slate", bev=0.03)
    k.box((0.38, 0.58, 0.03), (0.70, -0.02, 0.47), "brown", bev=0)
    k.box((0.48, 0.08, 0.32), (0.70, -0.02, 0.32), "orange", bev=0.02)
    for i in range(26):
        at = (0.70 + rnd.uniform(-0.15, 0.15), -0.02 + rnd.uniform(-0.25, 0.25), 0.50 + rnd.uniform(0, 0.07))
        turn = tuple(rnd.uniform(0, 180) for _ in range(3))
        swatch = rnd.choice(["steel", "gunmetal", "copper", "brass", "cream"])
        k.box((rnd.uniform(0.06, 0.13), rnd.uniform(0.05, 0.10), 0.02), at, swatch, rot=turn, bev=0.004)
    # the tray of good parts
    k.box((0.44, 0.40, 0.18), (0.70, 0.64, 0.26), "brown", bev=0.025)
    k.box((0.36, 0.32, 0.02), (0.70, 0.64, 0.355), "teal_glow", bev=0)
    gear(k, (0.62, 0.58, 0.40), 0.085, 9, "brass")
    gear(k, (0.79, 0.71, 0.40), 0.075, 8, "steel")
    k.cyl(0.035, 0.18, (0.77, 0.55, 0.41), "copper", rot=(90, 0, 30), verts=16)
    # hoses
    k.pipe([(-0.70, -0.45, 0.80), (-0.74, -0.74, 0.86), (-0.76, -0.82, 0.60), (-0.76, -0.80, 0.16)], 0.05, "rubber")
    k.pipe([(-0.10, -0.45, 0.70), (-0.10, -0.72, 0.72), (-0.08, -0.80, 0.5), (-0.06, -0.78, 0.16)], 0.045, "copper")


THINGS = {"jar": (jar, False), "furnace": (furnace, True), "coil": (coil, True), "constructor": (constructor, True),
          "vial_still": (vial_still, True), "ammo_press": (ammo_press, True), "recycler": (recycler, True)}


def deck(k, n):
    """The floor of n x n squares inside its hull: walls along the two far edges, a low lip along the near ones."""
    h = n / 2
    rnd = random.Random(7)
    for i in range(n):
        for j in range(n):
            x, y = i - h + 0.5, j - h + 0.5
            k.box((0.975, 0.975, 0.10), (x, y, -0.05), "deck" if (i + j) % 2 else "deck_b", bev=0.018)
            for sx in (-1, 1):
                for sy in (-1, 1):
                    k.cyl(0.026, 0.012, (x + sx * 0.40, y + sy * 0.40, 0.002), "brown_mid", verts=10)
            if rnd.random() < 0.10:
                for t in range(5):
                    k.box((0.56, 0.05, 0.012), (x, y - 0.2 + t * 0.1, 0.004), "brown", bev=0)
    k.box((n + 0.1, n + 0.1, 0.1), (0, 0, -0.12), "brown", bev=0)
    # the margin round the squares, with its orange and dark stripe
    m = 0.62
    for s in (-1, 1):
        k.box((n + 2 * m, m, 0.16), (0, s * (h + m / 2), -0.08), "brown_mid", bev=0.02)
        k.box((m, n + 2 * m, 0.16), (s * (h + m / 2), 0, -0.08), "brown_mid", bev=0.02)
        for t in range(int(n / 0.5)):
            o = -h + 0.25 + t * 0.5
            c = "orange" if t % 2 else "brown"
            k.box((0.34, 0.10, 0.02), (o, s * (h + 0.22), 0.006), c, rot=(0, 0, 30), bev=0)
            k.box((0.10, 0.34, 0.02), (s * (h + 0.22), o, 0.006), c, rot=(0, 0, 30), bev=0)
    e = h + m
    # the hull under the near edges: a cream skirt with a teal seam and lamps
    for along_x in (True, False):
        def put(size, a, out, z, c, bev=0.03, rot=0):
            loc = (a, e + out, z) if along_x else (e + out, a, z)
            sz = size if along_x else (size[1], size[0], size[2])
            r = (rot, 0, 0) if along_x else (0, -rot, 0)
            k.box(sz, loc, c, rot=r, bev=bev)
        w = 2 * e
        put((w + 0.3, 0.30, 0.34), 0, 0.10, 0.02, "cream", 0.08)
        put((w + 0.2, 0.22, 0.66), 0, 0.06, -0.46, "cream_dim", 0.05)
        put((w + 0.1, 0.10, 0.07), 0, 0.17, -0.36, "teal_glow", 0.01)
        put((w, 0.24, 0.70), 0, -0.04, -1.08, "brown", 0.05)
        cells = n // 2
        for i in range(cells + 1):
            a = -e + 0.1 + (w - 0.2) * i / cells
            put((0.24, 0.40, 1.00), a, 0.10, -0.34, "cream", 0.06)
            put((0.26, 0.42, 0.12), a, 0.10, -0.66, "orange", 0.02)
            if i < cells:
                mid = a + (w - 0.2) / cells / 2
                put((0.70, 0.06, 0.22), mid, 0.18, -0.58, "brown", 0.02)
                put((0.34, 0.04, 0.07), mid - 0.1, 0.215, -0.58, "amber_glow" if i % 3 == 1 else "teal_glow", 0.01)
                put((0.80, 0.10, 0.26), mid, 0.06, -1.02, "brown_mid", 0.03)
    # the far walls: cream panels between ribs, a window band onto space, pipes along the foot
    H = 1.75
    for along_x in (True, False):
        def wall(size, a, out, z, c, bev=0.03, rot=0):
            loc = (a, -e - out, z) if along_x else (-e - out, a, z)
            sz = size if along_x else (size[1], size[0], size[2])
            r = (rot, 0, 0) if along_x else (0, -rot, 0)
            return k.box(sz, loc, c, rot=r, bev=bev)
        w = 2 * e
        wall((w + 0.5, 0.30, 0.62), 0, 0.15, 0.24, "cream", 0.04)
        wall((w + 0.5, 0.34, 0.14), 0, 0.13, 0.62, "brown", 0.03)
        wall((w + 0.5, 0.05, 0.05), 0, -0.05, 0.62, "teal_glow", 0.01)
        wall((w + 0.6, 0.40, 0.26), 0, 0.15, H, "cream", 0.08)
        wall((w + 0.5, 0.06, 0.09), 0, -0.05, H - 0.02, "orange", 0.02)
        cells = n // 2
        step = w / cells
        for i in range(cells + 1):
            a = -w / 2 + step * i
            wall((0.26, 0.46, H), a, 0.12, H / 2, "cream", 0.07)
            wall((0.28, 0.48, 0.12), a, 0.12, 0.92, "orange", 0.02)
            wall((0.10, 0.05, 0.42), a, -0.12, 1.28, "brown", 0.02)
        for i in range(cells):
            a = -w / 2 + step * (i + 0.5)
            kind = i % 3
            if kind == 1:
                # a window: only its frame
                wall((step - 0.2, 0.10, 0.08), a, 0.15, 0.74, "brown", 0.02)
                wall((step - 0.2, 0.10, 0.08), a, 0.15, H - 0.16, "brown", 0.02)
                wall((0.06, 0.10, 0.85), a, 0.15, 1.15, "brown", 0.02)
            else:
                wall((step - 0.1, 0.22, 0.95), a, 0.17, 1.18, "cream_dim", 0.04)
                wall((step - 0.50, 0.10, 0.62), a, 0.03, 1.18, "cream", 0.05)
                if kind == 0:
                    wall((0.62, 0.06, 0.40), a, -0.04, 1.20, "brown", 0.03)
                    for t in range(4):
                        wall((0.50, 0.05, 0.045), a, -0.07, 1.06 + t * 0.09, "brown_mid", 0.01, 25)
                else:
                    wall((0.46, 0.06, 0.28), a - 0.2, -0.04, 1.22, "brown", 0.02)
                    wall((0.36, 0.04, 0.16), a - 0.2, -0.065, 1.22, "teal_glow", 0.01)
                    wall((0.12, 0.06, 0.28), a + 0.3, -0.04, 1.22, "orange", 0.02)
            wall((step - 0.45, 0.06, 0.22), a, -0.02, 0.28, "cream_dim", 0.03)
        r0 = -e + 0.16
        for z, r, c in ((0.12, 0.075, "copper"), (0.30, 0.045, "rubber")):
            pts = [(-e, r0, z), (e, r0, z)] if along_x else [(r0, -e, z), (r0, e, z)]
            k.pipe(pts, r, c, smooth=False)
            for i in range(cells + 1):
                a = -w / 2 + step * i
                p = (a, r0, z) if along_x else (r0, a, z)
                k.cyl(r + 0.03, 0.12, p, "brass", rot=(0, 90, 0) if along_x else (90, 0, 0), bev=0.01)
    # posts at the corners
    for x, y, top in ((-e, -e, H + 0.35), (e, -e, H + 0.1), (-e, e, H + 0.1), (e, e, 0.42)):
        o = Vector((x, y, 0)).normalized() * 0.12
        k.cyl(0.42, top + 1.0, (x + o.x, y + o.y, (top - 1.0) / 2), "cream", bev=0.08, verts=40)
        k.cyl(0.44, 0.13, (x + o.x, y + o.y, top - 0.28), "orange", bev=0.03, verts=40)
        k.cyl(0.30, 0.10, (x + o.x, y + o.y, top + 0.03), "brown", bev=0.03, verts=40)
        k.cyl(0.18, 0.05, (x + o.x, y + o.y, top + 0.09), "teal_glow", bev=0.01, verts=40)
        k.cyl(0.435, 0.06, (x + o.x, y + o.y, -0.36), "teal_glow", verts=40)


# ------------------------------------------------------------------------------------------------- pictures
def stage():
    sc = L.reset()
    sc.render.engine = "CYCLES"
    sc.cycles.samples = SAMPLES
    sc.cycles.use_denoising = True
    sc.cycles.transparent_max_bounces = 16
    try:
        pr = bpy.context.preferences.addons["cycles"].preferences
        pr.compute_device_type = "OPTIX"
        pr.get_devices()
        for d in pr.devices:
            d.use = d.type == "OPTIX"
        sc.cycles.device = "GPU"
    except (KeyError, TypeError) as e:
        print("[ship] no GPU:", e)
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    sc.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.62, 0.66, 0.80, 1)
    bg.inputs[1].default_value = 0.50
    # a warm key from the picture's upper left, over the near side, and a cool one from the right
    for d, e, c, a in (((-0.9, 1.5, -2.3), 3.0, (1.0, 0.86, 0.68), 5), ((-0.7, -1.4, -1.2), 0.55, (0.50, 0.75, 1.0), 20)):
        ld = bpy.data.lights.new("sun", "SUN")
        ld.energy, ld.color, ld.angle = e, c, math.radians(a)
        ob = bpy.data.objects.new("sun", ld)
        ob.rotation_euler = Vector(d).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(ob)
    return sc


def shoot(sc, name, size, at, tile):
    """The floor's origin lands on pixel `at`; a square is `tile` px wide."""
    w, h = size
    per = tile / math.sqrt(2)
    cd = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cd)
    sc.collection.objects.link(cam)
    sc.camera = cam
    cd.type, cd.ortho_scale, cd.clip_end = "ORTHO", max(w, h) / per, 300
    p = math.radians(30)
    d = Vector((math.cos(p) / math.sqrt(2), math.cos(p) / math.sqrt(2), math.sin(p)))
    q = (-d).to_track_quat("-Z", "Y")
    cam.rotation_euler = q.to_euler()
    right, up = q @ Vector((1, 0, 0)), q @ Vector((0, 1, 0))
    cam.location = d * 60 + right * ((w / 2 - at[0]) / per) + up * ((at[1] - h / 2) / per)
    sc.render.resolution_x, sc.render.resolution_y = w, h
    sc.render.filepath = os.path.join(OUT, name + ".png")
    bpy.ops.render.render(write_still=True)
    if w == 1920:
        space(sc.render.filepath)
    print("[ship]", name)


def space(path):
    """Put the deck's picture over space: navy, stars, and a planet's edge at the lower right."""
    import numpy as np
    im = bpy.data.images.load(path)
    w, h = im.size
    a = np.empty(w * h * 4, np.float32)
    im.pixels.foreach_get(a)
    a = a.reshape(h, w, 4)[::-1]
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    # sRGB values, as the menu's own shaders mix them
    top, foot = np.array((0.035, 0.063, 0.125)), np.array((0.066, 0.115, 0.23))
    bg = top + (foot - top) * (y / h)[..., None]
    rng = np.random.default_rng(3)
    for _ in range(420):
        sx, sy, b = rng.integers(1, w - 1), rng.integers(1, h - 1), rng.random() ** 3
        bg[sy, sx] += 0.15 + 0.6 * b
        if b > 0.6:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                bg[sy + dy, sx + dx] += 0.18
    d = np.hypot(x - 2250, y - 2150)
    R = 1330
    inside = np.clip(R - d, 0, 1)[..., None]
    depth = np.clip((R - d) / 420, 0, 1)[..., None]
    ground = np.array((0.15, 0.34, 0.50)) * (1 - depth) + np.array((0.05, 0.10, 0.20)) * depth
    halo = np.exp(-np.clip(d - R, 0, None) / 26)[..., None] * np.array((0.22, 0.52, 0.72))
    bg = bg * (1 - inside) + ground * inside + halo * (1 - inside)
    # the picture's colour is straight, not multiplied by its alpha
    out = np.ones((h, w, 4), np.float32)
    out[..., :3] = np.clip(a[..., :3] * a[..., 3:] + bg * (1 - a[..., 3:]), 0, 1)
    im.pixels.foreach_set(out[::-1].ravel())
    im.filepath_raw, im.file_format = path[:-3] + "jpg", "JPEG"
    im.save(quality=92)
    os.remove(path)


def square():
    """One floor square, white, with a stronger edge: what the page tints to mark squares."""
    import numpy as np
    w, h = TILE, TILE // 2
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    d = 1 - np.abs((x + 0.5) / w * 2 - 1) - np.abs((y + 0.5) / h * 2 - 1)
    a = np.where(d < 0.02, 0, np.where(d < 0.10, 1.0, 0.45)).astype(np.float32)
    out = np.ones((h, w, 4), np.float32)
    out[..., 3] = a
    im = bpy.data.images.new("square", w, h, alpha=True)
    im.pixels.foreach_set(out[::-1].ravel())
    im.filepath_raw, im.file_format = os.path.join(OUT, "square.png"), "PNG"
    im.save()


def main():
    os.makedirs(OUT, exist_ok=True)
    square()
    for name, (build, turns) in THINGS.items():
        for turned in (False, True) if turns else (False,):
            full = name + ("_turned" if turned else "")
            if ONLY and name not in ONLY and full not in ONLY:
                continue
            sc = stage()
            k = Kit(name)
            build(k)
            if turned:
                k.root.matrix_world = Matrix.Rotation(math.radians(90), 4, "Z")
            g = L.box("ground", (20, 20, 0.01), loc=(0, 0, -0.005))
            g.is_shadow_catcher = True
            shoot(sc, full, (640, 720), (320, 520), TILE)
    for level, (n, tile) in DECKS.items():
        if ONLY and f"deck_{level}" not in ONLY and "deck" not in ONLY:
            continue
        sc = stage()
        deck(Kit("deck"), n)
        shoot(sc, f"deck_{level}", (1920, 1080), DECK_AT, tile)


main()
