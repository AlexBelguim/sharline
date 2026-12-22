"""The body shield's fuel (DIRECTION_LOG 83): four VIALS and the four forearm TANKS that take them. Headless Blender:

  blender.exe -b --factory-startup -P assets/items/src/build_shield_fuel.py [-- --sheet out.png]

Each grade is a stronger pressure vessel, readable by shape as well as by colour: I bare thin glass in a plain cap (the
user's sketch), II thicker glass and a steel band, III a steel cage and a valve, IV an armoured shell with windows,
bolted ends and a gauge.

- A vial stands on its base along Z. A tank lies along the forearm: Z runs from the elbow to the wrist, +Y points out
  of the arm, and Y = 0 is the arm's surface.
- Nodes the game drives: `<NAME>_Liquid`, with its origin at the empty end, is scaled along its length by the level
  (glTF Y), and on a tank `<NAME>_Piston` moves with it by LEVEL_LENGTH. The bore is straight, so the length shown IS
  the share of the fuel left.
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

OUT = os.path.join(L.GAME_MODELS, "shield")
# Linear colours of the grades' liquid: white, blue, violet, gold (ui_kit/tokens.rs T1-T4).
FUEL = [(0.78, 0.86, 0.95), (0.015, 0.20, 0.95), (0.24, 0.03, 0.80), (0.95, 0.33, 0.005)]
ROMAN = ["I", "II", "III", "IV"]
LEVEL_LENGTH = 0.074  # the tank's bore, metres


def mats(g):
    f = L.flat_material
    m = {
        "black": f("M_Fuel_Black", (0.018, 0.020, 0.024), 0.42),
        "rubber": f("M_Fuel_Rubber", (0.010, 0.010, 0.011), 0.85),
        "steel": f("M_Fuel_Steel", (0.46, 0.48, 0.50), 0.28, 1.0),
        "dark": f("M_Fuel_DarkSteel", (0.13, 0.14, 0.155), 0.36, 1.0),
        "ivory": f("M_Fuel_Ivory", (0.66, 0.63, 0.55), 0.40),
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
R, Z0, STRAIGHT, TIP = 0.0165, 0.040, 0.030, 0.050  # glass radius, its foot, its straight wall, its pointed dome


def ogive(r=R, grow=0.0, n=14, z_from=Z0, tip=TIP):
    """The sketch's outline: a straight wall, then a long rounded point."""
    pts = [(r + grow, z_from), (r + grow, Z0 + STRAIGHT)]
    for i in range(1, n + 1):
        t = i / n * math.pi / 2
        pts.append(((r + grow) * math.cos(t), Z0 + STRAIGHT + (tip + grow) * math.sin(t)))
    pts[-1] = (0.0, pts[-1][1])
    return pts


def hollow(outline, wall):
    """A shell's closed outline: out along `outline`, back `wall` inside it."""
    back = [(max(r - wall, 0.0), z - (wall if r < 1e-6 else 0.0)) for r, z in outline]
    return outline + back[::-1]


def gauge(k, at, rot, r=0.0078):
    base = Matrix.Translation(at) @ Matrix.Rotation(math.radians(rot[2]), 4, "Z") @ Matrix.Rotation(math.radians(rot[0]), 4, "X")

    def put(ob, mat, local=Matrix()):
        ob.matrix_world = base @ local
        bpy.context.view_layer.update()
        k.add(ob, mat)
    put(L.cyl("g", r, 0.006, verts=28, bev=0.0008), "brass")
    put(L.cyl("g", r * 0.82, 0.0062, verts=28), "ivory", Matrix.Translation((0, 0, 0.0002)))
    for i in range(7):
        a = math.radians(-120 + 40 * i)
        put(L.box("g", (0.0005, 0.0016, 0.0004)), "red" if i == 6 else "black",
            Matrix.Rotation(a, 4, "Z") @ Matrix.Translation((0, r * 0.66, 0.0035)))
    put(L.box("g", (0.0007, r * 0.75, 0.0005)), "red",
        Matrix.Rotation(math.radians(70), 4, "Z") @ Matrix.Translation((0, r * 0.25, 0.0038)))
    put(L.cyl("g", 0.0011, 0.0014, verts=10), "dark", Matrix.Translation((0, 0, 0.0036)))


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
    wall = [0.0010, 0.0024, 0.0024, 0.0030][g - 1]
    # The base: the sketch's black block, a knurled grip, heavier with every grade.
    rb = [0.0215, 0.0225, 0.0240, 0.0265][g - 1]
    k.add(L.lathe("base", [(0, 0), (rb - 0.0025, 0), (rb, 0.0025), (rb, 0.033), (rb - 0.002, 0.036), (R + 0.0035, 0.037),
                           (R + 0.0030, Z0 + 0.003), (R - 0.004, Z0 + 0.003), (0, Z0 - 0.002)], steps=48, sm=30), "black")
    n = 20
    for i in range(n):
        a = 360 / n * i
        k.add(moved(L.box("grip", (0.0022, 0.0030, 0.017), bev=0.0007),
                    (rb * math.cos(math.radians(a)), rb * math.sin(math.radians(a)), 0.0165), (0, 0, a)), "rubber")
    k.add(ring("collar", rb - 0.004, rb + 0.0006, 0.0282, 0.0318), "accent")
    # The nozzle under the base that goes into the arm.
    k.add(ring("foot", 0.004, 0.0105, -0.0035, 0.001, steps=28), "steel")
    if g >= 2:
        k.add(ring("neck", R + 0.0005, R + 0.0052, Z0 - 0.003, Z0 + 0.004), "steel")
        k.add(ring("band", R + 0.0002, R + 0.0026, Z0 + 0.018, Z0 + 0.025), "steel")
        k.add(moved(L.box("clasp", (0.0045, 0.008, 0.0085), bev=0.0008), (R + 0.0030, 0, Z0 + 0.0215)), "dark")
    if g == 3:
        rib = [p for p in ogive(grow=0.0036, z_from=Z0 + 0.002)][:-3]
        for a in (45, 135, 225, 315):
            k.add(sector("rib", hollow(rib, 0.0030), a - 6.5, a + 6.5, 3), "steel")
        k.add(ring("hoop", R + 0.0002, R + 0.0042, Z0 + STRAIGHT - 0.001, Z0 + STRAIGHT + 0.004), "steel")
        k.add(L.lathe("crown", [(0, 0.1245), (0.0042, 0.1240), (0.0062, 0.1215), (0.0085, 0.1165), (0.0085, 0.1125), (0, 0.1125)],
                      steps=32), "dark")
        valve(k, (0, 0, 0.1235))
        k.add(L.lathe("skirt", [(rb - 0.001, 0.003), (rb + 0.0022, 0.0035), (rb + 0.0022, 0.0075), (rb - 0.001, 0.008)], steps=40),
              "dark")
    if g == 4:
        shell = ogive(grow=0.0052, z_from=Z0 + 0.002)
        low, high = 4, 8
        for a in (0, 90, 180, 270):  # the plates between the windows
            k.add(sector("plate", hollow(shell[:-2], 0.0042), a - 26 + 45, a + 26 + 45, 10), "ivory")
        k.add(sector("belt", hollow([(R + 0.0056, Z0 + 0.001), (R + 0.0074, Z0 + 0.002), (R + 0.0074, Z0 + 0.010),
                                     (R + 0.0056, Z0 + 0.011)], 0.003), 0, 360, 48), "dark")
        tz = shell[1 + high][1]
        cap = [(r + 0.0014, z) for r, z in shell[1 + high:-1]]
        k.add(L.lathe("dome", [(0, tz)] + cap + [(0, cap[-1][1] + 0.0015)], steps=48), "dark")
        k.add(L.cyl("crownnut", 0.0052, 0.006, loc=(0, 0, cap[-1][1] + 0.003), verts=6, bev=0.0006), "brass")
        for i in range(8):
            a = math.radians(45 * i + 22.5)
            k.add(moved(L.cyl("bolt", 0.0019, 0.0026, verts=6, bev=0.0003),
                        ((R + 0.0074) * math.cos(a), (R + 0.0074) * math.sin(a), Z0 + 0.006), (0, 90, math.degrees(a))), "brass")
        for a in (45, 135, 225, 315):
            for z in (Z0 + 0.020, Z0 + 0.034):
                t = math.radians(a)
                rr = R + 0.0054
                k.add(moved(L.cyl("rivet", 0.0014, 0.0014, verts=10, bev=0.0002), (rr * math.cos(t), rr * math.sin(t), z),
                            (0, 90, a)), "steel")
        k.add(L.lathe("skirt", [(rb - 0.001, 0.002), (rb + 0.0030, 0.003), (rb + 0.0030, 0.0085), (rb - 0.001, 0.0095)], steps=44),
              "dark")
        gauge(k, (0, -(rb + 0.0022), 0.0185), (90, 0, 0), 0.0092)
    glass = L.lathe("glass", hollow(ogive(), wall)[:-1] + [(R - wall, Z0)], steps=48, sm=60)
    glass.data.materials.append(k.m["glass"])
    inner = ogive(r=R - wall - 0.0003, tip=TIP - wall - 0.004)
    liquid = L.lathe("liquid", [(0, Z0)] + inner, steps=40, sm=60)
    liquid.data.materials.append(k.m["liquid"])
    return k.finish({"Glass": (glass, (0, 0, 0)), "Liquid": (liquid, (0, 0, Z0))})


# ------------------------------------------------------------------------------------------------- tanks
TR, TZ = 0.0105, 0.020  # the bore's glass radius, where it starts along the arm
ARM_SURFACE = 0.047  # the outer face of the white frame's forearm from its bone (armor_look.ron measures up to 0.060)
CY = 0.0145  # the tube's axis above the arm's surface


def tank(g):
    k = Kit(f"TANK_{ROMAN[g - 1]}", g)
    z0, z1 = TZ, TZ + LEVEL_LENGTH
    up = Vector((0, CY, 0))
    wall = [0.0009, 0.0018, 0.0018, 0.0022][g - 1]
    grow = [0.0, 0.0012, 0.0016, 0.0030][g - 1]

    def on(ob, mat):
        ob.location = Vector(ob.location) + up
        return k.add(ob, mat)
    # The bed on the forearm, with a rail either side and tick marks for the quarters.
    k.add(L.prism("bed", [(-0.0150, -0.004), (0.0150, -0.004), (0.0165, 0.0030), (0.0135, 0.0060), (-0.0135, 0.0060),
                          (-0.0165, 0.0030)], 0.114, loc=(0, 0, 0.057), bev=0.0012), "ivory" if g != 4 else "dark")
    for sx in (-1, 1):
        k.add(L.box("rail", (0.0024, 0.0052, LEVEL_LENGTH + 0.004), loc=(sx * 0.0128, 0.0074, (z0 + z1) / 2), bev=0.0006), "dark")
        for i in range(5):
            k.add(L.box("tick", (0.0030, 0.0012, 0.0010 if i % 2 else 0.0016),
                        loc=(sx * 0.0128, 0.0103, z0 + LEVEL_LENGTH * i / 4)), "accent")
    # The end caps: the elbow end takes the vial, the wrist end feeds the shield.
    rc = TR + 0.0022 + grow
    on(L.lathe("capA", [(0, 0.002), (rc - 0.003, 0.002), (rc, 0.005), (rc, z0 - 0.002), (rc - 0.001, z0 + 0.0005), (0, z0 + 0.0005)],
               steps=36, sm=30), "black")
    on(L.lathe("capB", [(0, z1 - 0.0005), (rc - 0.001, z1 - 0.0005), (rc, z1 + 0.002), (rc, z1 + 0.009), (rc - 0.003, z1 + 0.012),
                        (0, z1 + 0.012)], steps=36, sm=30), "black")
    on(ring("ringA", TR - 0.001, rc + 0.0006, z0 - 0.0055, z0 - 0.003), "accent")
    # The port: a dark throat in a steel ring, tipped out of the arm.
    port = Matrix.Translation((0, CY + 0.0060, 0.0085)) @ Matrix.Rotation(math.radians(-90), 4, "X")
    for ob, mat, z in ((ring("p", 0.0046, 0.0074, 0, 0.0085, steps=28), "steel", 0),
                       (L.cyl("p", 0.0048, 0.002, verts=24), "rubber", 0.0055)):
        ob.matrix_world = port @ Matrix.Translation((0, 0, z))
        bpy.context.view_layer.update()
        k.add(ob, mat)
    # A hose from the wrist end back into the arm.
    for i, (y, z, a) in enumerate([(CY, z1 + 0.0135, 0), (CY - 0.0018, z1 + 0.0168, 35), (CY - 0.0055, z1 + 0.0188, 65),
                                   (CY - 0.0098, z1 + 0.0192, 90)]):
        k.add(L.cyl("hose", 0.0040, 0.0052, loc=(0, y, z), rot=(a, 0, 0), verts=16, bev=0.0006), "steel" if i == 0 else "rubber")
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
            on(ring("hoop", TR, TR + 0.0034, z - 0.0017, z + 0.0017), "steel")
        for a in (22, 68, 112, 158):
            t = math.radians(a)
            on(L.cyl("rod", 0.0013, LEVEL_LENGTH, loc=((TR + 0.0030) * math.cos(t), (TR + 0.0030) * math.sin(t), (z0 + z1) / 2),
                     verts=10), "dark")
        valve(k, (0, CY + rc - 0.0005, z1 + 0.006), (-90, 0, 0))
    if g == 4:
        # An armoured half shell with one long window on top and one each side, bridged twice.
        prof = [(TR + 0.0006, z0), (TR + 0.0044, z0), (TR + 0.0044, z1), (TR + 0.0006, z1)]
        for a0, a1 in ((-20, 12), (40, 66), (114, 140), (168, 200)):
            on(sector("plate", prof, a0, a1, 6), "ivory")
        for z in (z0 + 0.002, z0 + LEVEL_LENGTH * 0.5, z1 - 0.002):
            on(ring("belt", TR + 0.0004, TR + 0.0056, z - 0.0026, z + 0.0026), "dark")
            for a in (53, 127):
                t = math.radians(a)
                on(moved(L.cyl("bolt", 0.0015, 0.0022, verts=6, bev=0.0002),
                         ((TR + 0.0060) * math.cos(t), (TR + 0.0060) * math.sin(t), z), (0, 90, a)), "brass")
        gauge(k, (0, CY + rc - 0.0008, z1 + 0.0065), (-90, 0, 0), 0.0068)
    glass = L.lathe("glass", [(TR - wall, z0), (TR, z0), (TR, z1), (TR - wall, z1), (TR - wall, z0)], loc=up, steps=40, sm=60)
    glass.data.materials.append(k.m["glass"])
    ri = TR - wall - 0.0003
    liquid = L.lathe("liquid", [(0, z0), (ri, z0), (ri, z1), (0, z1)], loc=up, steps=36, sm=60)
    liquid.data.materials.append(k.m["liquid"])
    # The piston rides on the liquid: its foot is the level.
    piston = L.lathe("piston", [(0, z1), (ri, z1), (ri, z1 + 0.0010), (ri - 0.0012, z1 + 0.0016), (ri - 0.0012, z1 + 0.0024),
                                (0, z1 + 0.0024)], loc=up, steps=32, sm=30)
    piston.data.materials.append(k.m["dark"])
    return k.finish({"Glass": (glass, (0, 0, 0)), "Liquid": (liquid, (0, CY, z0)), "Piston": (piston, (0, CY, z1))})


def set_level(root, level):
    """As the game does: the liquid's length and the piston's place."""
    for o in root.children:
        if o.name.endswith("_Liquid"):
            o.scale.z = max(level, 1e-4)
            o.hide_render = level <= 0
        elif o.name.endswith("_Piston"):
            o.location.z = TZ + LEVEL_LENGTH * level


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
    sc.cycles.samples = 96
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
        v.location = (-0.105 + 0.07 * i, 0.05, 0.0)
        v.rotation_euler.z = math.radians(8)
    for i, (t, lv) in enumerate(zip(tanks, (0.25, 0.5, 0.8, 1.0))):
        set_level(t, lv)
        # Lying down, the window up: arm axis Z -> X on the table, +Y -> up, tilted to the camera.
        t.matrix_world = (Matrix.Translation((-0.140 + 0.148 * (i % 2) , -0.030 - 0.052 * (i // 2), 0.004))
                          @ Matrix.Rotation(math.radians(20), 4, "X")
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
    cam.location = (0.0, -0.62, 0.40)
    cam.rotation_euler = (Vector((0.0, 0.0, 0.035)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.resolution_x, sc.render.resolution_y = 1800, 1350
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)


def on_arm(path, body):
    """The grade III tank on the white frame's forearm, as the game attaches it (the model in its bind pose)."""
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
    m = Matrix((side, out, axis)).transposed().to_4x4()
    root.matrix_world = Matrix.Translation(head + axis * 0.048 + out * ARM_SURFACE) @ m
    for o in bpy.data.objects:
        if o.name.startswith(("VIAL", "TANK_I_", "TANK_II_", "TANK_IV", "floor")):
            o.hide_render = True
    cam = bpy.context.scene.camera
    mid = head + axis * 0.10
    cam.location = mid + Vector((0.10, -0.42, 0.40))
    cam.data.lens = 60
    cam.rotation_euler = (mid - cam.location).to_track_quat("-Z", "Y").to_euler()
    for o in bpy.data.objects:
        if o.type == "LIGHT":
            o.location = o.location + mid
    bpy.context.scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    L.reset()
    vials = [vial(g) for g in (1, 2, 3, 4)]
    tanks = [tank(g) for g in (1, 2, 3, 4)]
    for r in vials + tanks:
        L.export_glb(r, os.path.join(OUT, r.name.lower() + ".glb"))
    L.save_blend(os.path.join(L.SRC_BLENDS, "shield", "shield_fuel.blend"))
    if "--sheet" in argv:
        sheet(vials, tanks, os.path.abspath(argv[argv.index("--sheet") + 1]))
    if "--arm" in argv:
        on_arm(os.path.abspath(argv[argv.index("--arm") + 1]),
               os.path.join(L.ROOT, "game", "assets", "characters", "a1", "a1.glb"))


if __name__ == "__main__":
    main()
