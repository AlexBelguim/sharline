"""Sample loot items for the item-square drawing (not game assets yet). Built like assets/items/src/build_materials.py.

  blender -b --factory-startup -P art/mocks/loot_tiers/build_samples.py -- <out dir for GLBs and jobs.json>

The long side lies along Y; the icon camera looks from -X.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.normpath(os.path.join(HERE, "../../../assets/items/src"))
sys.path.insert(0, SRC)
import items_lib as L  # noqa: E402
from build_materials import gear  # noqa: E402

OUT = sys.argv[sys.argv.index("--") + 1]
Y = (90, 0, 0)   # a cylinder along Y
X = (0, 90, 0)   # a cylinder along X, its face to the camera


def copper_wire():
    n = "S_copper_wire"
    p = [L.cyl(n + "_core", 0.030, 0.076, loc=(0, 0, 0.055), rot=Y, verts=24, swatch="rubber")]
    for s in (-1, 1):
        p.append(L.cyl(f"{n}_rim{s}", 0.055, 0.008, loc=(0, s * 0.042, 0.055), rot=Y, verts=28, swatch="blue", bev=0.002))
        p.append(L.cyl(f"{n}_hub{s}", 0.018, 0.012, loc=(0, s * 0.045, 0.055), rot=Y, verts=16, swatch="white_paint"))
    for k in range(9):
        p.append(L.torus(f"{n}_t{k}", 0.041, 0.0046, loc=(0, -0.0335 + k * 0.0084, 0.055), rot=Y, major=30, minor=8, swatch="copper"))
    p.append(L.cyl(n + "_tail", 0.0045, 0.06, loc=(-0.042, 0.022, 0.030), rot=(12, 0, 0), verts=10, swatch="copper"))
    return L.finish(n, p)


def servo():
    n = "S_servo"
    z = 0.05
    p = [
        L.box(n + "_body", (0.055, 0.105, 0.072), loc=(0, 0.02, z), swatch="orange", bev=0.005, seg=2),
        L.box(n + "_belt", (0.058, 0.108, 0.014), loc=(0, 0.02, z - 0.008), swatch="graphite", bev=0.002),
        L.box(n + "_lid", (0.050, 0.098, 0.010), loc=(0, 0.02, z + 0.040), swatch="graphite", bev=0.003),
        L.box(n + "_ear_a", (0.050, 0.028, 0.008), loc=(0, 0.084, z + 0.020), swatch="gunmetal", bev=0.002),
        L.box(n + "_ear_b", (0.050, 0.028, 0.008), loc=(0, -0.044, z + 0.020), swatch="gunmetal", bev=0.002),
        L.cyl(n + "_out", 0.024, 0.018, loc=(0, -0.008, z + 0.052), verts=24, swatch="brass", bev=0.002),
        L.box(n + "_arm", (0.022, 0.125, 0.010), loc=(0, -0.050, z + 0.064), swatch="ivory", bev=0.004, seg=2),
        L.cyl(n + "_arm_end", 0.018, 0.012, loc=(0, -0.112, z + 0.064), verts=20, swatch="ivory", bev=0.002),
        L.cyl(n + "_pin", 0.007, 0.034, loc=(0, -0.112, z + 0.070), verts=12, swatch="chrome"),
        L.cyl(n + "_screw", 0.009, 0.010, loc=(0, -0.008, z + 0.072), verts=12, swatch="chrome"),
        L.box(n + "_tag", (0.003, 0.040, 0.020), loc=(-0.029, 0.035, z + 0.020), swatch="white_paint"),
        L.box(n + "_led", (0.004, 0.010, 0.006), loc=(-0.029, -0.012, z + 0.020), swatch="teal_glow"),
    ]
    for i, c in enumerate(("red", "yellow", "graphite")):
        p.append(L.cyl(f"{n}_w{i}", 0.004, 0.05, loc=(-0.010 + i * 0.010, 0.095, z - 0.018), rot=(68, 0, 0), verts=8, swatch=c))
    return L.finish(n, p)


def brushless_motor():
    n = "S_brushless_motor"
    z = 0.062
    p = [
        L.cyl(n + "_can", 0.058, 0.072, loc=(0, 0.012, z), rot=Y, verts=36, swatch="graphite", bev=0.004, seg=2),
        L.cyl(n + "_ring", 0.0595, 0.012, loc=(0, 0.036, z), rot=Y, verts=36, swatch="magenta"),
        L.cyl(n + "_stator", 0.050, 0.030, loc=(0, -0.038, z), rot=Y, verts=30, swatch="gunmetal"),
        L.cyl(n + "_front", 0.054, 0.010, loc=(0, -0.058, z), rot=Y, verts=36, swatch="steel", bev=0.002),
        L.cyl(n + "_nose", 0.022, 0.020, loc=(0, -0.070, z), rot=Y, verts=24, swatch="magenta", bev=0.003),
        L.cyl(n + "_shaft", 0.010, 0.060, loc=(0, -0.100, z), rot=Y, verts=18, swatch="chrome", bev=0.001),
        L.cyl(n + "_back", 0.036, 0.014, loc=(0, 0.054, z), rot=Y, verts=30, swatch="steel", bev=0.003),
    ]
    for i in range(12):
        a = 2 * math.pi * i / 12
        p.append(L.box(f"{n}_coil{i}", (0.014, 0.026, 0.012), loc=(0.050 * math.cos(a), -0.038, z + 0.050 * math.sin(a)),
                       rot=(0, -math.degrees(a), 0), swatch="copper", bev=0.003))
    for i, c in enumerate(("red", "yellow", "blue")):
        p.append(L.cyl(f"{n}_lead{i}", 0.005, 0.055, loc=(-0.024 + i * 0.013, 0.082, z - 0.030), rot=(72, 0, 0), verts=10, swatch=c))
    return L.finish(n, p)


def circuit_board():
    n = "S_circuit_board"
    z = 0.058
    p = [L.box(n + "_pcb", (0.006, 0.105, 0.105), loc=(0, 0, z), swatch="teal_deep", bev=0.002),
         L.box(n + "_chip", (0.010, 0.036, 0.036), loc=(-0.007, 0.006, z + 0.008), swatch="graphite", bev=0.002),
         L.box(n + "_die", (0.003, 0.018, 0.018), loc=(-0.013, 0.006, z + 0.008), swatch="steel"),
         L.box(n + "_ram", (0.008, 0.012, 0.040), loc=(-0.006, -0.034, z + 0.012), swatch="slate", bev=0.001),
         L.box(n + "_plug", (0.016, 0.030, 0.014), loc=(-0.009, 0.030, z + 0.043), swatch="ivory", bev=0.002)]
    for i in range(9):
        p.append(L.box(f"{n}_pin{i}", (0.008, 0.006, 0.014), loc=(0, -0.040 + i * 0.010, z - 0.050), swatch="brass"))
    for i, (y, h) in enumerate(((-0.030, 0.018), (-0.014, 0.018), (0.040, 0.022))):
        p.append(L.cyl(f"{n}_cap{i}", 0.0065, h, loc=(-0.010, y, z - 0.028), rot=X, verts=14, swatch="amber"))
    for i in range(4):
        p.append(L.box(f"{n}_tr{i}", (0.0015, 0.044, 0.002), loc=(-0.0036, 0.010, z - 0.014 - i * 0.004), swatch="brass"))
    return L.finish(n, p)


def data_drive():
    n = "S_data_drive"
    z = 0.05
    p = [L.box(n + "_case", (0.024, 0.075, 0.10), loc=(0, 0, z), rot=(0, 0, 0), swatch="ice", bev=0.006, seg=2),
         L.box(n + "_label", (0.003, 0.056, 0.038), loc=(-0.0125, 0, z + 0.022), swatch="white_paint", bev=0.001),
         L.box(n + "_bar", (0.004, 0.040, 0.006), loc=(-0.0135, 0.004, z + 0.028), swatch="navy"),
         L.box(n + "_bar2", (0.004, 0.026, 0.005), loc=(-0.0135, 0.011, z + 0.016), swatch="navy"),
         L.box(n + "_win", (0.003, 0.050, 0.020), loc=(-0.0125, 0, z - 0.022), swatch="dark_glass"),
         L.box(n + "_led", (0.004, 0.010, 0.006), loc=(-0.0135, -0.016, z - 0.022), swatch="teal_glow"),
         L.box(n + "_port", (0.014, 0.044, 0.012), loc=(0, 0, z - 0.052), swatch="brass", bev=0.001)]
    return L.finish(n, p)


def nav_unit():
    n = "S_nav_unit"
    z = 0.10
    p = [L.box(n + "_box", (0.10, 0.18, 0.12), loc=(0, 0, z - 0.03), swatch="bone", bev=0.010, seg=2),
         L.box(n + "_belt", (0.104, 0.184, 0.018), loc=(0, 0, z - 0.072), swatch="graphite", bev=0.003),
         L.cyl(n + "_bez", 0.046, 0.014, loc=(-0.052, 0.034, z - 0.022), rot=X, verts=36, swatch="gunmetal", bev=0.003),
         L.cyl(n + "_dial", 0.038, 0.008, loc=(-0.060, 0.034, z - 0.022), rot=X, verts=36, swatch="ice_glow"),
         L.box(n + "_needle", (0.004, 0.006, 0.056), loc=(-0.065, 0.034, z - 0.022), rot=(-32, 0, 0), swatch="white_glow"),
         L.box(n + "_scr", (0.006, 0.050, 0.030), loc=(-0.051, -0.050, z - 0.006), swatch="dark_glass", bev=0.002),
         L.box(n + "_l1", (0.004, 0.034, 0.004), loc=(-0.0555, -0.050, z + 0.000), swatch="amber_glow"),
         L.box(n + "_l2", (0.004, 0.022, 0.004), loc=(-0.0555, -0.044, z - 0.010), swatch="amber_glow"),
         L.cyl(n + "_dome", 0.040, 0.030, loc=(0, 0, z + 0.045), verts=32, swatch="graphite", bev=0.008, seg=3),
         L.cyl(n + "_mast", 0.006, 0.06, loc=(0.02, -0.070, z + 0.055), verts=12, swatch="steel"),
         L.cyl(n + "_tip", 0.010, 0.012, loc=(0.02, -0.070, z + 0.088), verts=14, swatch="orange")]
    for i in range(3):
        p.append(L.cyl(f"{n}_k{i}", 0.007, 0.010, loc=(-0.054, -0.068 + i * 0.018, z - 0.042), rot=X, verts=14, swatch="amber"))
    return L.finish(n, p)


def winch_core():
    n = "S_winch_core"
    z = 0.15
    p = [L.cyl(n + "_glow", 0.072, 0.20, loc=(0, 0, z), rot=Y, verts=36, swatch="amber_glow"),
         L.cyl(n + "_heart", 0.050, 0.205, loc=(0, 0, z), rot=Y, verts=30, swatch="fire_glow"),
         L.cyl(n + "_drum", 0.030, 0.30, loc=(0, 0, z), rot=Y, verts=24, swatch="gunmetal"),
         L.box(n + "_base", (0.20, 0.27, 0.024), loc=(0, 0, 0.020), swatch="graphite", bev=0.004)]
    for s in (-1, 1):
        p.append(L.cyl(f"{n}_cap{s}", 0.112, 0.030, loc=(0, s * 0.115, z), rot=Y, verts=36, swatch="yellow", bev=0.006, seg=2))
        p.append(L.cyl(f"{n}_plate{s}", 0.080, 0.010, loc=(0, s * 0.134, z), rot=Y, verts=36, swatch="graphite", bev=0.002))
        p.append(L.box(f"{n}_foot{s}", (0.12, 0.030, 0.09), loc=(0, s * 0.115, 0.055), swatch="yellow", bev=0.004))
        for i in range(8):
            a = 2 * math.pi * i / 8
            p.append(L.cyl(f"{n}_b{s}{i}", 0.008, 0.012, loc=(0.096 * math.cos(a), s * 0.133, z + 0.096 * math.sin(a)), rot=Y, verts=10, swatch="chrome"))
    for i in range(8):   # the cage it sits in
        a = 2 * math.pi * (i + 0.5) / 8
        p.append(L.box(f"{n}_bar{i}", (0.014, 0.21, 0.014), loc=(0.094 * math.cos(a), 0, z + 0.094 * math.sin(a)),
                       rot=(0, -math.degrees(a), 0), swatch="graphite", bev=0.003))
    p.append(L.torus(n + "_hoop", 0.094, 0.009, loc=(0, 0, z), rot=Y, major=36, minor=8, swatch="graphite"))
    return L.finish(n, p)


ITEMS = [(copper_wire, 1, 1), (servo, 2, 1), (brushless_motor, 2, 1), (circuit_board, 1, 1), (data_drive, 1, 1),
         (nav_unit, 2, 2), (winch_core, 3, 3)]
jobs = []
L.reset()
for f, w, h in ITEMS:
    root, _ = f()
    glb = os.path.join(OUT, f.__name__ + ".glb").replace("\\", "/")
    L.export_glb(root, glb)
    jobs.append({"id": f.__name__, "mode": "icon", "model": glb, "out": os.path.join(OUT, "raw_" + f.__name__ + ".png"),
                 "w": w * 512, "h": h * 512, "final_w": w * 128, "final_h": h * 128,
                 "final": os.path.join(HERE, "icons", f.__name__ + ".png")})
json.dump({"jobs": jobs}, open(os.path.join(OUT, "jobs.json"), "w"))
