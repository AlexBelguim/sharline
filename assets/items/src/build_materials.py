"""The ship materials (design/systems/SHIP_WORKSHOP.md): what raids bring home for the ship's workshop.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_materials.py

Each has its own shape and colour, so it reads from across a room:
- SCRAP (1 x 1): a small heap of bent plate, a pipe stub, a gear and a cable end.
- MACHINE PART (2 x 1): a drive unit: a finned motor, a gearbox and a toothed wheel on its shaft.
- CONTROL CORE (2 x 2): a square computer block with cooling fins and a lit hexagonal processor on its face.
- BEAM COIL (3 x 2): three copper windings on a glowing tube between two yokes, on a carrying frame.
The long side lies along Y (the icon camera looks from -X). Writes game/assets/models/items/materials/<id>.glb and
assets/items/materials/materials.blend.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402


def gear(n, r, h, teeth, loc, rot, swatch):
    """A toothed wheel: a disc with blocks round its rim (axis Z before `rot`)."""
    pts = []
    for i in range(teeth):
        a = 2 * math.pi * i / teeth
        s = 2 * math.pi / teeth
        for k, rr in ((0.0, r * 0.82), (0.18, r), (0.50, r), (0.68, r * 0.82)):
            pts.append((rr * math.cos(a + k * s), rr * math.sin(a + k * s)))
    return L.prism(n, pts, h, loc=loc, rot=rot, swatch=swatch)


def scrap():
    n = "MAT_scrap"
    parts = [
        L.box(n + "_plate_a", (0.10, 0.13, 0.006), loc=(0.005, 0.0, 0.012), rot=(4, -8, 12), swatch="steel", bev=0.001),
        L.box(n + "_plate_b", (0.085, 0.07, 0.006), loc=(0.015, 0.035, 0.040), rot=(28, -34, 30), swatch="orange",
              bev=0.001),
        L.box(n + "_plate_c", (0.06, 0.085, 0.005), loc=(0.010, -0.040, 0.034), rot=(-24, -30, -18), swatch="slate",
              bev=0.001),
        L.cyl(n + "_pipe", 0.013, 0.11, loc=(-0.028, 0.012, 0.034), rot=(78, 0, 24), verts=14, swatch="copper"),
        L.cyl(n + "_pipe_collar", 0.018, 0.016, loc=(-0.041, 0.036, 0.040), rot=(78, 0, 24), verts=14, swatch="brass"),
        gear(n + "_gear", 0.034, 0.012, 10, (-0.030, -0.036, 0.040), (10, -62, 0), "gunmetal"),
        L.cyl(n + "_gear_hub", 0.012, 0.020, loc=(-0.030, -0.036, 0.040), rot=(10, -62, 0), verts=12, swatch="amber"),
        L.torus(n + "_cable", 0.026, 0.005, loc=(0.020, 0.0, 0.060), rot=(24, 30, 0), major=20, minor=6, swatch="red"),
        L.box(n + "_bolt", (0.014, 0.014, 0.014), loc=(-0.052, 0.004, 0.010), rot=(0, 0, 25), swatch="chrome"),
    ]
    return L.finish(n, parts)


def machine_part():
    n = "MAT_machine_part"
    z = 0.052
    parts = [
        # the motor: a barrel along Y with cooling fins and an end cap
        L.cyl(n + "_motor", 0.040, 0.095, loc=(0, 0.045, z), rot=(90, 0, 0), verts=24, swatch="teal", bev=0.002),
        L.cyl(n + "_cap", 0.034, 0.012, loc=(0, 0.098, z), rot=(90, 0, 0), verts=24, swatch="graphite", bev=0.002),
        # the gearbox
        L.box(n + "_box", (0.082, 0.045, 0.086), loc=(0, -0.022, z), swatch="gunmetal", bev=0.006, seg=2),
        L.box(n + "_plate", (0.004, 0.030, 0.030), loc=(-0.042, -0.022, z + 0.012), swatch="amber", bev=0.001),
        # the shaft and its wheel
        L.cyl(n + "_shaft", 0.010, 0.060, loc=(0, -0.070, z), rot=(90, 0, 0), verts=14, swatch="chrome"),
        gear(n + "_wheel", 0.046, 0.016, 14, (0, -0.072, z), (90, 0, 0), "brass"),
        L.cyl(n + "_hub", 0.017, 0.026, loc=(0, -0.074, z), rot=(90, 0, 0), verts=14, swatch="graphite"),
        # feet
        L.box(n + "_foot_a", (0.090, 0.020, 0.012), loc=(0, 0.075, 0.006), swatch="slate", bev=0.002),
        L.box(n + "_foot_b", (0.090, 0.024, 0.012), loc=(0, -0.022, 0.006), swatch="slate", bev=0.002),
        L.box(n + "_post", (0.050, 0.014, 0.016), loc=(0, 0.075, 0.016), swatch="slate"),
        L.box(n + "_terminal", (0.026, 0.034, 0.016), loc=(0, 0.050, z + 0.043), swatch="graphite", bev=0.002),
        L.cyl(n + "_plug", 0.006, 0.016, loc=(-0.004, 0.050, z + 0.056), verts=10, swatch="red"),
    ]
    for i in range(5):
        parts.append(L.cyl(f"{n}_fin_{i}", 0.045, 0.004, loc=(0, 0.014 + i * 0.016, z), rot=(90, 0, 0), verts=24,
                           swatch="teal_deep"))
    return L.finish(n, parts)


def control_core():
    n = "MAT_control_core"
    s, z = 0.19, 0.105
    parts = [
        L.box(n + "_body", (0.10, s, s), loc=(0, 0, z), swatch="graphite", bev=0.010, seg=2),
        L.box(n + "_face", (0.012, s * 0.78, s * 0.78), loc=(-0.050, 0, z), swatch="slate", bev=0.004),
        # the processor: a hexagon in a gold bezel, lit
        L.prism(n + "_bezel", L.hexagon(0.052, 0), 0.012, axis="X", loc=(-0.060, 0, z), swatch="brass", bev=0.002),
        L.prism(n + "_chip", L.hexagon(0.040, 0), 0.010, axis="X", loc=(-0.066, 0, z), swatch="ice_glow", bev=0.002),
        L.prism(n + "_die", L.hexagon(0.017, 0), 0.008, axis="X", loc=(-0.071, 0, z), swatch="white_glow"),
        L.box(n + "_handle", (0.018, 0.090, 0.012), loc=(0, 0, z + s / 2 + 0.024), swatch="amber", bev=0.003),
        L.box(n + "_handle_a", (0.014, 0.012, 0.026), loc=(0, 0.040, z + s / 2 + 0.010), swatch="amber", bev=0.002),
        L.box(n + "_handle_b", (0.014, 0.012, 0.026), loc=(0, -0.040, z + s / 2 + 0.010), swatch="amber", bev=0.002),
    ]
    # gold traces from the chip to the corners, and a stud at the end of each
    for i, (sy, sz) in enumerate(((1, 1), (1, -1), (-1, 1), (-1, -1))):
        parts.append(L.box(f"{n}_trace_{i}", (0.004, 0.030, 0.005), loc=(-0.057, sy * 0.054, z + sz * 0.056),
                           rot=(sy * sz * 45, 0, 0), swatch="brass"))
        parts.append(L.box(f"{n}_corner_{i}", (0.108, 0.030, 0.030), loc=(0, sy * 0.083, z + sz * 0.083),
                           swatch="gunmetal", bev=0.004))
    # cooling fins at the back
    for i in range(7):
        parts.append(L.box(f"{n}_fin_{i}", (0.030, 0.006, s * 0.80), loc=(0.062, -0.066 + i * 0.022, z),
                           swatch="steel"))
    return L.finish(n, parts)


def beam_coil():
    n = "MAT_beam_coil"
    z = 0.115
    parts = [
        # the tube the beam runs in
        L.cyl(n + "_tube", 0.026, 0.33, loc=(0, 0, z), rot=(90, 0, 0), verts=20, swatch="core_glow"),
        # the carrying frame
        L.box(n + "_rail_a", (0.022, 0.32, 0.020), loc=(0.055, 0, 0.014), swatch="graphite", bev=0.003),
        L.box(n + "_rail_b", (0.022, 0.32, 0.020), loc=(-0.055, 0, 0.014), swatch="graphite", bev=0.003),
        L.box(n + "_bar", (0.016, 0.31, 0.014), loc=(0, 0, z + 0.098), swatch="amber", bev=0.003),
    ]
    for i, y in enumerate((-0.148, 0.148)):
        parts.append(L.prism(f"{n}_yoke_{i}", L.hexagon(0.100, 0), 0.026, axis="Y", loc=(0, y, z), swatch="bone",
                             bev=0.004))
        parts.append(L.cyl(f"{n}_nozzle_{i}", 0.044, 0.044, loc=(0, y * 1.08, z), rot=(90, 0, 0), verts=20,
                           swatch="gunmetal", bev=0.003))
        parts.append(L.box(f"{n}_foot_{i}", (0.135, 0.030, 0.030), loc=(0, y, 0.022), swatch="graphite", bev=0.004))
    for i, y in enumerate((-0.088, 0.0, 0.088)):
        # a winding: five turns of copper on a dark spool
        parts.append(L.cyl(f"{n}_spool_{i}", 0.060, 0.062, loc=(0, y, z), rot=(90, 0, 0), verts=24, swatch="rubber"))
        for k in range(5):
            parts.append(L.torus(f"{n}_turn_{i}_{k}", 0.066, 0.0068, loc=(0, y + (k - 2) * 0.0125, z), rot=(90, 0, 0),
                                 major=28, minor=8, swatch="copper"))
        parts.append(L.box(f"{n}_clamp_{i}", (0.020, 0.030, 0.030), loc=(0, y, z + 0.080), swatch="graphite",
                           bev=0.003))
    return L.finish(n, parts)


def main():
    L.reset()
    for build, name in ((scrap, "scrap"), (machine_part, "machine_part"), (control_core, "control_core"),
                        (beam_coil, "beam_coil")):
        root, _m = build()
        L.export_glb(root, os.path.join(L.GAME_MODELS, "materials", name + ".glb"))
        col = L.collection(name)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
    L.save_blend(os.path.join(L.SRC_BLENDS, "materials", "materials.blend"))


if __name__ == "__main__":
    main()
