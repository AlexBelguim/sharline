"""HORIZON, the high-tier pistol: the shape. build_horizon.py runs this file and bakes it.

After the drawing Alex picked (art/briefs/scifi_guns/horizon.jpg, 2026-12-23): white shells over a dark frame, a big ring at
the front, and a black orb that hovers in it. The orb is the ammo: the ring's front half is two gates that swing open and a
new orb floats in (art/briefs/scifi_guns/orb_reload.jpg). The orb is a file of its own; its glow is the game's.

The outline is measured off the drawing: q() turns its pixels into metres. Axes: front -Y, Z up, origin = the grip hand.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
import r5rework as W  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

OUT = HERE
GAME_SUB = "horizon"
SCALE, OX, OY = 0.000397, 365, 480           # metres a pixel, and the grip hand's pixel
RC = (832, 372)                              # the ring's centre
R_IN, R_LINER = 164, 187                     # the opening, and where the white shell starts
ORB_R = 0.0190
TRIGGER_PULL = 11.0

FLAT = {"shell": ("Shell", (0.60, 0.59, 0.57)), "frame": ("Frame", (0.034, 0.035, 0.039)),
        "dark": ("Dark", (0.012, 0.012, 0.014)), "grip": ("DarkStipple", (0.034, 0.036, 0.042)),
        "steel": ("Gunmetal", (0.10, 0.105, 0.11)), "orb": ("Orb", (0.004, 0.004, 0.005))}


class Mats:
    def __init__(self):
        self.m, self.reps = {}, {}

    def __call__(self, key):
        if key not in self.m:
            surf, col = FLAT[key]
            self.m[key] = L.gl_material(f"M_HORIZON_{surf}", col, rough=0.5, metal=0.0)
        return self.m[key]


bc.reset_scene()
BASE, ORBC = bc.collection("HORIZON_Base"), bc.collection("HORIZON_orb")
M = Mats()


def q(px, py):
    return (-(px - OX) * SCALE, -(py - OY) * SCALE)


def qs(pts):
    return [q(*p) for p in pts]


def arc(r, a0, a1, n=28, c=RC):
    """Pixels on a circle; 0 = toward the front, 90 = up."""
    return [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
             c[1] - r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]


def solid(name, pts, hw, mat, col=BASE, bevel=0.0030, segs=3, cuts=(), angle=30, x0=None):
    o = R.P(name, qs(pts), -hw if x0 is None else x0, hw, M(mat), col)
    if cuts:
        L.boolean(o, list(cuts))
    R.finish(o, bevel=bevel, segs=segs, angle=angle, smooth_angle=40)
    return o


def slot(px0, py0, px1, py1, h, face, depth=0.003, mat="dark"):
    """A rounded slot between two points (pixels), h pixels tall, cut into both side faces."""
    a = math.atan2(py1 - py0, px1 - px0)
    pts = []
    for (x, y), base in (((px1, py1), -90), ((px0, py0), 90)):
        for k in range(7):
            t = a + math.radians(base + 30 * k)
            pts.append((x + h / 2 * math.cos(t), y + h / 2 * math.sin(t)))
    return [R.P("_slot", qs(pts), *((face - depth, 0.09) if sx > 0 else (-0.09, -face + depth)), M(mat)) for sx in (1, -1)]


def screws(face, spots, r=0.0027, h=0.0010):
    return [W.screw(M("steel"), face, *q(*p), sx, r, h) for sx in (1, -1) for p in spots]


SHELL_X, SIDE_X, FRAME_X, RING_X = 0.0215, 0.0200, 0.0145, 0.0170
OUT_TOP = [(1092, 372), (1093, 246), (1097, 236), (1094, 192), (1070, 178), (1000, 146), (930, 126), (880, 117), (835, 114)]
OUT_LOW = [(835, 629), (880, 627), (930, 617), (985, 592), (1030, 566), (1058, 543), (1091, 480), (1092, 372)]


# ================================================================================================= the frame
def frame():
    side = [(262, 262), (285, 226), (300, 214), (640, 214), (700, 240), (700, 500), (640, 500), (604, 506), (556, 640),
            (566, 676), (545, 704), (500, 706), (385, 690), (338, 668), (330, 600), (400, 480), (380, 385), (310, 372), (268, 340)]
    f = R.P("HORIZON_Frame", L.round_poly(qs(side), 0.0022, 2), -FRAME_X, FRAME_X, M("frame"), BASE)
    trig = [(436, 399), (478, 393), (546, 394), (560, 412), (559, 455), (541, 473), (478, 470), (440, 466)]
    low = [(446, 489), (558, 487), (571, 498), (512, 652), (482, 667), (424, 662), (385, 640), (390, 600)]
    ring = R.P("_ring", qs(arc(R_LINER - 4, 0, 357, 119)), -0.09, 0.09, M("frame"))
    cuts = [R.P("_t", L.round_poly(qs(trig), 0.0030, 3), -0.09, 0.09, M("frame")),
            R.P("_l", L.round_poly(qs(low), 0.0050, 3), -0.09, 0.09, M("frame")), ring]
    cuts += slot(312, 321, 392, 321, 20, FRAME_X, 0.0035) + slot(544, 366, 598, 366, 12, FRAME_X, 0.0025)
    cuts += slot(288, 303, 288, 330, 12, FRAME_X, 0.0025)
    L.boolean(f, cuts)
    R.finish(f, bevel=0.0024, segs=2, angle=30, smooth_angle=40)
    W.add(f, screws(FRAME_X, [(503, 681)], 0.0026))
    # the round cap at the back: three steps, on the shot's line
    cy, cz = q(300, 302)
    prof = [(0, -0.004), (0.0225, -0.004), (0.0225, 0.0110), (0.0205, 0.0140), (0.0175, 0.0140), (0.0175, 0.0180), (0.0160, 0.0195),
            (0.0128, 0.0195), (0.0128, 0.0235), (0.0112, 0.0250), (0, 0.0250)]
    cap = R.lathe("HORIZON_Cap", prof, cy, 1, cz=cz, steps=40, mat=M("frame"), col=BASE)
    R.finish(cap, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
    return [f, cap]


def liner(name, a0, a1):
    """The ring's dark inner band, with a groove round its middle that the orb's field runs in."""
    pts = arc(R_IN, a0, a1, 40) + arc(R_LINER + 5, a1, a0, 40)
    b = R.P(name, qs(pts), -RING_X, RING_X, M("frame"), BASE)
    g = R.P("_g", qs(arc(R_IN - 20, a0 - 8, a1 + 8, 44) + arc(R_IN + 8, a1 + 8, a0 - 8, 44)), -0.0042, 0.0042, M("dark"))
    L.boolean(b, g)
    R.finish(b, bevel=0.0016, segs=2, angle=40, smooth_angle=40)
    return b


# ================================================================================================= the white shells
def shells():
    out = []
    a_back = 149
    top = [(836, 114), (700, 115), (606, 117), (566, 128), (520, 162), (452, 224), (606, 226), (632, 244), (661, 265)]
    top += arc(R_LINER, a_back, 90.6, 26)
    s = solid("HORIZON_ShellTop", top, SHELL_X, "shell", cuts=slot(590, 160, 660, 160, 17, SHELL_X, 0.0035))
    out.append(s)
    side = [(302, 229), (598, 229), (634, 250), (661, 271), (640, 336), (630, 346), (452, 345), (438, 334), (412, 300), (392, 291),
            (304, 290), (299, 280)]
    s = solid("HORIZON_ShellSide", side, SIDE_X, "shell", bevel=0.0026,
              cuts=slot(632, 268, 642, 275, 9, SIDE_X, 0.002) + slot(458, 335, 478, 335, 7, SIDE_X, 0.002))
    W.add(s, screws(SIDE_X, [(320, 264), (619, 323)], 0.0031) + screws(SIDE_X, [(561, 331)], 0.0015, 0.0006))
    out.append(s)
    low = arc(R_LINER, 270.6, 222, 24) + [(646, 499), (672, 538), (700, 578), (709, 600), (712, 626), (780, 629), (834, 629)]
    s = solid("HORIZON_ShellLow", low, SHELL_X, "shell")
    out.append(s)
    toe = [(642, 502), (604, 507), (592, 526), (542, 632), (576, 682), (612, 682), (646, 653), (690, 640), (708, 627), (706, 602),
           (697, 580), (668, 538)]
    s = solid("HORIZON_ShellToe", toe, SHELL_X + 0.0008, "shell", bevel=0.0036,
              cuts=slot(556, 633, 566, 649, 7, SHELL_X, 0.002))
    W.add(s, screws(SHELL_X + 0.0008, [(608, 535)], 0.0031))
    out.append(s)
    # the hood behind the ring: a dark back plate and a white cover, low enough to aim over
    back = [(258, 86), (272, 76), (290, 78), (302, 190), (320, 206), (456, 206), (500, 165), (508, 172), (448, 220), (300, 220),
            (284, 208)]
    out.append(solid("HORIZON_HoodBack", back, 0.0135, "frame", bevel=0.0018, segs=2))
    hood = [(274, 72), (286, 67), (318, 68), (332, 78), (346, 100), (362, 146), (380, 158), (400, 160), (500, 161), (452, 205),
            (318, 205), (298, 190), (288, 150)]
    s = solid("HORIZON_Hood", hood, 0.0160, "shell")
    W.add(s, screws(0.0160, [(315, 188)], 0.0028))
    out.append(s)
    return out


def gate(name, outer, a0, a1, cuts, pads, pivot):
    """Half of the ring's front: it swings open round `pivot` to let the orb in."""
    g = solid(name, outer + arc(R_LINER, a0, a1, 30), SHELL_X, "shell", cuts=cuts)
    kids = [liner(name + "_Liner", *sorted((a0, a1)))]
    kids += [solid(f"{name}_Pad{i}", p, 0.0120, "frame", bevel=0.0014, segs=2) for i, p in enumerate(pads)]
    y, z = q(*pivot)
    for o in [g] + kids:
        L.set_origin(o, (0, y, z))
    for k in kids:
        R.parent(k, g)
    return g, kids


def gates():
    top_pads = [[(1008, 153), (1020, 144), (1052, 152), (1068, 168), (1070, 184), (1040, 172)],
                [(1086, 248), (1097, 256), (1097, 356), (1086, 366)]]
    low_pads = [[(980, 588), (990, 600), (1012, 596), (1064, 548), (1062, 528), (1040, 550)],
                [(1086, 378), (1097, 386), (1097, 436), (1084, 446)]]
    a = gate("HORIZON_GateTop", OUT_TOP, 89.4, 0.6, slot(1036, 194, 1062, 205, 10, SHELL_X, 0.0025), top_pads, (838, 150))
    b = gate("HORIZON_GateLow", OUT_LOW, -0.6, -89.4, [], low_pads, (838, 594))
    a[0]["open_deg"], b[0]["open_deg"] = 55.0, -55.0
    return [a[0], b[0]], a[1] + b[1]


# ================================================================================================= grip, trigger
def grip():
    out = []
    core = [(322, 380), (418, 380), (434, 420), (434, 486), (404, 560), (384, 620), (388, 662), (340, 668), (262, 624), (276, 560),
            (330, 460), (334, 425)]
    core = L.round_poly(qs(core), 0.0030, 2)
    g = R.two_view("HORIZON_Grip", core, R.crect(0.0158, -0.2, 0.2), M("grip"), BASE)
    R.finish(g, bevel=0.0052, segs=3, angle=30, smooth_angle=45)
    out.append(g)
    cover = [(311, 376), (388, 379), (408, 391), (419, 408), (416, 452), (372, 492), (346, 540), (326, 592), (350, 648), (338, 660),
             (246, 614), (250, 590), (282, 530), (324, 452), (331, 424), (326, 402)]
    c = solid("HORIZON_GripShell", cover, 0.0176, "shell", bevel=0.0042)
    W.add(c, screws(0.0176, [(269, 602)], 0.0029))
    out.append(c)
    foot = [(240, 615), (250, 612), (352, 660), (368, 676), (352, 692), (330, 688), (246, 640), (238, 628)]
    out.append(solid("HORIZON_GripFoot", foot, 0.0186, "frame", bevel=0.0022, segs=2))
    t = [(446, 398), (490, 393), (484, 412), (482, 436), (490, 464), (478, 467), (446, 462), (442, 440)]
    t = solid("HORIZON_Trigger", t, 0.0052, "steel", bevel=0.0016, segs=2,
              cuts=slot(450, 430, 474, 430, 5, 0.0052, 0.001))
    y, z = q(452, 398)
    L.set_origin(t, (0, y, z))
    t["pull_deg"] = TRIGGER_PULL
    out.append(t)
    return out


def orb():
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=28, radius=ORB_R, location=(0, *q(*RC)))
    o = bpy.context.object
    o.name = o.data.name = "HORIZON_orb"
    o.data.materials.append(M("orb"))
    R.to_col(o, ORBC)
    R.finish(o, bevel=0, smooth_angle=180)
    L.set_origin(o, (0, *q(*RC)))
    return o


def main():
    root = L.empty("HORIZON_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = frame() + [liner("HORIZON_Liner", 89.4 + 1.2, 269.4)] + shells() + grip()
    swing, kids = gates()
    pads = [solid("HORIZON_TopPad", [(578, 122), (594, 112), (640, 111), (670, 113), (676, 122), (640, 130), (600, 130)], 0.0120, "frame",
                  bevel=0.0012, segs=2)]
    for o in base + swing + pads:
        R.to_col(o, BASE)
        R.parent(o, root)
    for k in kids:
        R.to_col(k, BASE)
    base += swing + pads + kids
    y, z = q(*RC)
    front, top = q(1097, 372)[0], q(640, 111)[1]
    sockets = {"HORIZON_SOCKET_Optic": (0.0, q(640, 0)[0], top), "HORIZON_SOCKET_Mag": (0.0, y, z),
               "HORIZON_SOCKET_Muzzle": (0.0, front - 0.004, z), "HORIZON_SOCKET_LeftHand": (0.022, 0.004, -0.050)}
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    ob = orb()
    R.finalize(M.reps)
    print("[horizon] issues:", R.mesh_report(R.meshes(base) + [ob]) or "none", flush=True)
    R.export_set(os.path.join(OUT, "horizon_base"), [root] + base + socks)
    R.copy_to_game(os.path.join(OUT, "horizon_base.glb"), GAME_SUB)
    R.copy_to_game(R.export_part(os.path.join(OUT, "HORIZON_orb"), ob), GAME_SUB)
    R.save_blend(os.path.join(OUT, "horizon.blend"), OUT)


main()
