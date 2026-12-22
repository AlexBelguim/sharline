"""Shared finishing kit for the reworked guns and optics (DIRECTION_LOG 84).

A gun is still modelled part by part with crisp hard-surface geometry. This kit then gives every part a real finish:
one UV atlas per exported file, and base colour / ORM / normal maps baked from procedural materials (worn anodising,
parkerised steel, moulded polymer, stippling, rubber) plus drawn "side sheets" (engravings, panel seams, markings).

Materials are picked by slot name: `RECIPES` maps the short name after the last '_' of a slot to a recipe.
All coordinates are metres in Blender axes: muzzle -Y, Z up, shooter's right = -X.
"""
import math
import os
import time

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = os.path.dirname(os.path.abspath(__file__))
TEX = os.path.join(HERE, "textures")
T0 = time.time()


def log(*a):
    print(f"[gunlib {time.time() - T0:6.1f}s]", *a, flush=True)


# ------------------------------------------------------------------------------------------------ shader helper
class Nodes:
    def __init__(self, nt):
        self.nt = nt

    def node(self, kind, **kw):
        n = self.nt.nodes.new(kind)
        for k, v in kw.items():
            setattr(n, k, v)
        return n

    def put(self, sock, v):
        if isinstance(v, (int, float, tuple)):
            sock.default_value = v
        else:
            self.nt.links.new(v, sock)

    def math(self, op, a, b=0.0, clamp=False):
        n = self.node("ShaderNodeMath", operation=op, use_clamp=clamp)
        self.put(n.inputs[0], a)
        self.put(n.inputs[1], b)
        return n.outputs[0]

    def add(self, a, b):
        return self.math("ADD", a, b)

    def sub(self, a, b):
        return self.math("SUBTRACT", a, b)

    def mul(self, a, b):
        return self.math("MULTIPLY", a, b)

    def max(self, a, b):
        return self.math("MAXIMUM", a, b)

    def inv(self, a):
        return self.math("SUBTRACT", 1.0, a)

    def step(self, e0, e1, x):
        """Smoothstep of x from e0 to e1 (e0 < e1)."""
        n = self.node("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP")
        self.put(n.inputs["Value"], x)
        n.inputs["From Min"].default_value = e0
        n.inputs["From Max"].default_value = e1
        return n.outputs["Result"]

    def mixf(self, fac, a, b):
        return self.add(self.mul(a, self.inv(fac)), self.mul(b, fac))

    def mix(self, fac, a, b, blend="MIX"):
        n = self.node("ShaderNodeMix", data_type="RGBA", blend_type=blend)
        ins = {(s.name, s.type): s for s in reversed(list(n.inputs))}
        self.put(ins[("Factor", "VALUE")], fac)
        self.put(ins[("A", "RGBA")], a)
        self.put(ins[("B", "RGBA")], b)
        return next(s for s in n.outputs if s.type == "RGBA")

    def gray(self, f):
        return self.rgb(f, f, f)

    def rgb(self, *c):
        n = self.node("ShaderNodeCombineColor")
        for i, v in enumerate(c):
            self.put(n.inputs[i], v)
        return n.outputs[0]

    def mulc(self, col, f):
        return self.mix(1.0, col, self.gray(f), "MULTIPLY")

    def noise(self, vec, scale, detail=3.0, rough=0.6):
        n = self.node("ShaderNodeTexNoise")
        self.put(n.inputs["Vector"], vec)
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = detail
        n.inputs["Roughness"].default_value = rough
        return n.outputs[0]

    def scaled(self, vec, s):
        n = self.node("ShaderNodeVectorMath", operation="MULTIPLY")
        self.put(n.inputs[0], vec)
        n.inputs[1].default_value = s
        return n.outputs[0]


def load_image(path, cs="Non-Color"):
    im = bpy.data.images.load(path, check_existing=True)
    im.colorspace_settings.name = cs
    return im


# --------------------------------------------------------------------------------------------------- the recipes
# base: linear colour. metal / rough: of the coating. wear: how far the edges are rubbed (0..1) to `bare` (colour,
# metal, rough). fine: height (m) of the surface grain. grime: how dark dust in the corners gets.
BARE_ALU = ((0.40, 0.40, 0.41), 1.0, 0.36)
BARE_STEEL = ((0.33, 0.325, 0.32), 1.0, 0.30)
RECIPES = {
    "Graphite": dict(base=(0.030, 0.033, 0.039), metal=0.35, rough=0.46, wear=0.72, bare=BARE_ALU, fine=6e-6),
    "Warm": dict(base=(0.041, 0.037, 0.035), metal=0.35, rough=0.48, wear=0.75, bare=BARE_ALU, fine=6e-6),
    "Gunmetal": dict(base=(0.060, 0.062, 0.067), metal=0.85, rough=0.40, wear=0.6, bare=BARE_STEEL, fine=3e-6),
    "Bone": dict(base=(0.47, 0.435, 0.37), metal=0.0, rough=0.58, wear=0.5,
                 bare=((0.60, 0.57, 0.50), 0.0, 0.50), fine=9e-6, grime=0.7, moulded=True),
    # enamel over an alloy housing: chips go through to dark metal
    "Paint": dict(base=(0.45, 0.415, 0.35), metal=0.0, rough=0.50, wear=0.62,
                  bare=((0.15, 0.15, 0.155), 0.9, 0.38), fine=7e-6, grime=0.65, moulded=True),
    "BoneStipple": dict(base=(0.44, 0.405, 0.34), metal=0.0, rough=0.78, wear=0.2,
                        bare=((0.56, 0.53, 0.46), 0.0, 0.6), fine=0.0, grime=0.6, stipple=2.2e-4, moulded=True),
    "Rubber": dict(base=(0.024, 0.024, 0.026), metal=0.0, rough=0.88, wear=0.12,
                   bare=((0.07, 0.07, 0.07), 0.0, 0.9), fine=2e-5, moulded=True),
    # rubber the drawn sheets leave alone
    "Moulded": dict(plain=True, base=(0.024, 0.024, 0.026), metal=0.0, rough=0.88, wear=0.12,
                    bare=((0.07, 0.07, 0.07), 0.0, 0.9), fine=2e-5, moulded=True),
    # enamel that has been carried for years: chipped along every edge
    "Chipped": dict(base=(0.43, 0.395, 0.33), metal=0.0, rough=0.52, wear=1.0,
                    bare=((0.11, 0.11, 0.115), 0.9, 0.40), fine=8e-6, grime=0.9, moulded=True),
    "Sand": dict(base=(0.315, 0.248, 0.165), metal=0.0, rough=0.60, wear=0.6,
                 bare=((0.46, 0.38, 0.27), 0.0, 0.52), fine=9e-6, grime=0.8, moulded=True),
    "SandStipple": dict(base=(0.285, 0.224, 0.148), metal=0.0, rough=0.80, wear=0.25,
                        bare=((0.44, 0.36, 0.25), 0.0, 0.62), fine=0.0, grime=0.7, stipple=2.2e-4, moulded=True),
    # steel cartridge cases, dull and scuffed
    "Cartridge": dict(base=(0.34, 0.31, 0.25), metal=0.85, rough=0.34, wear=0.3, bare=((0.55, 0.52, 0.46), 1.0, 0.25),
                      fine=2e-6),
    # the round-5 guns' own colours
    "Slate": dict(base=(0.064, 0.080, 0.100), metal=0.30, rough=0.46, wear=0.75, bare=BARE_ALU, fine=6e-6),
    "SlateStipple": dict(base=(0.056, 0.070, 0.088), metal=0.0, rough=0.82, wear=0.2,
                         bare=((0.13, 0.15, 0.17), 0.0, 0.7), fine=0.0, stipple=2.2e-4),
    "Charcoal": dict(base=(0.031, 0.033, 0.039), metal=0.30, rough=0.52, wear=0.70, bare=BARE_ALU, fine=7e-6),
    "DarkStipple": dict(base=(0.034, 0.036, 0.042), metal=0.0, rough=0.84, wear=0.2,
                        bare=((0.09, 0.09, 0.10), 0.0, 0.7), fine=0.0, stipple=2.2e-4),
    "Olive": dict(base=(0.098, 0.108, 0.060), metal=0.05, rough=0.56, wear=0.9, bare=BARE_STEEL, fine=8e-6, grime=0.7),
    "Signal": dict(base=(0.70, 0.19, 0.022), metal=0.0, rough=0.48, wear=0.8, bare=((0.20, 0.20, 0.21), 0.9, 0.36),
                   fine=6e-6, grime=0.6),
    "Teal": dict(base=(0.010, 0.330, 0.300), metal=0.35, rough=0.42, wear=0.75, bare=BARE_ALU, fine=6e-6),
    "Coral": dict(base=(0.76, 0.215, 0.165), metal=0.0, rough=0.48, wear=0.55, bare=((0.86, 0.42, 0.36), 0.0, 0.5),
                  fine=8e-6, grime=0.6, moulded=True),
    "White": dict(base=(0.56, 0.55, 0.52), metal=0.0, rough=0.52, wear=0.62, bare=((0.15, 0.15, 0.155), 0.9, 0.38),
                  fine=7e-6, grime=0.65, moulded=True),
    "WhiteStipple": dict(base=(0.50, 0.49, 0.46), metal=0.0, rough=0.78, wear=0.2, bare=((0.62, 0.60, 0.56), 0.0, 0.6),
                         fine=0.0, grime=0.6, stipple=2.2e-4, moulded=True),
    "Steel": dict(base=(0.25, 0.255, 0.26), metal=0.95, rough=0.33, wear=0.6, bare=((0.50, 0.50, 0.50), 1.0, 0.22),
                  fine=3e-6),
    "BrassTrim": dict(base=(0.46, 0.315, 0.13), metal=0.95, rough=0.34, wear=0.5, bare=((0.80, 0.60, 0.30), 1.0, 0.22),
                      fine=3e-6),
    "Stamped": dict(base=(0.048, 0.050, 0.054), metal=0.45, rough=0.62, wear=0.9, bare=BARE_STEEL, fine=9e-6),
    "Cerakote": dict(base=(0.042, 0.045, 0.053), metal=0.30, rough=0.48, wear=0.65, bare=BARE_ALU, fine=6e-6),
    "Machined": dict(base=(0.19, 0.195, 0.20), metal=0.95, rough=0.32, wear=0.5, bare=((0.46, 0.46, 0.46), 1.0, 0.22),
                     fine=3e-6),
    "Violet": dict(base=(0.155, 0.045, 0.340), metal=0.75, rough=0.32, wear=0.6, bare=BARE_ALU, fine=3e-6),
    "Hull": dict(base=(0.125, 0.135, 0.080), metal=0.0, rough=0.52, wear=0.3, bare=((0.22, 0.23, 0.15), 0.0, 0.5),
                 fine=5e-6),
    "BoneShade": dict(base=(0.34, 0.315, 0.27), metal=0.0, rough=0.62, wear=0.4,
                      bare=((0.52, 0.49, 0.43), 0.0, 0.52), fine=9e-6, grime=0.8, moulded=True),
    "Red": dict(base=(0.200, 0.024, 0.020), metal=0.10, rough=0.46, wear=0.9, bare=BARE_STEEL, fine=7e-6, grime=0.6),
    "Stipple": dict(base=(0.034, 0.036, 0.042), metal=0.0, rough=0.84, wear=0.2,
                    bare=((0.09, 0.09, 0.10), 0.0, 0.7), fine=0.0, stipple=2.2e-4),
    "Yellow": dict(base=(0.56, 0.40, 0.045), metal=0.0, rough=0.50, wear=0.3, bare=((0.68, 0.55, 0.20), 0.0, 0.5),
                   fine=5e-6),
    # oiled walnut: the grain runs along the gun
    "Walnut": dict(base=(0.150, 0.066, 0.029), metal=0.0, rough=0.46, wear=0.6, bare=((0.30, 0.165, 0.080), 0.0, 0.55),
                   fine=5e-6, grime=0.7, moulded=True, wood=True),
    "Dark": dict(base=(0.012, 0.012, 0.014), metal=0.2, rough=0.72, wear=0.10, bare=BARE_ALU, fine=4e-6),
    "Lining": dict(plain=True, base=(0.010, 0.010, 0.012), metal=0.0, rough=0.85, wear=0.0, bare=BARE_ALU, fine=4e-6),
    "Glow": dict(base=(0.01, 0.02, 0.02), metal=0.0, rough=0.3, wear=0.0, bare=BARE_ALU, fine=0.0),
    "Brass": dict(base=(0.66, 0.42, 0.16), metal=1.0, rough=0.27, wear=0.25, bare=((0.85, 0.62, 0.3), 1.0, 0.2),
                  fine=2e-6),
}


def recipe_of(mat):
    key = mat.name.split(".")[0].split("_")[-1]
    if key.lower().endswith(GLOW.lower()):
        key = GLOW
    if key not in RECIPES:
        raise KeyError(f"no recipe for material {mat.name}")
    return RECIPES[key]


class Sheets:
    """Drawn side views laid on the parts that face that side. Each is a picture with height in R (128 = flat,
    `depth` metres over the whole range), paint in G and polish in B; `box` = (y0, y1, v0, v1) in metres.
    left / right: v = z, seen on faces turned to +X / -X. top: v = x, on faces turned up above
    z = top_from. rear: v = z over rear_box (x0, x1, z0, z1), on faces turned to the shooter."""

    def __init__(self, left=None, right=None, top=None, box=None, top_box=None, depth=0.0008,
                 paint=(0.55, 0.56, 0.56), top_from=-1.0, rear=None, rear_box=None):
        self.rear, self.rear_box = rear, rear_box
        self.left, self.right, self.top = left, right, top
        self.box, self.top_box = box, top_box
        self.depth, self.paint, self.top_from = depth, paint, top_from


def finish_nodes(mat, r, sheets, bevel, edge_m=0.0016):
    """The finish as sockets: (base colour, ORM, height)."""
    nt = mat.node_tree
    N = Nodes(nt)
    geo = N.node("ShaderNodeNewGeometry")
    pos = geo.outputs["Position"]
    xyz = N.node("ShaderNodeSeparateXYZ")
    N.put(xyz.inputs[0], pos)
    nrm = N.node("ShaderNodeSeparateXYZ")
    N.put(nrm.inputs[0], geo.outputs["Normal"])

    def ao(dist, inside, local, samples=16):
        a = N.node("ShaderNodeAmbientOcclusion", inside=inside, only_local=local, samples=samples)
        a.inputs["Distance"].default_value = dist
        return a.outputs["AO"]
    crease = N.inv(ao(0.010, False, False))        # 1 deep in a corner
    occl = ao(0.035, False, False, 24)
    edge = N.step(0.05, 0.42, N.inv(ao(edge_m, True, True)))   # 1 on a sharp outside edge
    wide = N.step(0.05, 0.45, N.inv(ao(edge_m * 2.8, True, True)))   # the rubbed band beside it

    big = N.noise(pos, 22.0, 3.0)
    mid = N.noise(pos, 120.0, 4.0, 0.65)
    small = N.noise(pos, 620.0, 4.0, 0.7)
    grain = N.noise(pos, 2600.0, 2.0, 0.6)
    scr_n = N.node("ShaderNodeTexImage", image=load_image(os.path.join(TEX, "scratches.png")), projection="BOX")
    scr_n.projection_blend = 0.1
    N.put(scr_n.inputs[0], N.scaled(pos, (9.0, 9.0, 9.0)))
    scr = N.node("ShaderNodeSeparateColor")
    N.put(scr.inputs[0], scr_n.outputs["Color"])
    scratch, smudge = scr.outputs[0], scr.outputs[1]

    height = N.mul(N.sub(grain, 0.5), r["fine"] * 2)
    base = r["base"] + (1.0,)
    # tone: soft blotches, a little hue-free mottling
    tone = N.add(0.80, N.add(N.mul(big, 0.26), N.mul(mid, 0.14)))
    col = N.mulc(N.rgb(*r["base"]), tone)
    rough = N.add(r["rough"] - 0.09, N.add(N.mul(mid, 0.10), N.mul(smudge, 0.13)))
    metal = r["metal"]

    if r.get("wood"):
        fibre = N.noise(N.scaled(pos, (1.0, 0.045, 1.0)), 900.0, 4.0, 0.7)
        rings = N.noise(N.scaled(pos, (1.0, 0.11, 1.0)), 95.0, 2.0, 0.45)
        band = N.math("PINGPONG", N.mul(rings, 7.0), 0.5)
        col = N.mulc(col, N.add(0.42, N.add(N.mul(band, 1.35), N.mul(fibre, 0.42))))
        pore = N.step(0.56, 0.72, fibre)
        col = N.mulc(col, N.inv(N.mul(pore, 0.45)))
        height = N.sub(height, N.mul(pore, 3.0e-5))
        rough = N.add(rough, N.mul(pore, 0.14))

    if r.get("stipple"):
        v = N.node("ShaderNodeTexVoronoi", feature="F1")
        N.put(v.inputs["Vector"], pos)
        v.inputs["Scale"].default_value = 360.0
        bump = N.inv(N.step(0.12, 0.62, v.outputs["Distance"]))
        height = N.add(height, N.mul(bump, r["stipple"]))
        col = N.mulc(col, N.add(0.78, N.mul(bump, 0.24)))
        rough = N.add(rough, N.mul(N.inv(bump), 0.08))

    # drawn sheets
    paint = None
    ink = sheets.paint if sheets and sum(r["base"]) < 0.6 else (0.035, 0.036, 0.040)     # light marks on dark, dark on light
    if sheets and not r.get("plain"):
        def layer(path, facing, box, v_sock, flip, u_sock=None):
            u = N.math("DIVIDE", N.sub(u_sock or xyz.outputs[1], box[0]), box[1] - box[0])
            v = N.math("DIVIDE", N.sub(v_sock, box[2]), box[3] - box[2])
            cv = N.node("ShaderNodeCombineXYZ")
            N.put(cv.inputs[0], N.inv(u) if flip else u)
            N.put(cv.inputs[1], v)
            t = N.node("ShaderNodeTexImage", image=load_image(path), extension="CLIP", interpolation="Cubic")
            N.put(t.inputs[0], cv.outputs[0])
            s = N.node("ShaderNodeSeparateColor")
            N.put(s.inputs[0], t.outputs["Color"])
            on = N.mul(facing, t.outputs["Alpha"])
            return (N.mul(N.mul(N.sub(s.outputs[0], 128 / 255), sheets.depth), on), N.mul(s.outputs[1], on),
                    N.mul(s.outputs[2], on))
        done = []
        nx, nz = nrm.outputs[0], nrm.outputs[2]
        if sheets.left:      # seen from +X the muzzle (-Y) is on the left
            done.append(layer(sheets.left, N.math("GREATER_THAN", nx, 0.72), sheets.box, xyz.outputs[2], False))
        if sheets.right:     # seen from -X the muzzle is on the right
            done.append(layer(sheets.right, N.math("LESS_THAN", nx, -0.72), sheets.box, xyz.outputs[2], True))
        if sheets.top:
            done.append(layer(sheets.top, N.mul(N.math("GREATER_THAN", nz, 0.72),
                                               N.math("GREATER_THAN", xyz.outputs[2], sheets.top_from)), sheets.top_box, xyz.outputs[0], False))
        if sheets.rear:      # seen from behind -X is on the right
            done.append(layer(sheets.rear, N.math("GREATER_THAN", nrm.outputs[1], 0.72), sheets.rear_box,
                              xyz.outputs[2], True, xyz.outputs[0]))
        sh = pt = po = 0.0
        for h, p, q in done:
            sh, pt, po = N.add(sh, h), N.add(pt, p), N.add(po, q)
        height = N.add(height, sh)
        cut = N.step(0.00002, 0.00022, N.mul(sh, -1.0))      # engraved: dirt sits in it
        col = N.mulc(col, N.inv(N.mul(cut, 0.55)))
        rough = N.add(N.sub(rough, N.mul(po, 0.12)), N.mul(cut, 0.15))
        paint = pt

    # wear: a rubbed band beside the edges, bare material on them, broken up by noise; scratches
    w = r["wear"]
    brk = N.add(N.mul(mid, 0.55), N.mul(small, 0.45))
    rub = N.mul(N.mul(wide, N.step(0.40, 0.66, brk)), min(1.0, w * 1.1))
    col = N.mix(N.mul(rub, 0.45), col, N.mulc(col, 1.9))
    rough = N.sub(rough, N.mul(rub, 0.10))
    chip = N.step(0.60, 0.74, N.add(N.mul(edge, 0.58 + 0.30 * w), N.mul(N.sub(brk, 0.5), 1.5)))
    chip = N.mul(chip, min(1.0, 0.25 + w * 1.3) if w > 0 else 0.0)
    scr_m = N.mul(N.mul(scratch, N.step(0.45, 0.70, big)), 0.55 if w > 0 else 0.0)
    bare = N.max(chip, scr_m)
    bcol, bmet, brou = r["bare"]
    col = N.mix(bare, col, bcol + (1.0,))
    rough = N.mixf(bare, rough, brou)
    metal = N.mixf(bare, metal, bmet)
    height = N.sub(height, N.mul(chip, 1.2e-5))
    if paint is not None:
        p = N.mul(paint, N.step(0.30, 0.46, brk))
        p = N.mul(p, N.inv(N.mul(chip, 0.9)))
        col = N.mix(p, col, ink + (1.0,))
        rough = N.mixf(p, rough, 0.62)
        metal = N.mul(metal, N.inv(p))
    # dust and oil in the corners
    g = N.mul(N.step(0.18, 0.75, N.add(crease, N.mul(N.sub(mid, 0.5), 0.35))), r.get("grime", 0.45))
    col = N.mix(g, col, N.mulc(col, 0.35) if not r.get("moulded") else N.mix(0.55, N.mulc(col, 0.30),
                                                                         (0.055, 0.045, 0.034, 1.0)))
    rough = N.add(rough, N.mul(g, 0.18))
    metal = N.mul(metal, N.inv(N.mul(g, 0.5)))
    rough = N.math("MINIMUM", N.max(rough, 0.16), 0.95)
    orm = N.rgb(occl, rough, metal)

    b = N.node("ShaderNodeBevel", samples=8)
    b.inputs["Radius"].default_value = bevel * (1.8 if r.get("moulded") else 1.0)
    bump = N.node("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 1.0
    bump.inputs["Distance"].default_value = 1.0
    N.put(bump.inputs["Height"], height)
    N.put(bump.inputs["Normal"], b.outputs[0])
    return col, orm, bump.outputs[0]


# --------------------------------------------------------------------------------------------------------- atlas
def select(objs):
    if bpy.context.object and bpy.context.object.mode != "OBJECT":
        bpy.ops.object.mode_set(mode="OBJECT")
    for o in bpy.context.view_layer.objects:
        o.select_set(False)
    for o in objs:
        o.hide_set(False)
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]


def _hemisphere(n):
    out = []
    g = math.pi * (3 - math.sqrt(5))
    for i in range(n):
        z = (i + 0.5) / n
        r = math.sqrt(1 - z * z)
        out.append(Vector((r * math.cos(g * i), r * math.sin(g * i), z)))
    return out


def openness(objs, reach=0.25, rays=20):
    """Per object, per face: the share of rays that leave the gun. Faces no one sees get few texels."""
    verts, polys = [], []
    for o in objs:
        k = len(verts)
        verts += [o.matrix_world @ v.co for v in o.data.vertices]
        o.data.calc_loop_triangles()
        polys += [[k + i for i in t.vertices] for t in o.data.loop_triangles]
    tree = BVHTree.FromPolygons(verts, polys)
    dirs = _hemisphere(rays)
    res = {}
    for o in objs:
        m3 = o.matrix_world.to_3x3()
        vals = []
        by_poly = {}
        for t in o.data.loop_triangles:
            by_poly.setdefault(t.polygon_index, []).append(t)
        for p in o.data.polygons:
            n = (m3 @ p.normal).normalized()
            q = Vector((0, 0, 1)).rotation_difference(n)
            # a big face can carry other parts on its middle: the most open of a few spots counts
            tris = sorted(by_poly.get(p.index, ()), key=lambda t: -t.area)[:6]
            best = 0.0
            for t in tris:
                a, b, c = (o.matrix_world @ o.data.vertices[i].co for i in t.vertices)
                spot = (a + b + c) / 3 + n * 2e-5
                best = max(best, sum(tree.ray_cast(spot, q @ d, reach)[0] is None for d in dirs) / rays)
                if best > 0.3:
                    break
            vals.append(best)
        res[o.name] = vals
    return res


def _islands(me, uv):
    """Face islands of a mesh by shared UV corners."""
    parent = list(range(len(me.polygons)))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    seen = {}
    for p in me.polygons:
        for li in p.loop_indices:
            k = (me.loops[li].vertex_index, round(uv[li][0], 6), round(uv[li][1], 6))
            if k in seen:
                parent[find(p.index)] = find(seen[k])
            else:
                seen[k] = p.index
    out = {}
    for p in me.polygons:
        out.setdefault(find(p.index), []).append(p)
    return out.values()


def atlas(objs, margin_px=4, size=2048, weights=None):
    """One shared atlas for all objects ('atlas'); true to scale, hidden faces small. weights: name part -> scale."""
    opened = openness(objs)
    for o in objs:
        me = o.data
        for u in list(me.uv_layers):
            me.uv_layers.remove(u)
        me.uv_layers.new(name="atlas")
    select(objs)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(50), island_margin=0.0, area_weight=0.0, correct_aspect=True,
                             scale_to_bounds=False)
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode="OBJECT")
    for o in objs:
        me = o.data
        lay = me.uv_layers["atlas"].data
        uv = [tuple(d.uv) for d in lay]
        k = next((s for key, s in (weights or {}).items() if key in o.name), 1.0)
        for isl in _islands(me, uv):
            area = sum(p.area for p in isl) or 1e-12
            op = sum(opened[o.name][p.index] * p.area for p in isl) / area
            s = k * (0.12 if op < 0.02 else 0.45 if op < 0.12 else 1.0)
            if s != 1.0:
                for p in isl:
                    for li in p.loop_indices:
                        lay[li].uv = (uv[li][0] * s, uv[li][1] * s)
    select(objs)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=margin_px / size, shape_method="CONCAVE",
                            scale=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    a3 = a2 = 0.0
    for o in objs:
        me = o.data
        lay = me.uv_layers["atlas"].data
        for p in me.polygons:
            if opened[o.name][p.index] < 0.12:
                continue
            q = [lay[i].uv for i in p.loop_indices]
            a2 += abs(sum(q[i].x * q[(i + 1) % len(q)].y - q[(i + 1) % len(q)].x * q[i].y for i in range(len(q)))) / 2
            a3 += p.area
    log(f"atlas: {len(objs)} objects, {math.sqrt(a2 / a3) * size / 1000:.2f} px per mm on visible faces")


# ---------------------------------------------------------------------------------------------------------- bake
def use_gpu():
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    prefs.compute_device_type = "OPTIX"
    prefs.refresh_devices()
    for d in prefs.devices:
        d.use = d.type == "OPTIX"
    sc.cycles.device = "GPU"


GLOW = "Glow"             # slots ending in _Glow keep their own emissive material


def bake(objs, tag, out_dir, size=2048, sheets=None, bevel=0.0006, extra=(), edge_m=0.0016):
    """Bakes the finish of `objs` (sharing 'atlas') and gives them one game material. `extra` objects stay in the
    scene to cast occlusion; everything else is hidden meanwhile. Returns the material."""
    use_gpu()
    os.makedirs(out_dir, exist_ok=True)
    sc = bpy.context.scene
    keep = set(objs) | set(extra)
    hidden = [o for o in sc.objects if o.type == "MESH" and o not in keep and not o.hide_render]
    for o in hidden:
        o.hide_render = True
    mats = {}
    glow = {}
    for o in objs:
        for i, m in enumerate(o.data.materials):
            if m.name.split(".")[0].lower().endswith(GLOW.lower()):
                glow.setdefault(o.name, []).append(([p.index for p in o.data.polygons if p.material_index == i], m))
            if m.name not in mats:
                b = bpy.data.materials.new("_bake_" + m.name)
                b.use_nodes = True
                b.node_tree.nodes.clear()
                socks = finish_nodes(b, recipe_of(m), sheets, bevel, edge_m)
                out = b.node_tree.nodes.new("ShaderNodeOutputMaterial")
                em = b.node_tree.nodes.new("ShaderNodeEmission")
                dif = b.node_tree.nodes.new("ShaderNodeBsdfDiffuse")
                b.node_tree.links.new(socks[2], dif.inputs["Normal"])
                mats[m.name] = (b, socks, out, em, dif)
            o.data.materials[i] = mats[m.name][0]
    paths = {}
    for key, kind, px, cs, smp in (("base", "EMIT", size, "sRGB", 16), ("orm", "EMIT", size // 2, "Non-Color", 16),
                                   ("normal", "NORMAL", size, "Non-Color", 16)):
        im = bpy.data.images.new(f"{tag}_{key}", px, px, alpha=False)
        im.colorspace_settings.name = cs
        for b, socks, out, em, dif in mats.values():
            nt = b.node_tree
            t = nt.nodes.new("ShaderNodeTexImage")
            t.image = im
            nt.nodes.active = t
            if kind == "EMIT":
                nt.links.new(socks[0 if key == "base" else 1], em.inputs["Color"])
                nt.links.new(em.outputs[0], out.inputs["Surface"])
            else:
                nt.links.new(dif.outputs[0], out.inputs["Surface"])
        sc.cycles.samples = smp
        select(objs)
        t0 = time.time()
        bpy.ops.object.bake(type=kind, use_clear=True, margin=8, margin_type="EXTEND", target="IMAGE_TEXTURES")
        p = os.path.join(out_dir, f"{tag}_{key}.jpg")
        im.filepath_raw = p
        im.file_format = "JPEG"
        im.save(filepath=p, quality=93)
        paths[key] = p
        log(f"baked {tag}_{key} {px}px in {time.time() - t0:.0f}s, {os.path.getsize(p) / 1e6:.2f} MB")
        bpy.data.images.remove(im)
    for o in hidden:
        o.hide_render = False
    gm = game_material(f"M_{tag}", paths)
    for o in objs:
        for p in o.data.polygons:
            p.material_index = 0
        o.data.materials.clear()
        o.data.materials.append(gm)
        for faces, m in glow.get(o.name, ()):
            o.data.materials.append(m)
            for i in faces:
                o.data.polygons[i].material_index = len(o.data.materials) - 1
    for b, *_ in mats.values():
        bpy.data.materials.remove(b)
    return gm


def game_material(name, paths):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.use_backface_culling = True
    nt = mat.node_tree
    P = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")

    def tex(key, cs):
        n = nt.nodes.new("ShaderNodeTexImage")
        n.image = load_image(paths[key], cs)
        return n.outputs["Color"]
    nt.links.new(tex("base", "sRGB"), P.inputs["Base Color"])
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(tex("orm", "Non-Color"), sep.inputs[0])
    nt.links.new(sep.outputs[1], P.inputs["Roughness"])
    nt.links.new(sep.outputs[2], P.inputs["Metallic"])
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.uv_map = "atlas"
    nt.links.new(tex("normal", "Non-Color"), nm.inputs["Color"])
    nt.links.new(nm.outputs[0], P.inputs["Normal"])
    g = bpy.data.node_groups.get("glTF Material Output")
    if g is None:
        g = bpy.data.node_groups.new("glTF Material Output", "ShaderNodeTree")
        g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    gn = nt.nodes.new("ShaderNodeGroup")
    gn.node_tree = g
    nt.links.new(sep.outputs[0], gn.inputs["Occlusion"])
    return mat


def export_glb(path, objs):
    select(objs)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_apply=True,
                              export_yup=True, export_extras=True, export_image_format="AUTO",
                              export_animations=False, export_cameras=False, export_lights=False)
    log("exported", path, f"{os.path.getsize(path) / 1e6:.2f} MB")


# ------------------------------------------------------------------------------------------------------- pictures
def studio(bg=0.30):
    sc = bpy.context.scene
    use_gpu()
    w = bpy.data.worlds.new("GunStudio")
    w.use_nodes = True
    b = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    b.inputs[0].default_value = (bg, bg * 1.02, bg * 1.06, 1)
    b.inputs[1].default_value = 0.8
    sc.world = w
    for loc, e, s, c in (((0.9, -0.9, 1.3), 26, 0.7, (1, .97, .93)), ((-1.2, -0.3, 0.7), 12, 1.0, (.88, .93, 1)),
                         ((0.5, 1.2, 0.9), 18, 0.5, (.9, .95, 1)), ((0.0, 0.0, -1.2), 4, 1.2, (1, 1, 1))):
        ld = bpy.data.lights.new("L", "AREA")
        ld.energy, ld.size, ld.color = e, s, c
        lo = bpy.data.objects.new("L", ld)
        lo.location = loc
        lo.rotation_euler = (-Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(lo)
    sc.view_settings.view_transform = "AgX"
    sc.cycles.use_denoising = True


def shoot(path, eye, target, fov=35, res=(1600, 900), samples=64):
    sc = bpy.context.scene
    cd = bpy.data.cameras.new("Cam")
    cam = bpy.data.objects.new("Cam", cd)
    sc.collection.objects.link(cam)
    cd.angle = math.radians(fov)
    cd.clip_start = 0.005
    cam.location = eye
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.resolution_percentage = 100
    sc.render.film_transparent = False
    sc.cycles.samples = samples
    sc.render.image_settings.file_format = "PNG"
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    bpy.data.objects.remove(cam)
    log("rendered", path)
