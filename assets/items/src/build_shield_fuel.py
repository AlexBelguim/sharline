"""The body shield's fuel (DIRECTION_LOG 83): four VIALS and the four infill PORTS that take them. Headless Blender:

  blender.exe -b --factory-startup -P assets/items/src/build_shield_fuel.py [-- --sheet out.png] [--arm out.png] [--only-ports]

A vial is a capped test tube with a round end; the port is a small fitting on the forearm that its nozzle plugs into.
Each grade is a stronger pressure vessel, readable by shape as well as by colour: a vial is I bare thin glass in a plain
cap, II thicker glass and steel bands, III a steel cage, IV an armoured sleeve with windows and bolted ends; a port has a
heavier collar and more to hold it down.

- A vial lies along X (its round end at x = 0, its cap and nozzle at the far end), resting on z = 0.
- A port stands on z = 0, the arm's skin: its collar and mouth above, its regulator under it, inside the arm. The vial's cap
  rests on its lip (PORT_LIP) with the nozzle down the mouth.
- `<NAME>_Liquid` is the node the game drives: its origin is the empty end, and it is scaled along its length.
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
PORT_LIP = 0.0060  # the port's lip over the arm's skin
PORT_FOOT = 0.0060  # how far its flange reaches into the skin, past an uneven plate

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
    tex = TEX if root.name.startswith("VIAL") else TEX // 2
    hard = [o for o in root.children if not o.name.endswith(("_Glass", "_Liquid"))]
    zones = list(PAINT)
    copies = []
    for i, o in enumerate(hard):
        me = o.data.copy()
        me.transform(Matrix.Scale(FINER, 4) @ Matrix.Translation(o.location))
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
    look = dict(frame_a1.LOOK, decals=(), ink_skip=None, dirt_height=0.021, tex=tex, blot=0.14, sheets=[])
    paths = R_.bake_maps(one, root.name.lower(), tex, Path(bpy.app.tempdir) / "fuel", look, samples=24, emit_size=16)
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
        me.transform(Matrix.Translation(-o.location) @ Matrix.Scale(1 / FINER, 4))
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
R, TOP = 0.0130, 0.137  # the glass's outer radius (its round end too), where the cap starts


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
        k.add(ring("band", R, R + 0.0016, 0.050, 0.056), "steel")
    if g == 3:
        for a in (45, 135, 225, 315):
            k.add(sector("rib", shell_of(R + 0.0002, R + 0.0030, skip=2), a - 8, a + 8, 3), "steel")
        for z in (0.0135, 0.0720):
            k.add(ring("hoop", R, R + 0.0038, z, z + 0.0045), "steel")
        k.add(sector("cup", [(r, z) for r, z in tube(R + 0.0032) if z < 0.006] + [(r, z) for r, z in tube(R + 0.0002)[::-1] if z < 0.006],
                     0, 360, 40), "dark")
    if g == 4:
        for a in (0, 120, 240):  # an armoured sleeve, three long windows between its plates
            k.add(sector("plate", shell_of(R + 0.0003, R + 0.0050), a - 32, a + 32, 12), "ivory")
        for z in (0.0130, 0.0690, 0.1250):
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


# ------------------------------------------------------------------------------------------------- ports
# Where it sits on the white frame's forearm: along the bone from its head, out from the bone to the skin, and the tilt
# that follows the skin there (degrees; ray cast on a1.glb).
ARM_ALONG, ARM_OUT, ARM_TILT = 0.074, 0.0507, 2.3
VIAL_CAP = [0.150, 0.153, 0.156, 0.158]  # the cap's face along each vial


def port(g):
    k = Kit(f"PORT_{ROMAN[g - 1]}", g)
    mouth, lip = 0.0054, PORT_LIP
    rl = [0.0088, 0.0096, 0.0104, 0.0112][g - 1]  # the collar round the mouth
    rf = [0.0125, 0.0138, 0.0150, 0.0162][g - 1]  # the flange on the skin
    metal = ["black", "steel", "dark", "dark"][g - 1]
    # The flange, its foot sunk in the skin, and the collar with a rounded lip.
    k.add(L.lathe("flange", [(0, -PORT_FOOT), (rf, -PORT_FOOT), (rf, 0.0014), (rf - 0.0012, 0.0024), (rl, 0.0024), (rl, 0.0012), (0, 0.0012)],
                  steps=48, sm=30), "ivory" if g == 4 else metal)
    k.add(sector("collar", [(mouth, 0.0008), (rl, 0.0008), (rl, lip - 0.0022), (rl - 0.0014, lip - 0.0006), (rl - 0.0022, lip),
                            (mouth + 0.0010, lip), (mouth, lip - 0.0010)], 0, 360, 48), "steel" if g != 2 else "dark")
    k.add(ring("colour", rl - 0.0004, rl + 0.0009, 0.0026, 0.0041, 0.0004, 48), "accent")
    # Down the mouth: a rubber seal and the spring valve's plug that a nozzle pushes in.
    k.add(ring("seal", mouth - 0.0008, mouth + 0.0004, 0.0036, 0.0046, 0.0003, 32), "rubber")
    k.add(L.lathe("plug", [(0, 0.0008), (mouth, 0.0008), (mouth, 0.0016), (0.0022, 0.0016), (0.0016, 0.0026), (0, 0.0028)],
                  steps=28, sm=30), "brass" if g >= 3 else "dark")
    # What holds it down: more of it with every grade.
    n = [2, 4, 6, 8][g - 1]
    rb = (rl + rf) / 2 + 0.0003
    for i in range(n):
        a = 360 / n * i + (0 if g == 1 else 180 / n)
        t = math.radians(a)
        k.add(moved(L.cyl("bolt", 0.0011 if g < 4 else 0.0013, 0.0014, verts=6, bev=0.0002), (rb * math.cos(t), rb * math.sin(t), 0.0029), (0, 0, a)),
              "steel" if g < 4 else "brass")
    if g >= 3:  # bayonet lugs round the collar
        for a in (0, 120, 240):
            k.add(sector("lug", [(rl - 0.0006, 0.0044), (rl + 0.0016, 0.0044), (rl + 0.0016, lip - 0.0002), (rl - 0.0006, lip - 0.0002)],
                         a - 14, a + 14, 5), "steel" if g == 3 else "ivory")
    # Under the skin: the regulator that holds the pressure, seen when the port is out of an arm.
    rr = [0.0072, 0.0088, 0.0104, 0.0118][g - 1]
    deep = [0.013, 0.017, 0.021, 0.024][g - 1]
    z1, z0 = -PORT_FOOT + 0.0004, -PORT_FOOT - deep
    k.add(L.lathe("body", [(0, z0), (rr - 0.0014, z0), (rr, z0 + 0.0014), (rr, z1), (0, z1)], steps=40, sm=30), "dark")
    for i in range(g):
        z = z0 + deep * (i + 0.7) / (g + 0.6)
        k.add(ring("band", rr - 0.0004, rr + 0.0011, z, z + 0.0022, 0.0004, 40), "steel" if i % 2 == 0 else "accent")
    k.add(L.cyl("outlet", 0.0030, 0.0050, loc=(0, 0, z0 - 0.0020), verts=20, bev=0.0005), "steel")
    k.add(L.cyl("nut", 0.0046, 0.0026, loc=(0, 0, z0 - 0.0008), verts=6, bev=0.0004), "brass")
    return k.finish({})


def port_item(root):
    """The port as an item lying about: the same, standing on its outlet's end, z = 0."""
    low = min(v.co.z for o in root.children for v in o.data.vertices)
    item = bpy.data.objects.new(root.name + "_ITEM", None)
    bpy.context.scene.collection.objects.link(item)
    for o in root.children:
        c = bpy.data.objects.new(o.name.replace(root.name, item.name), o.data.copy())
        c.data.transform(Matrix.Translation(o.location - Vector((0, 0, low))))
        c.parent = item
        bpy.context.scene.collection.objects.link(c)
    return item


def sheet(vials, items, path):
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
        v.location = (-0.174 + 0.012 * i, 0.105 - 0.047 * i, -0.0035)
        v.rotation_euler = (math.radians(25), 0, math.radians(8))
    for i, t in enumerate(items):
        t.location = (0.060, 0.090 - 0.052 * i, -0.0035)
        for c in t.children:  # and one on its side, for the regulator
            d = bpy.data.objects.new("lying", c.data)
            sc.collection.objects.link(d)
            d.matrix_world = Matrix.Translation((0.105, 0.090 - 0.052 * i, 0.0125)) @ Matrix.Rotation(math.radians(110), 4, "Y")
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


def imported(path):
    """A GLB's new objects (the paint's own node group has the name the importer wants, with fewer sockets)."""
    group = bpy.data.node_groups.get("glTF Material Output")
    if group:
        group.name = "fuel_material_output"
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=path)
    return [o for o in bpy.data.objects if o not in before]


def on_arm(path, body, ports, vials):
    """Each port on the white frame's forearm, as the game attaches it (the model in its bind pose), and III refilling."""
    new = imported(body)
    arm = next(o for o in new if o.type == "ARMATURE")
    arm.data.pose_position = "REST"
    bpy.context.view_layer.update()
    head, tail = (arm.matrix_world @ arm.data.bones[b].head_local for b in ("lowerarm_l", "hand_l"))
    axis = (tail - head).normalized()
    out = (Vector((0, 0, 1)) - axis * axis.z).normalized()
    side = out.cross(axis)
    m = Matrix((side, axis, out)).transposed().to_4x4()
    if m.determinant() < 0:
        m = Matrix((-side, axis, out)).transposed().to_4x4()
    at = Matrix.Translation(head + axis * ARM_ALONG + out * ARM_OUT) @ m @ Matrix.Rotation(-math.radians(ARM_TILT), 4, "X")
    keep = {c for r in ports for c in r.children} | {o for o in new if o.name.endswith("LOD0")}
    for o in bpy.data.objects:
        if o.type == "MESH" and o not in keep:
            o.hide_render = True
    cam = bpy.context.scene.camera
    mid = at.translation
    cam.location = mid + Vector((0.06, -0.27, 0.30))
    cam.data.lens = 62
    for o in bpy.data.objects:
        if o.type == "LIGHT":
            o.location = o.location + mid

    def shot(name, g, look):
        cam.rotation_euler = (look - cam.location).to_track_quat("-Z", "Y").to_euler()
        for r in ports:
            r.matrix_world = at
            for c in r.children:
                c.hide_render = r is not ports[g - 1]
        bpy.context.scene.render.filepath = path.replace(".png", f"_{name}.png")
        bpy.ops.render.render(write_still=True)
    for g in (1, 2, 3, 4):
        shot(str(g), g, mid)
    v = vials[2]
    v.rotation_mode = "XYZ"
    lift = max(c.data.vertices[i].co.z for c in v.children for i in range(len(c.data.vertices))) / 2
    seat = Matrix.Translation((0, 0, PORT_LIP + VIAL_CAP[2])) @ Matrix(((0, 0, 1, 0), (0, 1, 0, 0), (-1, 0, 0, 0), (0, 0, 0, 1)))
    v.matrix_world = at @ seat @ Matrix.Translation((0, 0, -lift))
    for c in v.children:
        c.hide_render = False
    cam.location = mid + Vector((0.10, -0.42, 0.24))
    shot("vial", 3, mid + out * 0.035)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    L.reset()
    only = "--only-ports" in argv
    vials = [] if only else [vial(g) for g in (1, 2, 3, 4)]
    ports = [port(g) for g in (1, 2, 3, 4)]
    for r in vials + ports:
        painted(r)
    for r in vials + ports:
        L.export_glb(r, os.path.join(OUT, r.name.lower() + ".glb"))
    items = [port_item(t) for t in ports]
    for i in items:
        L.export_glb(i, os.path.join(OUT, i.name.lower() + ".glb"))
    if only:  # the vials as they are
        for n in ROMAN:
            got = imported(os.path.join(OUT, f"vial_{n.lower()}.glb"))
            vials.append(next(o for o in got if o.parent is None))
    else:
        L.save_blend(os.path.join(L.SRC_BLENDS, "shield", "shield_fuel.blend"))
    if "--sheet" in argv:
        sheet(vials, items, os.path.abspath(argv[argv.index("--sheet") + 1]))
    if "--arm" in argv:
        on_arm(os.path.abspath(argv[argv.index("--arm") + 1]),
               os.path.join(L.ROOT, "game", "assets", "characters", "a1", "a1.glb"), ports, vials)


if __name__ == "__main__":
    main()
