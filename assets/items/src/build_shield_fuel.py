"""The body shield's fuel (DIRECTION_LOG 83): four VIALS and the four forearm TANKS that take them. Headless Blender:

  blender.exe -b --factory-startup -P assets/items/src/build_shield_fuel.py [-- --sheet out.png]

A vial is a capped test tube with a round end; the tank sits inside the forearm behind a hatch.
Each grade is a stronger pressure vessel, readable by shape as well as by colour: I bare thin glass in a plain cap, II
thicker glass and steel bands, III a steel cage, IV an armoured sleeve with windows and bolted ends.

- A vial lies along X (its round end at x = 0, its cap and nozzle at the far end), resting on z = 0.
- A tank's Z runs along the forearm from the elbow to the wrist, +Y points out of the arm, and Y = 0 is the arm's
  surface: everything is under it, in a bay BAY_W x BAY_L cut into the arm, and the closed hatch reads as plain arm.
  The elbow end of the bay is a dock: a vial stands in it cap down, its cap's face on DOCK_Y.
- Nodes the game drives: `<NAME>_Liquid`, with its origin at the empty end, is scaled along its length by the level; on a
  tank `<NAME>_Piston` moves with it by LEVEL_LENGTH and `<NAME>_Hatch` turns about its own Z to open. The bore is
  straight, so the length shown IS the share of the fuel left.
"""
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import items_lib as L  # noqa: E402

sys.path.insert(0, os.path.join(L.ROOT, "assets", "characters", "robots"))
import frame_a1  # noqa: E402  (the white frame's paint: its palette and finish)
import robot_lib as R_  # noqa: E402
import numpy as np  # noqa: E402
from pathlib import Path  # noqa: E402

OUT = os.path.join(L.GAME_MODELS, "shield")
# Linear colours of the grades' liquid: white, blue, violet, gold (ui_kit/tokens.rs T1-T4).
FUEL = [(0.78, 0.86, 0.95), (0.015, 0.20, 0.95), (0.24, 0.03, 0.80), (0.95, 0.33, 0.005)]
ROMAN = ["I", "II", "III", "IV"]
# The paint: every hard part is baked with the white frame's own finish (`robot_lib.paint_nodes`), by its material here.
_A1 = frame_a1.PALETTE
PAINT = {
    "Black": _A1["graphite"], "Rubber": dict(color=(0.012, 0.012, 0.013), rough=0.85, wear=0.0),
    "Steel": _A1["steel"], "DarkSteel": _A1["gunmetal"], "Ivory": _A1["white"], "Shell": _A1["white"],
    "Brass": dict(color=(0.45, 0.27, 0.09), rough=0.36, metal=0.7, wear=0.12), "Red": _A1["orange"],
    **{f"Accent_{i + 1}": dict(color=c, rough=0.45, wear=0.2) for i, c in enumerate(FUEL)},
}
FINER = 3.0  # the bake sees the part this much bigger, so chips, scratches and ink lines suit something hand-sized
TEX = 1024
SHEETS = os.path.join(L.ROOT, "assets", "items", "shield", "sheets")
LEVEL_LENGTH = 0.066  # the tank's bore, metres


def mats(g):
    f = L.flat_material
    m = {
        "black": f("M_Fuel_Black", (0.018, 0.020, 0.024), 0.42),
        "rubber": f("M_Fuel_Rubber", (0.010, 0.010, 0.011), 0.85),
        "steel": f("M_Fuel_Steel", (0.46, 0.48, 0.50), 0.28, 1.0),
        "dark": f("M_Fuel_DarkSteel", (0.13, 0.14, 0.155), 0.36, 1.0),
        "ivory": f("M_Fuel_Ivory", (0.66, 0.63, 0.55), 0.40),
        "shell": f("M_Fuel_Shell", (0.70, 0.62, 0.53), 0.55),  # the white frame's own worn cream
        "brass": f("M_Fuel_Brass", (0.62, 0.38, 0.13), 0.30, 1.0),
        "red": f("M_Fuel_Red", (0.70, 0.05, 0.02), 0.4),
        "accent": f(f"M_Fuel_Accent_{g}", FUEL[g - 1], 0.4),
        "liquid": f(f"M_Fuel_Liquid_{g}", FUEL[g - 1], 0.12, 0.0, FUEL[g - 1], 0.35),
    }
    glass = f("M_Fuel_Glass", (0.80, 0.92, 0.95), 0.04)
    p = L._principled(glass)
    p.inputs["Alpha"].default_value = 0.10
    glass.surface_render_method = "BLENDED"
    m["glass"] = glass
    return m


class Kit:
    def __init__(self, name, g):
        self.name, self.g, self.m, self.parts = name, g, mats(g), []

    def add(self, ob, mat):
        ob.data.materials.clear()
        ob.data.materials.append(self.m[mat])
        self.parts.append(ob)
        return ob

    def finish(self, extras):
        """Join the body, parent it and the driven nodes ({suffix: (object, z of its origin)}) to a root."""
        for o in self.parts + [o for o, _z in extras.values()]:
            L.apply_all(o)
        bpy.ops.object.select_all(action="DESELECT")
        for o in self.parts:
            o.select_set(True)
        bpy.context.view_layer.objects.active = self.parts[0]
        bpy.ops.object.join()
        body = bpy.context.view_layer.objects.active
        body.name = body.data.name = f"{self.name}_Body"
        root = bpy.data.objects.new(self.name, None)
        bpy.context.scene.collection.objects.link(root)
        body.parent = root
        out = [body]
        for suffix, (o, origin) in extras.items():
            o.data.transform(Matrix.Translation(-Vector(origin)))
            o.location = origin
            o.name = o.data.name = f"{self.name}_{suffix}"
            o.parent = root
            out.append(o)
        print(f"[fuel] {self.name}: {L.tris(out)} tris")
        return root


def painted(root):
    """Bakes the root's hard parts (all but the glass and the liquid) onto one set of maps in the frame's finish."""
    hard = [o for o in root.children if not o.name.endswith(("_Glass", "_Liquid"))]
    apart = {o: Vector((0, 0.2, 0)) if o.name.endswith("_Hatch") else Vector() for o in hard}  # its shadow off the bay
    zones = list(PAINT)
    copies = []
    for i, o in enumerate(hard):
        me = o.data.copy()
        me.transform(Matrix.Scale(FINER, 4) @ Matrix.Translation(o.location + apart[o]))
        zone = [zones.index(m.name.split(".")[0].removeprefix("M_Fuel_")) for m in me.materials]
        nf = len(me.polygons)
        for name, vals in (("zone", [zone[f.material_index] for f in me.polygons]), ("node", [i] * nf)):
            me.attributes.new(name, "INT", "FACE").data.foreach_set("value", vals)
        me.attributes.new("crest", "FLOAT", "POINT")
        c = bpy.data.objects.new("_paint", me)
        bpy.context.scene.collection.objects.link(c)
        copies.append(c)
    R_.activate(copies, copies[0])
    if len(copies) > 1:
        bpy.ops.object.join()
    one = bpy.context.view_layer.objects.active
    R_.triangulate(one)
    R_.uv_atlas(one, angle=50.0)
    R_.normals(one, 40.0)
    R_.paint_attributes(one, PAINT, zones)
    k = FINER
    look = dict(frame_a1.LOOK, decals=(), ink_skip=None, dirt_height=0.021, tex=TEX, blot=0.14,
                sheets=[dict(image=os.path.join(SHEETS, "hatch.png"), height=os.path.join(SHEETS, "hatch_h.png"), face="back",
                             on="plate", depth=0.0011, u=(-BAY_W / 2 * k, BAY_W / 2 * k), v=(0.0, BAY_L * k),
                             within=(1, 0.19 * k, 0.21 * k))])
    paths = R_.bake_maps(one, root.name.lower(), TEX, Path(bpy.app.tempdir) / "fuel", look, samples=24, emit_size=16)
    mat = R_.game_material(f"M_{root.name}", paths, 0.0)
    R_.strip_attributes(one)
    for i, o in enumerate(hard):
        me = one.data.copy()
        bm = bmesh.new()
        bm.from_mesh(me)
        lay = bm.faces.layers.int["node"]
        bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[lay] != i], context="FACES")
        bm.to_mesh(me)
        bm.free()
        me.attributes.remove(me.attributes["node"])
        me.transform(Matrix.Translation(-(o.location + apart[o])) @ Matrix.Scale(1 / FINER, 4))
        me.materials.clear()
        me.materials.append(mat)
        o.data = me
        me.name = o.name
        R_.normals(o, 40.0)
    bpy.data.objects.remove(one)


def sector(name, profile, a0, a1, steps=8, sm=40):
    """Revolve a closed outline [(r, z), ...] from angle a0 to a1 (degrees), with end faces; 360 makes a full ring."""
    full = a1 - a0 >= 359.9
    bm = bmesh.new()
    n = steps if full else steps + 1
    rings = []
    for i in range(n):
        a = math.radians(a0 + (a1 - a0) * i / steps)
        rings.append([bm.verts.new((r * math.cos(a), r * math.sin(a), z)) for r, z in profile])
    k = len(profile)
    for i in range(steps):
        p, q = rings[i], rings[(i + 1) % n]
        for j in range(k):
            bm.faces.new((p[j], q[j], q[(j + 1) % k], p[(j + 1) % k]))
    if not full:
        bm.faces.new(rings[0])
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = L._obj(name, bm)
    return L.smooth(ob, sm)


def ring(name, r0, r1, z0, z1, ch=0.0008, steps=40):
    """A chamfered band from radius r0 to r1 between heights z0 and z1."""
    return sector(name, [(r0, z0), (r1 - ch, z0), (r1, z0 + ch), (r1, z1 - ch), (r1 - ch, z1), (r0, z1)], 0, 360, steps)


def moved(ob, loc=(0, 0, 0), rot=(0, 0, 0)):
    ob.location = loc
    ob.rotation_euler = [math.radians(a) for a in rot]
    return ob


# ------------------------------------------------------------------------------------------------- vials
R, TOP = 0.0130, 0.088  # the glass's outer radius (its round end too), where the cap starts


def tube(r, n=12, z_top=TOP, skip=0):
    """A test tube's outline from the top down round its end, concentric with the glass."""
    pts = [(r, z_top), (r, R)] + [(r * math.cos(i / n * math.pi / 2), R - r * math.sin(i / n * math.pi / 2))
                                  for i in range(1, n + 1)]
    pts[-1] = (0.0, R - r)
    return pts[:len(pts) - skip]


def shell_of(r0, r1, **kw):
    """The closed outline of the shell between radius r0 and r1."""
    return tube(r1, **kw) + tube(r0, **kw)[::-1]


def valve(k, at, rot=(0, 0, 0)):
    """A stem and a small spoked hand wheel on local Z."""
    base = Matrix.Translation(at) @ Matrix.Rotation(math.radians(rot[2]), 4, "Z") @ Matrix.Rotation(math.radians(rot[0]), 4, "X")

    def put(ob, mat, local=Matrix()):
        ob.matrix_world = base @ local
        bpy.context.view_layer.update()
        k.add(ob, mat)
    put(L.cyl("v", 0.0034, 0.005, verts=6, bev=0.0004), "brass", Matrix.Translation((0, 0, 0.0025)))
    put(L.cyl("v", 0.0016, 0.007, verts=12), "steel", Matrix.Translation((0, 0, 0.0075)))
    put(L.torus("v", 0.0062, 0.0011, major=24, minor=8), "red", Matrix.Translation((0, 0, 0.0105)))
    for a in (0, 60, 120):
        put(L.box("v", (0.0120, 0.0013, 0.0011)), "red",
            Matrix.Rotation(math.radians(a), 4, "Z") @ Matrix.Translation((0, 0, 0.0105)))


def vial(g):
    k = Kit(f"VIAL_{ROMAN[g - 1]}", g)
    wall = [0.0009, 0.0020, 0.0022, 0.0028][g - 1]
    rc = [0.0150, 0.0162, 0.0176, 0.0188][g - 1]  # the cap, heavier with every grade
    hc = [0.017, 0.020, 0.023, 0.025][g - 1]
    z0, z1 = TOP - 0.004, TOP - 0.004 + hc
    metal = ["black", "steel", "dark", "dark"][g - 1]
    k.add(L.lathe("cap", [(0, z0), (rc - 0.0008, z0), (rc, z0 + 0.0008), (rc, z1 - 0.0022), (rc - 0.0022, z1), (0, z1)],
                  steps=48, sm=30), metal)
    n = [28, 24, 18, 12][g - 1]
    for i in range(n):  # the grip
        a = 360 / n * i
        k.add(moved(L.box("grip", (0.0014, 1.5 * rc / n * 2, hc - 0.009), bev=0.0004),
                    (rc * math.cos(math.radians(a)), rc * math.sin(math.radians(a)), z0 + hc / 2 + 0.001), (0, 0, a)),
              "rubber" if g != 2 else "dark")
    k.add(ring("collar", rc - 0.004, rc + 0.0008, z0 + 0.0006, z0 + 0.0032), "accent")
    # The nozzle that plugs into the arm.
    k.add(ring("nozzle", 0.0018, 0.0042, z1 - 0.001, z1 + 0.0065, steps=28), "steel")
    k.add(ring("seal", 0.0036, 0.0048, z1 + 0.0022, z1 + 0.0038, 0.0004, steps=28), "rubber")
    if g >= 2:
        k.add(ring("neck", R, R + 0.0020, TOP - 0.010, TOP - 0.003), "steel")
    if g == 2:
        k.add(ring("band", R, R + 0.0016, 0.030, 0.036), "steel")
    if g == 3:
        for a in (45, 135, 225, 315):
            k.add(sector("rib", shell_of(R + 0.0002, R + 0.0030, skip=2), a - 8, a + 8, 3), "steel")
        for z in (0.0135, 0.046):
            k.add(ring("hoop", R, R + 0.0038, z, z + 0.0045), "steel")
        k.add(sector("cup", [(r, z) for r, z in tube(R + 0.0032) if z < 0.006] + [(r, z) for r, z in tube(R + 0.0002)[::-1] if z < 0.006],
                     0, 360, 40), "dark")
    if g == 4:
        for a in (0, 120, 240):  # an armoured sleeve, three long windows between its plates
            k.add(sector("plate", shell_of(R + 0.0003, R + 0.0050), a - 32, a + 32, 12), "ivory")
        for z in (0.0130, 0.0480, 0.0760):
            k.add(ring("belt", R, R + 0.0064, z, z + 0.0065), "dark")
            for i in range(6):
                a = 60 * i
                t = math.radians(a)
                rr = R + 0.0066
                k.add(moved(L.cyl("bolt", 0.0016, 0.0022, verts=6, bev=0.0002),
                            (rr * math.cos(t), rr * math.sin(t), z + 0.00325), (0, 90, a)), "brass")
        k.add(sector("cup", [(r, z) for r, z in tube(R + 0.0062) if z < 0.0136] +
                     [(r, z) for r, z in tube(R + 0.0003)[::-1] if z < 0.0136], 0, 360, 48), "dark")
        for i in range(6):
            t = math.radians(60 * i)
            k.add(L.cyl("bolt", 0.0019, 0.0022, loc=(0.0128 * math.cos(t), 0.0128 * math.sin(t), z1 + 0.0004), verts=6,
                        bev=0.0003), "brass")
    glass = L.lathe("glass", shell_of(R - wall, R), steps=48, sm=60)
    glass.data.materials.append(k.m["glass"])
    ri = R - wall - 0.0002
    fill = tube(ri, z_top=TOP - 0.012)
    liquid = L.lathe("liquid", [(0, TOP - 0.012)] + fill, steps=40, sm=60)
    liquid.data.materials.append(k.m["liquid"])
    root = k.finish({"Glass": (glass, (0, 0, 0)), "Liquid": (liquid, (0, 0, R - ri))})
    lay = Matrix(((0, 0, 1, 0), (0, 1, 0, 0), (-1, 0, 0, 0), (0, 0, 0, 1)))
    lift = max(max(math.hypot(v.co.x, v.co.y) for v in o.data.vertices) for o in root.children)
    for o in root.children:
        o.data.transform(lay)
        o.location = lay @ Vector(o.location)
        o.data.transform(Matrix.Translation((0, 0, lift)))
    return root


# ------------------------------------------------------------------------------------------------- tanks
TR, TZ = 0.0100, 0.050  # the bore's glass radius, where it starts along the arm
CY = -0.0165  # the tube's axis under the arm's surface
BAY_W, BAY_L, BAY_D = 0.044, 0.128, 0.0335  # the bay cut into the forearm: across, along (from Z = 0), deep
# Where it sits on the white frame's forearm: along the bone from its head, out from the bone, and the tilt that follows
# the arm's taper towards the wrist (degrees).
ARM_ALONG, ARM_OUT, ARM_TILT = 0.040, 0.0485, 5.0
HATCH_T = 0.0030
DOCK_Z, DOCK_Y = 0.0215, -0.0280  # the vial's axis along the arm, and where its cap comes to rest
VIAL_CAP = [0.101, 0.104, 0.107, 0.109]  # the cap's face along each vial


def hatch(k, g):
    """The door over the bay, plain arm from outside, braced more inside with every grade: (object, its hinge)."""
    w, le, zm = BAY_W - 0.0008, BAY_L - 0.0008, BAY_L / 2
    t0, t1 = -0.0015, 0.0015
    parts = []

    def put(ob, mat):
        ob.data.materials.clear()
        ob.data.materials.append(k.m[mat])
        parts.append(ob)
    put(L.box("door", (w, t1 - t0, le), loc=(0, 0, zm), bev=0.0007), "shell")
    put(L.box("pull", (0.0030, 0.0010, 0.016), loc=(-w / 2 + 0.0042, t1, zm), bev=0.0004), "dark")
    inside = t0 - 0.0007
    put(L.box("gasket", (w - 0.006, 0.0008, le - 0.006), loc=(0, t0 - 0.0002, zm)), "rubber")
    for z in ((zm,), (0.030, 0.098), (0.022, zm, 0.106), (0.016, 0.048, 0.080, 0.112))[g - 1]:  # braces
        put(L.box("brace", (w - 0.008, 0.0016, 0.0050), loc=(0, inside, z), bev=0.0005), "steel" if g < 4 else "ivory")
    if g >= 3:
        for sx in (-1, 1):
            put(L.box("brace", (0.0040, 0.0014, le - 0.012), loc=(sx * (w / 2 - 0.008), inside, zm), bev=0.0005), "steel" if g < 4 else "dark")
    for z in (0.020, zm, 0.108):  # the hinge's knuckles, inside the seam
        put(L.cyl("hinge", 0.0014, 0.012, loc=(w / 2 - 0.0010, t0 - 0.0006, z), verts=14, bev=0.0003), "dark")
    for o in parts:
        L.apply_all(o)
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    return bpy.context.view_layer.objects.active, (w / 2, t1, 0)


def tank(g):
    k = Kit(f"TANK_{ROMAN[g - 1]}", g)
    z0, z1 = TZ, TZ + LEVEL_LENGTH
    up = Vector((0, CY, 0))
    wall = [0.0009, 0.0018, 0.0018, 0.0022][g - 1]
    grow = [0.0, 0.0008, 0.0014, 0.0020][g - 1]

    def on(ob, mat):
        ob.location = Vector(ob.location) + up
        return k.add(ob, mat)
    # The bay's liner in the forearm: a dark tray round the tank.
    w, d = 0.0012, BAY_D
    k.add(L.box("floor", (BAY_W, w, BAY_L), loc=(0, -d + w / 2, BAY_L / 2)), "dark")
    for sx in (-1, 1):
        k.add(L.box("side", (w, d, BAY_L), loc=(sx * (BAY_W - w) / 2, -d / 2, BAY_L / 2)), "dark")
    for z in (w / 2, BAY_L - w / 2):
        k.add(L.box("end", (BAY_W, d, w), loc=(0, -d / 2, z)), "dark")
    # The end caps: the elbow end takes the vial, the wrist end feeds the shield.
    rc = TR + 0.0022 + grow
    on(L.lathe("capA", [(0, z0 - 0.0105), (rc - 0.003, z0 - 0.0105), (rc, z0 - 0.0075), (rc, z0 - 0.002), (rc - 0.001, z0 + 0.0005), (0, z0 + 0.0005)],
               steps=36, sm=30), "black")
    on(L.lathe("capB", [(0, z1 - 0.0005), (rc - 0.001, z1 - 0.0005), (rc, z1 + 0.002), (rc, z1 + 0.0065), (rc - 0.003, z1 + 0.0095),
                        (0, z1 + 0.0095)], steps=36, sm=30), "black")
    on(ring("ringA", TR - 0.001, rc + 0.0006, z0 - 0.0055, z0 - 0.003), "accent")
    # The dock: a wide open well for the vial's cap, a socket for its nozzle, and a pipe to the tank.
    well = Matrix.Translation((0, -BAY_D + 0.0012, DOCK_Z)) @ Matrix.Rotation(math.radians(-90), 4, "X")
    for ob, mat, z in ((ring("p", 0.0050, 0.0150, 0, DOCK_Y + BAY_D - 0.0012, steps=40), "steel", 0),
                       (ring("p", 0.0150, 0.0166, 0, 0.0034, steps=40), "accent", 0),
                       (L.cyl("p", 0.0052, 0.0010, verts=24), "rubber", 0.0006)):
        ob.matrix_world = well @ Matrix.Translation((0, 0, z))
        bpy.context.view_layer.update()
        k.add(ob, mat)
    for sx in (-1, 1):
        k.add(L.cyl("pipe", 0.0021, 0.0110, loc=(sx * 0.0045, -BAY_D + 0.0050, z0 - 0.0135), verts=14), "steel")
    if g == 1:  # two spring clips
        for z in (z0 + 0.016, z1 - 0.016):
            on(moved(sector("clip", [(TR + 0.0002, -0.0012), (TR + 0.0012, -0.0012), (TR + 0.0012, 0.0012), (TR + 0.0002, 0.0012)],
                            150, 390, 20), (0, 0, z)), "steel")
    if g == 2:
        on(ring("band", TR, TR + 0.0024, (z0 + z1) / 2 - 0.0035, (z0 + z1) / 2 + 0.0035), "steel")
        for z in (z0 + 0.0015, z1 - 0.0015):
            on(ring("lip", TR, TR + 0.0030, z - 0.0018, z + 0.0018), "steel")
    if g == 3:
        for z in (z0 + 0.0015, z0 + LEVEL_LENGTH / 3, z0 + LEVEL_LENGTH * 2 / 3, z1 - 0.0015):
            on(ring("hoop", TR, TR + 0.0032, z - 0.0017, z + 0.0017), "steel")
        for a in (22, 68, 112, 158):
            t = math.radians(a)
            on(L.cyl("rod", 0.0013, LEVEL_LENGTH, loc=((TR + 0.0030) * math.cos(t), (TR + 0.0030) * math.sin(t), (z0 + z1) / 2),
                     verts=10), "dark")
    if g == 4:
        # An armoured half shell with one long window on top and one each side, bridged twice.
        prof = [(TR + 0.0006, z0), (TR + 0.0030, z0), (TR + 0.0030, z1), (TR + 0.0006, z1)]
        for a0, a1 in ((-20, 12), (40, 66), (114, 140), (168, 200)):
            on(sector("plate", prof, a0, a1, 6), "ivory")
        for z in (z0 + 0.002, z0 + LEVEL_LENGTH * 0.5, z1 - 0.002):
            on(ring("belt", TR + 0.0004, TR + 0.0038, z - 0.0026, z + 0.0026), "dark")
            for a in (53, 127):
                t = math.radians(a)
                on(moved(L.cyl("bolt", 0.0015, 0.0022, verts=6, bev=0.0002),
                         ((TR + 0.0040) * math.cos(t), (TR + 0.0040) * math.sin(t), z), (0, 90, a)), "brass")
    glass = L.lathe("glass", [(TR - wall, z0), (TR, z0), (TR, z1), (TR - wall, z1), (TR - wall, z0)], loc=up, steps=40, sm=60)
    glass.data.materials.append(k.m["glass"])
    ri = TR - wall - 0.0003
    liquid = L.lathe("liquid", [(0, z0), (ri, z0), (ri, z1), (0, z1)], loc=up, steps=36, sm=60)
    liquid.data.materials.append(k.m["liquid"])
    # The piston rides on the liquid: its foot is the level.
    piston = L.lathe("piston", [(0, z1), (ri, z1), (ri, z1 + 0.0010), (ri - 0.0012, z1 + 0.0016), (ri - 0.0012, z1 + 0.0024),
                                (0, z1 + 0.0024)], loc=up, steps=32, sm=30)
    piston.data.materials.append(k.m["dark"])
    return k.finish({"Glass": (glass, (0, 0, 0)), "Liquid": (liquid, (0, CY, z0)), "Piston": (piston, (0, CY, z1)),
                     "Hatch": hatch(k, g)})


def tank_item(root):
    """The tank as an item lying about: its unit out of the arm, hatch up and closed, empty, on z = 0, centred."""
    lay = Matrix(((0, 0, 1, -BAY_L / 2), (1, 0, 0, 0), (0, 1, 0, BAY_D), (0, 0, 0, 1)))
    item = bpy.data.objects.new(root.name + "_ITEM", None)
    bpy.context.scene.collection.objects.link(item)
    for o in root.children:
        if o.name.endswith("_Liquid"):
            continue
        at = Vector((0, CY, TZ)) if o.name.endswith("_Piston") else o.location
        c = bpy.data.objects.new(o.name.replace(root.name, item.name), o.data.copy())
        c.data.transform(lay @ Matrix.Translation(at))
        c.parent = item
        bpy.context.scene.collection.objects.link(c)
    return item


def set_level(root, level):
    """As the game does: the liquid's length and the piston's place."""
    for o in root.children:
        if o.name.endswith("_Liquid"):
            o.scale.z = max(level, 1e-4)
            o.hide_render = level <= 0
        elif o.name.endswith("_Piston"):
            o.location.z = TZ + LEVEL_LENGTH * level


def set_hatch(root, deg):
    next(o for o in root.children if o.name.endswith("_Hatch")).rotation_euler.z = math.radians(deg)


# ------------------------------------------------------------------------------------------------- sheet
def sheet(vials, tanks, path):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    try:
        pr = bpy.context.preferences.addons["cycles"].preferences
        pr.compute_device_type = "OPTIX"
        pr.get_devices()
        for d in pr.devices:
            d.use = True
        sc.cycles.device = "GPU"
    except Exception as e:  # noqa: BLE001
        print("[fuel] CPU render:", e)
    sc.cycles.samples = 64
    sc.cycles.use_denoising = True
    sc.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.42, 0.47, 0.55, 1)
    bg.inputs[1].default_value = 0.55
    floor = L.box("floor", (4, 4, 0.01), loc=(0, 0, -0.0085))
    floor.data.materials.append(L.flat_material("floor", (0.17, 0.18, 0.20), 0.6))
    for i, v in enumerate(vials):
        v.location = (-0.150 + 0.012 * i, 0.105 - 0.047 * i, -0.0035)
        v.rotation_euler = (math.radians(25), 0, math.radians(8))
    for i, (t, lv) in enumerate(zip(tanks, (0.25, 0.5, 0.8, 1.0))):
        set_level(t, lv)
        set_hatch(t, -112)
        # Lying down, the hatch up: arm axis Z -> X on the table, +Y -> up.
        t.matrix_world = (Matrix.Translation((0.035, 0.112 - 0.066 * i, BAY_D - 0.0035))
                          @ Matrix(((0, 0, 1, 0), (1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 1))))
    for loc, e, s in (((-0.4, -0.5, 0.6), 5, 0.3), ((0.5, -0.2, 0.4), 2, 0.25), ((0.1, 0.6, 0.5), 4, 0.4)):
        li = bpy.data.lights.new("a", "AREA")
        li.energy, li.size = e, s
        o = bpy.data.objects.new("a", li)
        o.location = loc
        o.rotation_euler = (Vector((0, 0, 0.04)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        sc.collection.objects.link(o)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.lens = 70
    cam.location = (0.0, -0.46, 0.58)
    cam.rotation_euler = (Vector((0.0, 0.02, 0.01)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = 1800, 1350
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)


def on_arm(path, body):
    """The grade III tank on the white frame's forearm, as the game attaches it (the model in its bind pose)."""
    group = bpy.data.node_groups.get("glTF Material Output")
    if group:  # the paint's own: the importer wants to make its own, with more sockets
        group.name = "fuel_material_output"
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=body)
    new = [o for o in bpy.data.objects if o not in before]
    arm = next(o for o in new if o.type == "ARMATURE")
    arm.data.pose_position = "REST"
    bpy.context.view_layer.update()
    bone = arm.data.bones["lowerarm_l"]
    head, tail = arm.matrix_world @ bone.head_local, arm.matrix_world @ arm.data.bones["hand_l"].head_local
    axis = (tail - head).normalized()
    out = (Vector((0, 0, 1)) - axis * axis.z).normalized()
    side = out.cross(axis)
    print("[fuel] forearm", head, tail, "length", (tail - head).length)
    root = bpy.data.objects["TANK_III"]
    set_level(root, 0.65)
    m = Matrix((side, out, axis)).transposed().to_4x4() @ Matrix.Rotation(math.radians(ARM_TILT), 4, "X")
    at = Matrix.Translation(head + axis * ARM_ALONG + out * ARM_OUT) @ m
    root.matrix_world = at
    for o in bpy.data.objects:
        if o.name.startswith(("VIAL", "TANK_I_", "TANK_II_", "TANK_IV", "floor")):
            o.hide_render = True
    # The bay, cut here only for the picture: the frame's own model gets it from frame_a1.py.
    cutter = L.box("cutter", (BAY_W, BAY_D + 0.03, BAY_L), loc=(0, (0.03 - BAY_D) / 2, BAY_L / 2))
    L.apply_all(cutter)
    cutter.matrix_world = at
    cutter.hide_render = True
    for o in new:
        if o.type != "MESH":
            continue
        if not o.name.endswith("LOD0"):
            o.hide_render = True
            continue
        bm = bmesh.new()  # only the forearm's surroundings, so the cut is quick
        bm.from_mesh(o.data)
        far = [v for v in bm.verts if (o.matrix_world @ v.co - head).length > 0.45]
        bmesh.ops.delete(bm, geom=far, context="VERTS")
        bm.to_mesh(o.data)
        bm.free()
        b = o.modifiers.new("bay", "BOOLEAN")
        b.object, b.operation, b.solver, b.use_self = cutter, "DIFFERENCE", "EXACT", True
    cam = bpy.context.scene.camera
    mid = head + axis * 0.105
    cam.location = mid + Vector((0.05, -0.30, 0.50))
    cam.data.lens = 62
    cam.rotation_euler = (mid - cam.location).to_track_quat("-Z", "Y").to_euler()
    for o in bpy.data.objects:
        if o.type == "LIGHT":
            o.location = o.location + mid
    vial3 = bpy.data.objects["VIAL_III"]
    for name, deg in (("closed", 0), ("open", -112)):
        set_hatch(root, deg)
        for c in vial3.children:
            c.hide_render = deg == 0
        if deg:  # nozzle down in the port, half drained
            set_level(root, 0.6)
            lift = max(v.co.z for c in vial3.children for v in c.data.vertices) / 2
            seat = Matrix.Translation((0, VIAL_CAP[2] + DOCK_Y, DOCK_Z)) @ Matrix(((0, 1, 0, 0), (-1, 0, 0, 0), (0, 0, 1, 0), (0, 0, 0, 1)))
            vial3.matrix_world = at @ seat @ Matrix.Translation((0, 0, -lift))
        bpy.context.scene.render.filepath = path.replace(".png", f"_{name}.png")
        bpy.ops.render.render(write_still=True)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    L.reset()
    vials = [vial(g) for g in (1, 2, 3, 4)]
    tanks = [tank(g) for g in (1, 2, 3, 4)]
    for r in vials + tanks:
        painted(r)
    for r in vials + tanks:
        L.export_glb(r, os.path.join(OUT, r.name.lower() + ".glb"))
    items = [tank_item(t) for t in tanks]
    for i in items:
        L.export_glb(i, os.path.join(OUT, i.name.lower() + ".glb"))
        for c in list(i.children) + [i]:
            bpy.data.objects.remove(c)
    L.save_blend(os.path.join(L.SRC_BLENDS, "shield", "shield_fuel.blend"))
    if "--sheet" in argv:
        sheet(vials, tanks, os.path.abspath(argv[argv.index("--sheet") + 1]))
    if "--arm" in argv:
        on_arm(os.path.abspath(argv[argv.index("--arm") + 1]),
               os.path.join(L.ROOT, "game", "assets", "characters", "a1", "a1.glb"))


if __name__ == "__main__":
    main()
