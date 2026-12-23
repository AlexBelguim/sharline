"""Rough 3D shapes of the high-tier guns, to pick from: each on its type's real outline (art/briefs/scifi_guns/type_outlines.jpg),
built from the approved pistol's parts (../horizon/horizon_shape.py). No game files; pictures only, to C:/vetf-target/guns/shots.

  sh ../gunlib/blender_run.sh blockout.py [--only=smg,rifle] [--views=side,front]
Shapes are outlines in picture units (muzzle to the right, y down), `K` metres each, on both sides of the middle plane."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
import r5rework as W  # noqa: E402
from r5rework import G, bpy  # noqa: E402
from r5lib import L, bc  # noqa: E402

HZ = os.path.join(HERE, "..", "horizon", "horizon_shape.py")
H = {"__name__": "hz", "__file__": HZ}
_src = open(HZ, encoding="utf-8").read()
exec(compile(_src[:_src.rindex("\nmain()")], HZ, "exec"), H)
M = H["M"]
ARG = {a.split("=")[0][2:]: a.split("=")[1].split(",") for a in R.ARGS if "=" in a}
OUT = "C:/vetf-target/guns/shots"


def inset(pts, d):
    """The outline moved inwards by d."""
    n, out = len(pts), []
    area = sum(pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1] for i in range(n))
    s = 1 if area > 0 else -1
    for i in range(n):
        (ax, ay), (bx, by), (cx, cy) = pts[i - 1], pts[i], pts[(i + 1) % n]
        l1, l2 = math.hypot(bx - ax, by - ay), math.hypot(cx - bx, cy - by)
        n1, n2 = (-(by - ay) / l1 * s, (bx - ax) / l1 * s), (-(cy - by) / l2 * s, (cx - bx) / l2 * s)
        k = max(0.35, 1 + n1[0] * n2[0] + n1[1] * n2[1])
        out.append((bx + d * (n1[0] + n2[0]) / k, by + d * (n1[1] + n2[1]) / k))
    return out


class Gun:
    def __init__(self, name, k, hand):
        self.name, self.k, self.hand, self.objs = name, k, hand, []
        self.col = bc.collection("BLK_" + name)

    def q(self, x, y):
        return (-(x - self.hand[0]) * self.k, -(y - self.hand[1]) * self.k)

    def qs(self, pts):
        return [self.q(*p) for p in pts]

    def keep(self, o):
        R.to_col(o, self.col)
        self.objs.append(o)
        return o

    def shell(self, pts, hw, mat="shell", top=0.0, line=0.0058, slots=(), screws=(), cuts=(), bevel=0.0026, x0=None):
        """An armour shell: chamfered edges, a thin line inside its outline, slots (x0, y0, x1, y1) and screws. top: how
        much of its upper edge is cut off at an angle. x0: from there outwards on both sides only (a plate)."""
        q = self.qs(pts)
        zt = max(z for _, z in q)
        if top:
            o = R.two_view("_sh", q, R.crect(hw, -0.5, zt, c_top=top), M(mat), self.col)
        else:
            o = R.P("_sh", q, -hw, hw, M(mat), self.col)
        for c in cuts:                      # one at a time: joined cutters that touch leave the hole filled
            L.boolean(o, R.P("_h", self.qs(c), -0.2, 0.2, M(mat)))
        cut = []
        for sx in (1, -1):
            side = lambda d: (hw - d, 0.2) if sx > 0 else (-0.2, -hw + d)
            for a, b, c, d in slots:
                cut.append(R.P("_s", self.pill(a, b, c, d, 0.0036), *side(0.0035), M("dark")))
        if cut:
            L.boolean(o, cut)
        if line and mat == "shell":
            for sx in (1, -1):
                side = (hw - 0.0009, 0.2) if sx > 0 else (-0.2, -hw + 0.0009)
                a = R.P("_l", inset(q, line), *side, M("frame"))
                L.boolean(a, R.P("_l2", inset(q, line + 0.0009), -0.3, 0.3, M("frame")))
                L.boolean(o, a)
        R.finish(o, bevel=bevel, segs=2, angle=32, smooth_angle=36)
        if screws:
            W.add(o, [W.screw(M("steel"), hw, *self.q(*p), sx, 0.0030, 0.0012) for sx in (1, -1) for p in screws])
        return self.keep(o)

    def pill(self, x0, y0, x1, y1, h):
        a, b = self.q(x0, y0), self.q(x1, y1)
        t = math.atan2(b[1] - a[1], b[0] - a[0])
        out = []
        for c, s in ((b, -90), (a, 90)):
            out += [(c[0] + h / 2 * math.cos(t + math.radians(s + 30 * i)), c[1] + h / 2 * math.sin(t + math.radians(s + 30 * i)))
                    for i in range(7)]
        return out

    def dark(self, pts, hw, slots=(), cuts=(), bevel=0.0016, screws=(), mat="frame"):
        return self.shell(pts, hw, mat, line=False, slots=slots, cuts=cuts, bevel=bevel, screws=screws)

    def arc(self, x, y, r, a0, a1, n=30):
        return [(x + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), y - r * math.sin(math.radians(a0 + (a1 - a0) * i / n)))
                for i in range(n + 1)]

    def window(self, x, y, r, hw, wide=0.0035):
        """A round opening's dark lining; cut the hole in the shells round it with arc()."""
        cy, cz = self.q(x, y)
        o = R.cyl_x("_w", (r * self.k) + wide, -hw, hw, cy=cy, cz=cz, segs=56, mat=M("frame"))
        L.boolean(o, R.cyl_x("_wh", r * self.k, -0.2, 0.2, cy=cy, cz=cz, segs=56, mat=M("frame")))
        g = R.cyl_x("_wg", r * self.k + wide * 0.6, -hw * 0.25, hw * 0.25, cy=cy, cz=cz, segs=56, mat=M("dark"))
        L.boolean(o, g)
        R.finish(o, bevel=0.0010, segs=1, angle=40, smooth_angle=40)
        return self.keep(o)

    def tube(self, x0, x1, y, prof, mat="frame"):
        """Turned part along the shot's line: prof [(share of the length, radius in m)]."""
        a, z = self.q(x0, y)
        ln = (x1 - x0) * self.k
        o = R.lathe("_t", [(0, 0)] + [(r, u * ln) for u, r in prof] + [(0, ln)], a, -1, cz=z, steps=40, mat=M(mat))
        R.finish(o, bevel=0.0006, segs=1, angle=35, smooth_angle=40)
        return self.keep(o)

    def orb(self, x, y, r):
        for rad, m in ((r, M("orb")), (r * 1.6, GLOW)):
            bpy.ops.mesh.primitive_uv_sphere_add(segments=64, ring_count=32, radius=rad, location=(0, *self.q(x, y)))
            o = bpy.context.object
            o.data.materials.append(m)
            for p in o.data.polygons:
                p.use_smooth = True
            self.keep(o)

    def handle(self, x, y, guard=True):
        """The pistol's own grip, trigger and guard, its top at (x, y)."""
        hx, hz = self.q(x, y)
        SC = H["SCALE"]
        save = H["OX"], H["OY"]
        H["OX"], H["OY"] = 372 + hx / SC, 384 + hz / SC
        qq = H["qs"]
        side = [(330, 372), (560, 372), (606, 480), (604, 506), (556, 640), (566, 676), (545, 704), (500, 706), (385, 690), (338, 668),
                (330, 600), (400, 480), (380, 385)]
        f = R.P("_f", L.round_poly(qq(side), 0.0022, 2), -H["FRAME_X"], H["FRAME_X"], M("frame"), self.col)
        trig = [(436, 399), (478, 393), (546, 394), (560, 412), (559, 455), (541, 473), (478, 470), (440, 466)]
        low = [(446, 489), (558, 487), (571, 498), (512, 652), (482, 667), (424, 662), (385, 640), (390, 600)]
        L.boolean(f, [R.P("_a", L.round_poly(qq(trig), 0.003, 3), -0.09, 0.09, M("frame")),
                      R.P("_b", L.round_poly(qq(low), 0.005, 3), -0.09, 0.09, M("frame"))])
        R.finish(f, bevel=0.0024, segs=2, angle=30, smooth_angle=40)
        self.keep(f)
        for o in H["grip"]():
            self.keep(o)
        toe = [(612, 500), (592, 526), (542, 632), (576, 682), (600, 676), (640, 560), (640, 500)]
        self.keep(H["solid"]("_toe", toe, 0.0175, "shell", bevel=0.003))
        H["OX"], H["OY"] = save


# ================================================================================================= the guns
def smg():
    """Short, hands close together, a straight stick of ammo: the stick is the orb's holder. Its nose is split."""
    g = Gun("smg", 0.00060, (497, 470))
    g.shell([(178, 288), (212, 280), (440, 296), (440, 330), (244, 322), (240, 410), (330, 388), (440, 362), (440, 394), (330, 426), (192, 470), (178, 456)],
            0.0115, line=False, bevel=0.0030, slots=[(196, 330, 196, 420)])
    g.dark([(158, 278), (184, 278), (186, 476), (160, 476)], 0.0165, bevel=0.004)
    g.dark([(424, 284), (900, 284), (945, 312), (945, 388), (890, 412), (446, 412), (424, 390)], 0.0150,
           slots=[(850, 326, 850, 384), (872, 326, 872, 384), (446, 312, 560, 312)], screws=[(436, 372)])
    g.handle(470, 404)
    g.shell([(445, 262), (560, 244), (880, 244), (985, 266), (1092, 290), (1097, 308), (910, 316), (640, 316), (604, 298), (445, 298)], 0.0215, top=0.007, line=0.0036,
            slots=[(760, 280, 800, 280)], screws=[(470, 282), (880, 296)])
    g.shell([(470, 328), (590, 328), (640, 344), (700, 344), (700, 398), (560, 398), (470, 378)], 0.0195, slots=[(500, 352, 540, 352)], screws=[(682, 382)])
    g.shell([(828, 344), (846, 344), (872, 338), (1062, 338), (1084, 356), (1040, 392), (930, 410), (828, 410)], 0.0205, slots=[(960, 366, 1010, 366)], screws=[(850, 390)])
    g.dark([(560, 246), (580, 228), (690, 228), (706, 246)], 0.0080, slots=[(600, 238, 670, 238)])          # where the holo sight opens
    x, y, r = 764, 530, 44
    hole = [g.arc(x, y, r + 4, 0, 358, 50)]
    g.dark([(708, 330), (820, 330), (820, 604), (804, 622), (724, 622), (708, 606)], 0.0130, cuts=hole)
    g.shell([(716, 420), (812, 420), (812, 598), (798, 612), (730, 612), (716, 598)], 0.0175, cuts=hole, slots=[(744, 446, 784, 446)])
    g.window(x, y, r, 0.0190)
    g.orb(x, y, 0.0135)
    return g


def rifle():
    """Three even parts and a curved ammo holder: a claw with the orb. Its front is one shape three times, like an echo."""
    g = Gun("rifle", 0.00070, (470, 460))
    g.shell([(92, 286), (130, 276), (385, 288), (405, 350), (310, 366), (225, 398), (160, 486), (108, 490), (92, 470)], 0.0165, top=0.006,
            cuts=[[(195, 334), (330, 324), (300, 346), (214, 374)]], slots=[(330, 304, 368, 306)], screws=[(120, 306), (124, 462)])
    g.dark([(70, 280), (98, 280), (104, 494), (76, 494)], 0.0190, bevel=0.0045, slots=[(86, 320, 88, 450)])
    g.dark([(372, 282), (780, 282), (1170, 290), (1170, 366), (830, 384), (785, 408), (402, 402), (372, 372)], 0.0160, slots=[(400, 312, 520, 312), (760, 330, 760, 384)])
    g.handle(436, 396)
    g.shell([(402, 258), (520, 240), (715, 240), (768, 262), (742, 312), (575, 312), (535, 296), (402, 298)], 0.0235, top=0.010, slots=[(590, 278, 640, 278)], screws=[(424, 282), (716, 296)])
    g.shell([(432, 322), (545, 322), (590, 338), (735, 338), (716, 392), (490, 392), (432, 366)], 0.0215, slots=[(560, 366, 600, 366)], screws=[(454, 342), (702, 376)])
    g.dark([(530, 242), (548, 224), (668, 224), (688, 242)], 0.0085, slots=[(570, 234, 650, 234)])
    for i in range(3):
        x, a, b, hw = 800 + i * 124, 258, 392, 0.0235
        g.shell([(x, a), (x + 100, a), (x + 78, b - 22), (x + 54, b), (x - 34, b)], hw, top=0.009, screws=[(x + 16, a + 26)], slots=[(x - 4, (a + b) / 2 + 6, x + 52, (a + b) / 2 + 7)])
    g.tube(1166, 1262, 328, [(0, 0.0135), (0.45, 0.0135), (0.5, 0.0105), (0.62, 0.0105), (0.66, 0.0130), (0.97, 0.0130), (1.0, 0.0115)])
    x, y = 762, 520
    g.dark([(650, 380), (780, 380), (776, 440), (700, 470), (668, 450)], 0.0130)
    claw = [(662, 398), (772, 398), (766, 440)] + g.arc(x, y, 58, 96, 292, 26) + [(806, 590), (838, 604), (800, 622)] + g.arc(x, y, 96, 274, 158, 20) + [(668, 452)]
    g.shell(claw, 0.0165, slots=[(696, 420, 736, 420)], screws=[(690, 540)])
    g.dark(g.arc(x, y, 63, 100, 288, 26) + g.arc(x, y, 50, 288, 100, 26), 0.0185, bevel=0.0010)
    g.orb(x, y, 0.0165)
    return g


def shotgun():
    """Beam over beam, a fat slide grip, nothing hanging below: the orb sits in the body and the two beams open into a mouth."""
    g = Gun("shotgun", 0.00074, (452, 420))
    g.shell([(80, 338), (112, 322), (420, 268), (450, 352), (384, 390), (318, 386), (142, 505), (98, 508), (80, 488)], 0.0175, top=0.007,
            slots=[(330, 322, 376, 316)], screws=[(108, 352), (118, 484)])
    g.dark([(58, 336), (88, 336), (94, 512), (64, 512)], 0.0195, bevel=0.0045, slots=[(74, 370, 78, 470)])
    x, y, r = 640, 322, 47
    hole = [g.arc(x, y, r + 5, 0, 358, 50)]
    g.dark([(405, 270), (770, 262), (770, 402), (446, 410), (405, 372)], 0.0180, cuts=hole, slots=[(430, 320, 430, 360)])
    guard = g.arc(500, 404, 54, 185, 355, 20) + g.arc(500, 404, 42, 355, 185, 20)
    g.dark(guard, 0.0055, bevel=0.0012)
    g.dark([(492, 402), (510, 402), (500, 424), (502, 440), (490, 438), (486, 420)], 0.0045, mat="steel", bevel=0.0010)
    g.shell([(425, 250), (700, 244), (752, 262), (752, 396), (560, 396), (520, 374), (425, 366)], 0.0260, top=0.011, cuts=hole,
            slots=[(452, 344, 500, 344), (560, 262, 700, 258)], screws=[(446, 276), (734, 380), (546, 380)])
    g.window(x, y, r, 0.0280)
    g.orb(x, y, 0.0185)
    g.dark([(460, 250), (478, 232), (600, 230), (616, 246)], 0.0085, slots=[(500, 241, 580, 240)])
    g.dark([(740, 300), (1150, 300), (1150, 352), (740, 352)], 0.0140, slots=[(1060, 326, 1130, 326)])
    g.shell([(764, 256), (1160, 256), (1262, 222), (1276, 276), (1180, 312), (764, 312)], 0.0240, top=0.010, slots=[(1070, 284, 1130, 284), (800, 284, 830, 284)], screws=[(784, 292), (1230, 262)])
    g.shell([(764, 340), (1150, 340), (1264, 378), (1246, 430), (1130, 392), (764, 392)], 0.0225, screws=[(1222, 396), (784, 376)], slots=[(1080, 366, 1130, 366)])
    ribs = [(868 + i * 34, 372, 860 + i * 34, 424) for i in range(5)]
    g.shell([(826, 326), (1034, 326), (1054, 350), (1024, 444), (852, 444), (808, 350)], 0.0290, bevel=0.0042, slots=ribs)
    return g


def heavy():
    """The first Well, which came close, made a real heavy: stock, carry handle, second grip, longer claws, less on the body."""
    g = Gun("heavy", 0.00066, (320, 480))
    t = lambda pts: [((x - 672) * 2 + 130, (y - 384) * 2) for x, y in pts]
    s1 = lambda a, b, c, d: (*t([(a, b)])[0], *t([(c, d)])[0])
    g.shell([(20, 246), (60, 236), (330, 246), (330, 348), (246, 366), (110, 440), (40, 446), (20, 424)], 0.0230, top=0.008, cuts=[[(120, 300), (270, 296), (258, 336), (138, 380)]],
            slots=[(90, 266, 140, 266)], screws=[(44, 272), (52, 418)])
    g.dark([(-4, 240), (26, 240), (34, 452), (4, 452)], 0.0250, bevel=0.005, slots=[(10, 280, 14, 410)])
    g.dark(t([(765, 502), (790, 494), (880, 474), (1010, 480), (1032, 520), (1032, 605), (985, 640), (940, 690), (916, 650), (892, 588), (800, 566), (765, 556)]), 0.0300,
           slots=[s1(850, 575, 900, 588), s1(1018, 540, 1018, 590)])
    g.handle(*t([(806, 562)])[0])
    g.shell(t([(832, 510), (842, 502), (950, 500), (1008, 533), (1010, 580), (996, 592), (940, 590), (915, 558), (850, 553), (818, 522)]), 0.0370,
            slots=[s1(940, 512, 962, 522)], screws=[t([(838, 536)])[0], t([(994, 576)])[0]])
    g.shell(t([(800, 486), (903, 456), (940, 450), (990, 449), (992, 456), (972, 482), (905, 484), (826, 498), (800, 498)]), 0.0330, top=0.012, slots=[s1(905, 468, 940, 465)])
    g.shell(t([(998, 452), (1090, 450), (1180, 468), (1250, 494), (1296, 520), (1286, 527), (1190, 502), (1100, 491), (1062, 497), (1036, 518), (1000, 514), (975, 490)]), 0.0360,
            top=0.014, slots=[s1(1024, 470, 1050, 468)], screws=[t([(1010, 500)])[0]])
    g.shell(t([(975, 624), (1032, 616), (1066, 628), (1110, 638), (1190, 630), (1286, 606), (1296, 613), (1240, 642), (1150, 672), (1060, 692), (1000, 692), (960, 726), (908, 734), (912, 712), (955, 640)]),
            0.0350, slots=[s1(990, 650, 1010, 640)], screws=[t([(930, 712)])[0], t([(1050, 672)])[0]])
    x, y = t([(1030, 566)])[0]
    g.tube(x - 10, x + 56, y, [(0, 0.034), (0.35, 0.034), (0.36, 0.029), (0.6, 0.029), (0.61, 0.023), (1.0, 0.020)])
    g.orb(*t([(1142, 566)])[0], 0.0300)
    g.shell([(500, 176), (544, 84), (770, 76), (806, 146), (768, 150), (746, 108), (566, 116), (542, 172)], 0.0095, line=False, slots=[(600, 98, 710, 94)], bevel=0.0035)
    x, y = 850, 604
    g.dark([(x, y - 10), (x + 96, y - 24), (x + 66, y + 136), (x - 30, y + 136)], 0.0150, bevel=0.004)
    g.shell([(x + 2, y), (x + 50, y - 6), (x + 22, y + 128), (x - 22, y + 128)], 0.0175, line=False, bevel=0.004, screws=[(x - 2, y + 108)])
    return g


def sniper():
    """The approved Doorway drawing, with a flat rest under the front for the second hand."""
    g = Gun("sniper", 0.00096, (278, 450))
    x, y, r = 375, 377, 40
    hole = [g.arc(x, y, r + 4, 0, 358, 50)]
    g.dark([(190, 360), (214, 344), (320, 318), (395, 310), (430, 330), (562, 364), (562, 396), (460, 440), (438, 452), (330, 446), (285, 414), (245, 404), (205, 392), (192, 378)], 0.0150, cuts=hole)
    g.shell([(200, 354), (215, 345), (318, 318), (340, 322), (328, 352), (326, 380), (332, 394), (240, 382), (214, 370)], 0.0200, top=0.008, screws=[(226, 356), (316, 384)], slots=[(250, 350, 290, 344)])
    g.shell([(388, 306), (420, 310), (480, 330), (535, 347), (562, 348), (562, 370), (440, 372), (424, 372), (416, 350), (396, 332)], 0.0200, top=0.007, slots=[(446, 362, 486, 363)], screws=[(414, 326)])
    g.shell([(418, 396), (440, 388), (562, 390), (562, 418), (530, 425), (490, 440), (462, 455), (446, 455), (398, 430)], 0.0195, slots=[(446, 398, 486, 398)], screws=[(424, 424)])
    g.window(x, y, r, 0.0215)
    g.orb(x, y, 0.0215)
    g.shell([(566, 349), (1200, 369), (1298, 375), (1200, 379), (566, 373)], 0.0125, line=False, bevel=0.0030)
    g.shell([(566, 388), (1200, 390), (1298, 393), (1200, 398), (830, 410), (566, 418)], 0.0125, line=False, bevel=0.0030)
    g.dark([(560, 350), (572, 350), (572, 417), (560, 417)], 0.0145)
    g.shell([(254, 404), (302, 412), (292, 428), (274, 498), (272, 522), (252, 526), (104, 478), (74, 476), (76, 452), (104, 450), (216, 484), (236, 468)], 0.0125, line=False, bevel=0.0050)
    g.dark([(288, 416), (302, 420), (282, 500), (268, 500), (274, 470)], 0.0135, bevel=0.003)
    g.dark(g.arc(318, 430, 21, 100, 370, 22) + g.arc(318, 430, 15, 370, 100, 22), 0.0040, bevel=0.0008)
    g.dark([(50, 372), (62, 360), (84, 398), (94, 432), (96, 452), (80, 476), (58, 478), (54, 462), (70, 440), (64, 405)], 0.0150, bevel=0.003)
    g.shell([(58, 366), (68, 360), (112, 364), (126, 376), (122, 396), (108, 432), (94, 432), (80, 396)], 0.0190, line=False, bevel=0.0060)
    for px in (610, 800):
        g.dark([(px, 402), (px + 22, 402), (px + 18, 424), (px - 4, 424)], 0.0080)
    g.dark([(566, 420), (850, 412), (866, 418), (844, 438), (608, 446), (566, 436)], 0.0170, bevel=0.003)
    g.shell([(572, 417), (846, 409), (858, 415), (840, 428), (606, 436), (572, 428)], 0.0205, slots=[(650, 424, 690, 423), (730, 421.5, 770, 420.5)], bevel=0.0024)
    g.dark([(330, 316), (346, 300), (404, 296), (412, 308)], 0.0085, slots=[(352, 308, 392, 305)])
    return g


def horizon():
    g = Gun("horizon", 0.000397, (365, 480))
    objs = H["frame"]() + [H["liner"]("_ln", 90.6, 269.4)] + H["shells"]() + H["grip"]()
    a, b = H["gates"]()
    for o in objs + a + b:
        g.keep(o)
    g.orb(832, 372, 0.0150)
    return g


# ================================================================================================= pictures
def glow():
    m = bpy.data.materials.new("Glow")
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    n = lambda t: nt.nodes.new(t)
    out, mix, tr, em, lw, mr = n("ShaderNodeOutputMaterial"), n("ShaderNodeMixShader"), n("ShaderNodeBsdfTransparent"), n("ShaderNodeEmission"), n("ShaderNodeLayerWeight"), n("ShaderNodeMapRange")
    em.inputs[0].default_value, em.inputs[1].default_value = (0.45, 0.72, 1.0, 1), 0.9
    lw.inputs[0].default_value = 0.5
    mr.interpolation_type = "SMOOTHSTEP"
    mr.inputs[1].default_value, mr.inputs[2].default_value, mr.inputs[3].default_value, mr.inputs[4].default_value = 0.42, 0.02, 0.0, 0.75
    nt.links.new(lw.outputs["Facing"], mr.inputs[0])
    geo, mul = n("ShaderNodeNewGeometry"), n("ShaderNodeMath")
    mul.operation = "MULTIPLY"
    nt.links.new(mr.outputs[0], mul.inputs[0])
    lp, m2 = n("ShaderNodeLightPath"), n("ShaderNodeMath")      # seen by the camera only: not mirrored in the orb
    m2.operation = "MULTIPLY"
    nt.links.new(geo.outputs["Backfacing"], m2.inputs[0])
    nt.links.new(lp.outputs["Is Camera Ray"], m2.inputs[1])
    nt.links.new(m2.outputs[0], mul.inputs[1])
    nt.links.new(mul.outputs[0], mix.inputs[0])
    nt.links.new(tr.outputs[0], mix.inputs[1])
    nt.links.new(em.outputs[0], mix.inputs[2])
    nt.links.new(mix.outputs[0], out.inputs[0])
    return m


GLOW = glow()
GUNS = [horizon, smg, rifle, shotgun, sniper, heavy]
done = []
for fn in GUNS:
    if "only" in ARG and fn.__name__ not in ARG["only"]:
        continue
    g = fn()
    for o, ex in W.details([o for o in g.objs]):
        if o.modifiers:
            bc.apply_modifiers(o)
    W.join_details(W.details(g.objs))
    W.PENDING.clear()
    done.append(g)
    print("[blockout]", g.name, "built", len(g.objs), "parts,", R.tri_count(g.objs), "triangles", flush=True)
for name, c, rough in (("shell", (0.80, 0.785, 0.75), 0.38), ("frame", (0.030, 0.031, 0.035), 0.42), ("orb", (0.003, 0.003, 0.004), 0.06), ("steel", (0.09, 0.092, 0.10), 0.35)):
    p = next(n for n in M(name).node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    p.inputs["Base Color"].default_value, p.inputs["Roughness"].default_value = (*c, 1), rough
G.studio(0.26)
vs = bpy.context.scene.view_settings
vs.exposure = 0.55
looks = [i.identifier for i in vs.bl_rna.properties["look"].enum_items]
for k in ("AgX - Medium High Contrast", "Medium High Contrast"):
    try:
        vs.look = k
        break
    except TypeError:
        pass
nt = bpy.context.scene.world.node_tree
bg = next(n for n in nt.nodes if n.type == "BACKGROUND")
navy, lp, mx = nt.nodes.new("ShaderNodeBackground"), nt.nodes.new("ShaderNodeLightPath"), nt.nodes.new("ShaderNodeMixShader")
navy.inputs[0].default_value, navy.inputs[1].default_value = (0.0062, 0.0105, 0.024, 1), 1.0
nt.links.new(lp.outputs["Is Camera Ray"], mx.inputs[0])
nt.links.new(bg.outputs[0], mx.inputs[1])
nt.links.new(navy.outputs[0], mx.inputs[2])
nt.links.new(mx.outputs[0], next(n for n in nt.nodes if n.type == "OUTPUT_WORLD").inputs[0])
for g in done:
    bpy.context.view_layer.update()
    pts = [o.matrix_world @ v.co for o in g.objs if o.type == "MESH" for v in o.data.vertices]
    lo, hi = [min(p[i] for p in pts) for i in (1, 2)], [max(p[i] for p in pts) for i in (1, 2)]
    cy, cz, ln = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, max(hi[0] - lo[0], (hi[1] - lo[1]) * 1.9)
    print(f"[blockout] {g.name}: {(hi[0] - lo[0]) * 1000:.0f} mm long, {(hi[1] - lo[1]) * 1000:.0f} mm high", flush=True)
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.hide_render = o not in g.objs
    d = ln * 0.58 / math.tan(math.radians(9))
    views = {"side": ((-d, cy, cz), 18), "front": ((-ln * 1.15, cy - ln * 1.04, cz + ln * 0.36), 38), "back": ((-ln * 0.75, cy + ln * 1.0, cz + ln * 0.45), 42)}
    for v in ARG.get("views", ["side", "front"]):
        G.shoot(f"{OUT}/blk_{g.name}_{v}.png", views[v][0], (0, cy, cz), views[v][1], (1344, 768), 40)
sys.stdout.flush()
os._exit(0)
