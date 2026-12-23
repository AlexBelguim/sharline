"""The orb rifle: the shape. build_orb_rifle.py runs this file and bakes it. No name yet, so ORBRIFLE.

After version 2 of the painted rifles, which Alex picked (art/briefs/scifi_guns/orb_rifle_2.jpg and _angle.jpg, 2026-12-23):
white shells over one dark frame that is grip and stock at once, the orb in a round socket above the middle, two long beams
with a barrel between them, and the glass sight standing on the ring. The family's helpers come from the pistol's shape file.

The outline is measured off the painting: q() turns its pixels into metres. Axes: front -Y, Z up, origin = the grip hand.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
_HZ = os.path.join(HERE, "..", "horizon", "horizon_shape.py")
_src = open(_HZ, encoding="utf-8").read()
exec(compile(_src[:_src.index("SHELL_X, SIDE_X")].replace("HORIZON", "ORBRIFLE"), _HZ, "exec"), globals())
HERE = OUT = os.path.dirname(os.path.abspath(__file__))
GAME_SUB = "orb_rifle"
SCALE, OX, OY = 0.00058, 322, 500
RC, R_IN, R_LINER = (604, 352), 84, 97        # the ring's centre, the opening, and where the white shell starts
RING_OUT = 130
ORB_R = 0.0155
TOE = "shell"
FLAT["bright"] = ("Bright", (0.34, 0.335, 0.33))
FLAT["glass"] = ("Glass", (0.10, 0.16, 0.24))
FLAT["light"] = ("Glow", (0.05, 0.35, 1.0))
FRAME_X, SHELL_X, SIDE_X, BEAM_X, RING_X, RING_SHELL_X = 0.0150, 0.0225, 0.0205, 0.0245, 0.0200, 0.0262


def arc(r, a0, a1, n=28, c=RC):
    """Pixels on a circle; 0 = toward the front, 90 = up."""
    t = [math.radians(a0 + (a1 - a0) * i / n) for i in range(n + 1)]
    return [(c[0] + r * math.cos(a), c[1] - r * math.sin(a)) for a in t]


def slot(px0, py0, px1, py1, h, face, depth=0.003, mat="dark"):
    """The pistol's slot, with fewer corners on its ends."""
    a = math.atan2(py1 - py0, px1 - px0)
    t = [a + math.radians(b + 45 * k) for b in (-90, 90) for k in range(5)]
    pts = [((px1, px0)[i // 5] + h / 2 * math.cos(v), (py1, py0)[i // 5] + h / 2 * math.sin(v)) for i, v in enumerate(t)]
    return both(face, depth, pts, mat)


def screws(face, spots, r=0.0030, h=0.0010):
    """W.screw with half its triangles: a washer, a head and a hex socket."""
    out = []
    for sx in (1, -1):
        for p in spots:
            s = L.lathe_y("_hs", [(0, -0.0006), (r * 1.4, -0.0006), (r * 1.4, 0.0004), (r, 0.0004), (r, h), (0, h)], 0.0, 1, steps=12, mat=M("steel"))
            L.boolean(s, L.lathe_y("_hk", [(0, h - 0.0009), (r * 0.56, h - 0.0009), (r * 0.56, h + 0.001), (0, h + 0.001)], 0.0, 1, steps=6, mat=M("dark")))
            L.clean(s)
            L.finish(s, bevel=0, smooth_angle=35, uv=False)
            L.rotate(s, "Z", -90 if sx > 0 else 90)
            L.move(s, (sx * face, *q(*p)))
            out.append(s)
    return out


_solid = solid


def solid(*a, segs=2, **kw):
    return _solid(*a, segs=segs, **kw)


def pre(name, pts, hw, mat="frame", r=0.0022, **kw):
    """solid() with its corners rounded off first."""
    return solid("ORBRIFLE_" + name, [((-y / SCALE) + OX, (-z / SCALE) + OY) for y, z in L.round_poly(qs(pts), r, 1)], hw, mat, **kw)


def through(pts, r=0.0035):
    return R.P("_hole", L.round_poly(qs(pts), r, 3), -0.09, 0.09, M("frame"))


def disc(r=None, hw=0.09):
    return R.P("_disc", qs(arc(r, 0, 352.5, 47)), -hw, hw, M("frame"))


def both(face, depth, pts, mat="dark"):
    """A pocket of any outline in both side faces."""
    return [R.P("_pk", qs(pts), *((face - depth, 0.09) if sx > 0 else (-0.09, -face + depth)), M(mat)) for sx in (1, -1)]


# ================================================================================================= the frame
def frame():
    out = []
    side = [(66, 300), (300, 300), (500, 300), (600, 420), (690, 446), (690, 500), (612, 514), (585, 500), (520, 498), (474, 612),
            (446, 668), (432, 680), (300, 640), (286, 606), (350, 470), (352, 415), (300, 404), (196, 404), (170, 424), (136, 516),
            (66, 516)]
    f = R.P("ORBRIFLE_Frame", L.round_poly(qs(side), 0.0030, 3), -FRAME_X, FRAME_X, M("frame"), BASE)
    trig = [(386, 417), (440, 413), (462, 422), (470, 446), (458, 472), (404, 476), (378, 466)]
    low = [(374, 489), (462, 487), (474, 502), (424, 626), (404, 631), (345, 613), (330, 594)]
    cuts = [through(trig), through(low, 0.0060), disc(R_LINER - 3)]
    cuts += slot(110, 345, 236, 345, 15, FRAME_X, 0.0035) + slot(286, 345, 344, 345, 13, FRAME_X, 0.0030)
    cuts += slot(436, 370, 474, 370, 7, FRAME_X, 0.0020) + slot(110, 505, 122, 470, 6, FRAME_X, 0.0015)
    L.boolean(f, cuts)
    R.finish(f, bevel=0.0028, segs=2, angle=30, smooth_angle=40)
    W.add(f, screws(FRAME_X, [(98, 372), (88, 495), (421, 637), (640, 492)], 0.0030))
    out.append(f)
    pad = [(26, 286), (40, 271), (66, 264), (76, 322), (94, 334), (90, 420), (80, 520), (46, 521), (36, 505), (52, 440), (46, 385), (28, 312)]
    out.append(pre("ButtPad", pad, 0.0195, r=0.0030, bevel=0.0045,
                   cuts=slot(62, 345, 60, 500, 4, 0.0195, 0.0015)))
    return out


def under():
    out = []
    # the under frame that carries the beams and the front handle
    under = [(660, 440), (1272, 432), (1270, 450), (940, 456), (906, 470), (884, 498), (870, 505), (700, 505), (664, 492)]
    u = pre("Under", under, 0.0160, bevel=0.0028, cuts=slot(900, 446, 1040, 446, 6, 0.0160, 0.002) + both(0.0160, 0.0022, [(742, 466), (846, 466), (836, 490), (742, 490)]))
    W.add(u, screws(0.0160, [(690, 488), (1254, 443)], 0.0026))
    out.append(u)
    # between the beams: the block the barrel starts from
    core = [(722, 300), (770, 300), (770, 384), (722, 384)]
    c = pre("Core", core, 0.0185, bevel=0.0020, cuts=slot(746, 350, 746, 368, 9, 0.0185, 0.003))
    W.add(c, screws(0.0185, [(750, 322)], 0.0026))
    out.append(c)
    return out


def ring_liner():
    """The socket's dark lining, with the groove the orb's field runs in."""
    b = R.P("ORBRIFLE_Liner", qs(arc(R_LINER + 4, 0, 352.5, 47)), -RING_X, RING_X, M("frame"), BASE)
    L.boolean(b, disc(R_IN))
    g = R.P("_g", qs(arc(R_IN + 9, 0, 352.5, 47)), -0.0045, 0.0045, M("dark"))
    L.boolean(b, g)
    R.finish(b, bevel=0.0018, segs=1, angle=40, smooth_angle=40)
    b2 = R.P("ORBRIFLE_LinerStep", qs(arc(R_LINER + 1, 0, 352.5, 47)), -RING_X - 0.0016, RING_X + 0.0016, M("dark"), BASE)
    L.boolean(b2, disc(R_LINER - 6))
    R.finish(b2, bevel=0.0006, segs=1, angle=40, smooth_angle=40)
    return [b, b2]


# ================================================================================================= the white shells
def shells():
    out = []
    a = solid("ORBRIFLE_ShellStock", [(68, 262), (225, 241), (239, 249), (262, 276), (298, 291), (278, 301), (276, 322), (94, 324), (75, 317), (68, 290)],
              SIDE_X, "shell", bevel=0.0034, cuts=slot(160, 321, 188, 321, 9, SIDE_X, 0.003))
    W.add(a, screws(SIDE_X, [(106, 305)], 0.0036))
    out.append(a)
    top = [(384, 285), (400, 264), (422, 246), (468, 227), (520, 222), (603, 221)] + arc(R_LINER, 90.4, 152, 26) + [(506, 305), (490, 287), (440, 284)]
    out.append(solid("ORBRIFLE_ShellTop", top, SHELL_X, "shell", bevel=0.0034, cuts=slot(458, 247, 512, 247, 11, SHELL_X, 0.0035)))
    b = solid("ORBRIFLE_ShellSide", [(281, 297), (292, 286), (488, 290), (505, 309), (499, 350), (490, 358), (386, 360), (368, 347), (350, 330), (330, 321), (282, 319)],
              SHELL_X + 0.0008, "shell", bevel=0.0030, cuts=slot(382, 347, 398, 347, 5, SHELL_X, 0.002) + slot(490, 312, 498, 318, 7, SHELL_X, 0.002))
    W.add(b, screws(SHELL_X + 0.0008, [(290, 308), (485, 345)], 0.0033) + screws(SHELL_X + 0.0008, [(443, 346)], 0.0015, 0.0006))
    out.append(b)
    for nm, a0, a1 in (("RingTop", 89.6, 0.5), ("RingLow", -0.5, -89.6)):
        out.append(solid("ORBRIFLE_" + nm, arc(RING_OUT, a0, a1, 28) + arc(R_LINER, a1, a0, 28), RING_SHELL_X, "shell", bevel=0.0034))
    toe = [(484, 512), (502, 495), (588, 477), (605, 483), (605, 508), (576, 519), (526, 618), (510, 627), (492, 625), (456, 601), (456, 586)]
    t = solid("ORBRIFLE_Toe", toe, SHELL_X - 0.0010, TOE, bevel=0.0046, cuts=slot(466, 588, 480, 602, 5, SHELL_X - 0.001, 0.002))
    W.add(t, screws(SHELL_X - 0.0010, [(504, 517)], 0.0034))
    out.append(t)
    pad = [(242, 251), (256, 246), (406, 246), (412, 252), (386, 281), (298, 285), (268, 277)]
    c = solid("ORBRIFLE_Cheek", pad, 0.0170, "frame", bevel=0.0030, cuts=slot(276, 266, 380, 266, 4, 0.0170, 0.0012))
    out.append(c)
    return out


def beams():
    """Two long eight-sided arms with closed fronts: the shot forms in the gap between them (Alex, 2026-12-23)."""
    out = []
    up = [(696, 229), (1290, 242), (1312, 256), (1312, 304), (1301, 317), (800, 318), (772, 305), (742, 305), (716, 262)]
    lo = [(748, 370), (1301, 369), (1313, 383), (1313, 402), (1290, 434), (808, 434), (780, 452), (702, 452), (704, 440), (730, 400)]
    for nm, pts, z0, z1, sl, sc in (("BeamTop", up, 318, 229, [(764, 294, 800, 294), (1256, 272, 1292, 272)], [(748, 262), (748, 294)]),
                                        ("BeamLow", lo, 452, 369, [(764, 393, 800, 393), (1256, 408, 1292, 408)], [(748, 393), (748, 436)])):
        zb, zt = q(0, z0)[1], q(0, z1)[1]
        o = R.two_view("ORBRIFLE_" + nm, qs(pts), R.crect(BEAM_X, zb, zt, c_top=0.0125, c_bot=0.0105 if nm == "BeamTop" else 0.0125), M("shell"), BASE)
        cuts = [c for s in sl for c in slot(*s, 7, BEAM_X, 0.003)]
        L.boolean(o, cuts)
        R.finish(o, bevel=0.0024, segs=1, angle=28, smooth_angle=38)
        W.add(o, screws(BEAM_X, sc, 0.0031))
        out.append(o)
    # the small foot on the front of the top beam, and the latch below
    out.append(solid("ORBRIFLE_Post", [(1222, 243), (1228, 234), (1270, 235), (1279, 244)], 0.0085, "frame", bevel=0.0010, segs=2))
    out.append(solid("ORBRIFLE_Latch", [(1236, 427), (1250, 427), (1252, 444), (1238, 446)], BEAM_X - 0.0020, "steel", bevel=0.0010, segs=2))
    return out


def barrel():
    """The only barrel is the open gap: a steel emitter behind it, rails with teeth above and below, and an open ring at the front."""
    y0, z = q(764, 344)
    k = SCALE
    rear = [(0, 0), (0.0215, 0), (0.0215, 22 * k), (0.0200, 24 * k), (0.0200, 28 * k), (0.0215, 30 * k), (0.0215, 44 * k), (0.0190, 48 * k), (0.0190, 66 * k),
            (0.0165, 72 * k), (0.0100, 74 * k), (0.0100, 92 * k), (0.0085, 94 * k), (0.0085, 112 * k), (0.0070, 114 * k), (0, 114 * k)]
    a = R.lathe("ORBRIFLE_Breech", rear, y0, -1, cz=z, steps=28, mat=M("bright"), col=BASE)
    R.finish(a, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
    y1 = q(1226, 344)[0]
    fr = [(0.0094, 0), (0.0120, 0), (0.0120, 6 * k), (0.0140, 8 * k), (0.0140, 28 * k), (0.0128, 30 * k), (0.0128, 34 * k), (0.0140, 36 * k), (0.0140, 42 * k), (0.0128, 44 * k),
          (0.0128, 48 * k), (0.0140, 50 * k), (0.0140, 62 * k), (0.0128, 65 * k), (0.0104, 65 * k), (0.0094, 62 * k)]
    b = R.lathe("ORBRIFLE_Muzzle", fr, y1, -1, cz=z, steps=28, mat=M("bright"), col=BASE)
    R.finish(b, bevel=0.0005, segs=1, angle=35, smooth_angle=40)
    out = [a, b]
    for i, (py, h) in enumerate(((321, 8), (366, 8))):
        o = solid(f"ORBRIFLE_Rail{i}", [(800, py - h), (1240, py - h), (1240, py + h), (800, py + h)], 0.0130, "frame", bevel=0.0012, segs=2)
        out.append(o)
    for i in range(7):                                  # the teeth the energy gathers from
        x = 915 + 45 * i
        out.append(solid(f"ORBRIFLE_ToothT{i}", [(x - 9, 326), (x + 9, 326), (x + 5, 334), (x - 5, 334)], 0.0062, "bright", bevel=0))
        out.append(solid(f"ORBRIFLE_ToothB{i}", [(x - 5, 353), (x + 5, 353), (x + 9, 361), (x - 9, 361)], 0.0062, "bright", bevel=0))
    return out


# ================================================================================================= grips
def grip():
    out = []
    core = qs([(318, 402), (372, 408), (390, 446), (382, 500), (344, 604), (306, 638), (228, 606), (242, 556), (296, 474)])
    g = R.two_view("ORBRIFLE_Grip", core, R.crect(0.0170, -0.2, 0.2), M("grip"), BASE)
    R.finish(g, bevel=0.0060, segs=3, angle=30, smooth_angle=45)
    out.append(g)
    cover = [(275, 404), (344, 404), (361, 434), (352, 468), (318, 490), (288, 545), (284, 588), (302, 628), (218, 592), (224, 562), (286, 470), (294, 436)]
    c = solid("ORBRIFLE_GripShell", cover, 0.0190, "shell", bevel=0.0065, segs=3)
    W.add(c, screws(0.0190, [(244, 580)], 0.0032))
    out.append(c)
    foot = [(214, 591), (222, 588), (300, 627), (312, 645), (298, 653), (280, 648), (218, 612)]
    out.append(solid("ORBRIFLE_GripFoot", foot, 0.0196, "frame", bevel=0.0024, segs=2))
    t = [(380, 416), (416, 413), (410, 430), (410, 448), (418, 468), (406, 472), (380, 464), (376, 440)]
    t = solid("ORBRIFLE_Trigger", t, 0.0054, "steel", bevel=0.0018, segs=2, cuts=slot(384, 440, 404, 440, 4, 0.0054, 0.001))
    y, z = q(392, 416)
    L.set_origin(t, (0, y, z))
    t["pull_deg"] = TRIGGER_PULL
    out.append(t)
    return out


def handle():
    out = []
    # the front handle: a closed loop with a moulded grip in it
    loop = [(1040, 440), (1270, 434), (1264, 474), (1152, 664), (1132, 682), (1078, 682), (1040, 664), (1048, 500)]
    h = R.P("ORBRIFLE_Handle", L.round_poly(qs(loop), 0.0050, 3), -0.0120, 0.0120, M("frame"), BASE)
    L.boolean(h, [through([(1128, 480), (1200, 477), (1208, 492), (1128, 636), (1112, 654), (1078, 656), (1066, 646), (1104, 580)], 0.0050),
                  through([(1000, 470), (1052, 470), (1040, 560), (1030, 700), (1000, 700)], 0.001)])
    R.finish(h, bevel=0.0028, segs=2, angle=30, smooth_angle=40)
    W.add(h, screws(0.0120, [(1090, 459), (1226, 464)], 0.0036))
    out.append(h)
    gp = qs([(1056, 470), (1132, 474), (1138, 506), (1108, 566), (1062, 664), (980, 628), (1022, 540), (1050, 516)])
    g2 = R.two_view("ORBRIFLE_HandleGrip", gp, R.crect(0.0165, -0.2, 0.2), M("grip"), BASE)
    L.boolean(g2, slot(1068, 540, 1034, 606, 9, 0.0165, 0.0018, "grip"))
    R.finish(g2, bevel=0.0060, segs=3, angle=30, smooth_angle=45)
    out.append(g2)
    out.append(solid("ORBRIFLE_HandleFoot", [(980, 626), (990, 624), (1056, 658), (1054, 682), (1040, 681), (977, 642)], 0.0176, "bright", bevel=0.0020, segs=2))
    return out


# ================================================================================================= the sight on the ring
def sight():
    """An L of dark metal on the ring's back: the floor, and a leaning frame with the glass the holo ring shows in."""
    out = []
    fl = [(440, 194), (510, 194), (642, 194), (664, 206), (694, 230), (694, 243), (668, 240), (640, 224), (560, 219), (464, 219), (448, 210)]
    out.append(pre("SightBase", fl, 0.0150, r=0.0008, bevel=0.0014, segs=2, cuts=slot(560, 207, 626, 207, 6, 0.0150, 0.002) + [
        R.P("_ch", qs([(520, 180), (640, 180), (640, 200), (520, 200)]), -0.0085, 0.0085, M("dark"))]))
    W.add(out[-1], screws(0.0150, [(472, 207), (678, 232)], 0.0026))
    up = [(438, 122), (450, 117), (464, 136), (500, 188), (506, 200), (456, 200), (456, 176)]
    fr = pre("SightFrame", up, 0.0195, r=0.0008, bevel=0.0016, segs=2)
    zb, zt = q(0, 188)[1], q(0, 126)[1]
    win = [(-0.0155, zb), (0.0155, zb), (0.0155, zt - 0.004), (0.0115, zt), (-0.0115, zt), (-0.0155, zt - 0.004)]
    L.boolean(fr, R.S("_win", win, q(540, 0)[0], q(420, 0)[0], M("frame")))
    c = 0.0050                                      # its top corners cut off
    y0, y1 = q(540, 0)[0], q(420, 0)[0]
    zt2 = q(0, 117)[1]
    for sx in (1, -1):
        L.boolean(fr, R.S("_c", [(sx * (0.0195 - c), zt2 + 0.001), (sx * 0.0215, zt2 + 0.001), (sx * 0.0215, zt2 - c - 0.001)][::sx], y0, y1, M("frame")))
    R.finish(fr, bevel=0.0009, segs=1, angle=30, smooth_angle=40)
    W.add(fr, screws(0.0195, [(471, 190)], 0.0030))
    out.append(fr)
    return out


def glass():
    a = [(449, 128), (453, 126), (496, 186), (492, 189)]
    o = R.P("ORBRIFLE_glass", qs(a), -0.0158, 0.0158, M("glass"), ORBC)
    R.finish(o, bevel=0, smooth_angle=20)
    return o


def light():
    out = []
    y, z = q(714, 477)
    for sx in (1, -1):
        r = L.lathe_y("_lr", [(0, -0.001), (0.0052, -0.001), (0.0052, 0.0008), (0.0042, 0.0014), (0.0036, 0.0014), (0.0036, 0.0002), (0, 0.0002)], 0, 1, steps=28, mat=M("frame"))
        d = L.lathe_y("_ld", [(0, 0), (0.0035, 0), (0.0033, 0.0008), (0, 0.0010)], 0, 1, steps=28, mat=M("light"))
        for i, o in enumerate((r, d)):
            L.finish(o, bevel=0, smooth_angle=35, uv=False)
            L.rotate(o, "Z", -90 if sx > 0 else 90)
            L.move(o, (sx * 0.0160, y, z))
            o.name = f"ORBRIFLE_Light{'RL'[sx > 0]}{i}"
            out.append(o)
    return out


def cables():
    out = []
    for sx in (1, -1):
        p = [(618, 497), (642, 498), (664, 488), (678, 474)]
        o = W.hose(M("steel"), [(sx * 0.0178, *q(*a)) for a in p], 0.0019, M("steel"))
        out += o
    for i, o in enumerate(out):
        o.name = f"ORBRIFLE_Cable{i}"
    return out


def orb():
    bpy.ops.mesh.primitive_uv_sphere_add(segments=40, ring_count=20, radius=ORB_R, location=(0, *q(*RC)))
    o = bpy.context.object
    o.name = o.data.name = "ORBRIFLE_orb"
    o.data.materials.append(M("orb"))
    R.to_col(o, ORBC)
    R.finish(o, bevel=0, smooth_angle=180)
    L.set_origin(o, (0, *q(*RC)))
    return o


def main():
    root = L.empty("ORBRIFLE_Root", (0, 0, 0), BASE, 0.05, "ARROWS")
    base = frame() + under() + ring_liner() + shells() + beams() + barrel() + grip() + handle() + sight() + light() + cables()
    for o in base:
        R.to_col(o, BASE)
        R.parent(o, root)
    y, z = q(*RC)
    sockets = {"ORBRIFLE_SOCKET_Optic": (0.0, q(470, 0)[0], q(0, 157)[1]), "ORBRIFLE_SOCKET_Mag": (0.0, y, z),
               "ORBRIFLE_SOCKET_Muzzle": (0.0, q(1291, 0)[0], q(0, 344)[1]), "ORBRIFLE_SOCKET_LeftHand": (0.0, *q(1062, 560))}
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, BASE)
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    ob, gl = orb(), glass()
    R.finalize(M.reps)
    print("[orb_rifle] issues:", R.mesh_report(R.meshes(base) + [ob]) or "none", flush=True)
    R.export_set(os.path.join(OUT, "orb_rifle_base"), [root] + base + socks)
    R.copy_to_game(os.path.join(OUT, "orb_rifle_base.glb"), GAME_SUB)
    R.copy_to_game(R.export_part(os.path.join(OUT, "ORBRIFLE_orb"), ob), GAME_SUB)
    R.save_blend(os.path.join(OUT, "orb_rifle.blend"), OUT)


main()
