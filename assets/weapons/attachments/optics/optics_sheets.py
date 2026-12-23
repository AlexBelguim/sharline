"""The other sights' drawn sheets (seams, screws, scales, engravings) for build_optics2.py. System Python.
Mount space, metres: side views are (y, z), the rear view (x, z), the top view (x, y)."""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "gunlib"))
from sheets import Side  # noqa: E402

OUT = os.path.join(HERE, "textures", "rework")
os.makedirs(OUT, exist_ok=True)
EB = "BarlowCondensed-ExtraBold.ttf"

# id -> (y0, y1, z0, z1, half width) of the sheets; build_optics2.py reads the same table
BOXES = {
    "optic_reddot": (-0.030, 0.030, -0.010, 0.070, 0.030),
    "optic_pistol_dot": (-0.030, 0.030, -0.010, 0.040, 0.020),
    "optic_projector": (-0.045, 0.045, -0.010, 0.035, 0.030),
    "optic_1_3x": (-0.080, 0.070, -0.010, 0.095, 0.045),
    "optic_2x": (-0.060, 0.045, -0.010, 0.085, 0.032),
    "optic_3x": (-0.085, 0.060, -0.010, 0.090, 0.040),
    "optic_4x": (-0.125, 0.110, -0.010, 0.085, 0.040),
    "optic_sniper": (-0.250, 0.150, -0.010, 0.105, 0.045),
    "optic_thermal": (-0.110, 0.100, -0.010, 0.105, 0.050),
}


class Set:
    """The four views of one sight."""

    def __init__(self, oid):
        self.oid = oid
        y0, y1, z0, z1, hw = BOXES[oid]
        self.left, self.right = Side((y0, y1, z0, z1)), Side((y0, y1, z0, z1), flip=True)
        self.rear = Side((-hw, hw, z0, z1), flip=True)
        self.top = Side((-hw, hw, y0, y1))

    @property
    def sides(self):
        return self.left, self.right

    def save(self):
        k = os.path.join(OUT, self.oid.replace("optic_", ""))
        self.left.save(k + "_left.png")
        self.right.save(k + "_right.png")
        self.rear.save(k + "_rear.png")
        self.top.save(k + "_top.png", as_top=True)


def scale(s, u0, u1, v, n, long=5, h=0.0012, w=0.00022, numbers=(), up=True, size=0.0016):
    """A row of painted index marks from u0 to u1 standing on v, every `long`th one longer, numbers over those."""
    sg = 1 if up else -1
    for k in range(n + 1):
        u = u0 + (u1 - u0) * k / n
        big = k % long == 0
        t = h * (1.7 if big else 1.0)
        s.poly([(u - w, v), (u + w, v), (u + w, v + sg * t), (u - w, v + sg * t)], 220, "p")
        if big and k // long < len(numbers):
            s.text(u, v + sg * (t + size * 0.75), numbers[k // long], size, 0, 220, anchor="mm")


def chips(s, path, n, seed, size=0.0009, off=0.0006):
    """Paint knocked off along a path: ragged dark flakes, a few larger ones among many small."""
    rng = random.Random(seed)
    for _ in range(n):
        k = rng.randrange(len(path) - 1)
        t = rng.random()
        (u0, v0), (u1, v1) = path[k], path[k + 1]
        u = u0 + (u1 - u0) * t + rng.gauss(0, off)
        v = v0 + (v1 - v0) * t + rng.gauss(0, off)
        r = size * min(rng.lognormvariate(-0.7, 0.75), 2.6)
        a0, st = rng.random() * 6.28, rng.uniform(0.5, 1.0)
        pts = []
        for i in range(9):
            a = 6.283 * i / 9
            q = r * rng.uniform(0.55, 1.1)
            x, y = q * math.cos(a), q * math.sin(a) * st
            pts.append((u + x * math.cos(a0) - y * math.sin(a0), v + x * math.sin(a0) + y * math.cos(a0)))
        s.poly(pts, -0.00005)
        s.poly(pts, 235, "p")


def arrow(s, u, v, r, turn=1):
    """A painted turning arrow: a bar with a head."""
    s.poly([(u - r, v - r * 0.12), (u + r * 0.5, v - r * 0.12), (u + r * 0.5, v + r * 0.12), (u - r, v + r * 0.12)]
           if turn > 0 else
           [(u + r, v - r * 0.12), (u - r * 0.5, v - r * 0.12), (u - r * 0.5, v + r * 0.12), (u + r, v + r * 0.12)],
           210, "p")
    e = turn * r
    s.poly([(u + e * 0.4, v - r * 0.42), (u + e, v), (u + e * 0.4, v + r * 0.42)], 210, "p")


def reddot():
    S = Set("optic_reddot")
    for s in S.sides:
        s.screw(-0.0105, 0.0335, 0.0012)
        s.groove([(-0.0168, 0.0252), (0.0080, 0.0252)], 0.0004, -0.00022)
        s.text(-0.0105, 0.0490, "R1", 0.0040, -0.00024, 190, EB, "mm")
        s.rrect(-0.0137, -0.0072, 0.0370, 0.0590, 0.0014, -0.00016, line=0.0004)
        s.text(-0.0020, 0.0065, "SL 2208", 0.0015, -0.00013, 130, anchor="mm")
    S.left.text(0.0060, 0.0292, "+/-", 0.0013, 0, 200, anchor="mm")
    S.rear.rrect(-0.0176, 0.0176, 0.0349, 0.0631, 0.0050, -0.00010, line=0.0003)
    S.rear.text(0.0, 0.0268, "SHORELINE", 0.0018, -0.00014, 170, anchor="mm", spacing=0.0002)
    S.top.text(-0.0100, 0.0050, "U", 0.0014, -0.00012, 190, anchor="mm")
    S.save()


def pistol():
    S = Set("optic_pistol_dot")
    for s in S.sides:
        s.groove([(-0.0165, 0.0030), (0.0165, 0.0030)], 0.00035, -0.0002)
        s.text(-0.0125, 0.0165, "P1", 0.0028, -0.0002, 190, EB, "mm")
    S.rear.rrect(-0.0118, 0.0118, 0.0085, 0.0280, 0.0030, -0.00009, line=0.00025)
    S.rear.text(0.0, 0.0048, "SHORELINE", 0.0013, -0.00012, 170, anchor="mm", spacing=0.0001)
    S.top.screw(0.0070, 0.0120, 0.0012)
    S.top.screw(-0.0070, 0.0120, 0.0012)
    S.save()


def projector():
    S = Set("optic_projector")
    for s in S.sides:
        s.rrect(-0.0230, -0.0010, 0.0140, 0.0205, 0.0012, -0.00018, line=0.0004)
        s.screw(-0.0215, 0.0088, 0.0012)
        s.screw(0.0260, 0.0088, 0.0012)
        s.text(0.0060, 0.0088, "SL 0117", 0.0015, -0.00013, 140, anchor="mm")
    S.right.text(-0.0120, 0.0172, "X1", 0.0040, -0.00024, 200, EB, "mm")
    S.left.text(0.0000, 0.0168, "+ -", 0.0016, 0, 200, anchor="mm")
    S.rear.text(0.0, 0.0168, "PWR", 0.0014, 0, 200, anchor="mm")
    S.rear.screw(0.0125, 0.0100, 0.0011)
    S.rear.screw(-0.0125, 0.0100, 0.0011)
    S.top.text(0.0085, 0.0225, "LASER", 0.0015, 0, 215, anchor="mm")
    S.top.text(-0.0085, 0.0225, "CLASS 1", 0.0015, 0, 200, anchor="mm")
    S.save()


def var():
    """The 1-3x: a painted housing (y -0.040..0.036, z 0.020..0.080), round its axis at z 0.050."""
    S = Set("optic_1_3x")
    for s in S.sides:
        s.groove([(-0.0395, 0.0262), (0.0355, 0.0262)], 0.0005, -0.00026)
        s.groove([(0.0190, 0.0262), (0.0190, 0.0800)], 0.0005, -0.00026)
        for y, z in ((-0.0355, 0.0310), (-0.0355, 0.0690), (0.0145, 0.0310), (0.0145, 0.0690)):
            s.screw(y, z, 0.0017)
        s.ribs(0.0225, 0.0325, 0.0400, 0.0600, 0.0028, 0.0012, -0.00030)
        s.text(-0.0100, 0.0222, "SL 1303", 0.0018, -0.00014, 150, anchor="mm")
    S.right.text(-0.0325, 0.0480, "V3", 0.0070, 0, 215, EB, "mm")
    S.right.text(-0.0100, 0.0310, "1-3x VARIABLE", 0.0019, -0.00013, 200, anchor="mm")
    S.left.text(-0.0100, 0.0692, "SHORELINE OPTICS", 0.0026, -0.00018, 200, anchor="mm", spacing=0.0003)
    S.left.poly([(-0.0365, 0.0365), (-0.0345, 0.0365), (-0.0305, 0.0420), (-0.0325, 0.0420)], 200, "p")
    S.left.poly([(-0.0330, 0.0365), (-0.0310, 0.0365), (-0.0270, 0.0420), (-0.0290, 0.0420)], 200, "p")
    r = S.rear
    r.rrect(-0.0222, 0.0222, 0.0215, 0.0785, 0.0080, -0.00014, line=0.0004)
    for x, z in ((0.0190, 0.0735), (-0.0190, 0.0735), (0.0190, 0.0262), (-0.0190, 0.0262)):
        r.screw(x, z, 0.0014)
    r.text(0.0125, 0.0222, "M", 0.0014, 0, 215, anchor="mm")
    r.text(-0.0125, 0.0222, "LUM", 0.0014, 0, 215, anchor="mm")
    # carried for years: flakes along the housing's edges, where hands and door frames meet it
    edge = [(-0.0238, 0.029), (-0.0238, 0.071), (-0.0205, 0.0770), (-0.0145, 0.0797), (0.0145, 0.0797), (0.0205, 0.0770),
            (0.0238, 0.071), (0.0238, 0.029), (0.0205, 0.0230), (0.0145, 0.0203), (-0.0145, 0.0203), (-0.0205, 0.0230),
            (-0.0238, 0.029)]
    chips(r, edge, 210, 3)
    chips(r, [(0.012, 0.072), (0.021, 0.060)], 14, 5, 0.0007, 0.0020)
    for s, k in ((S.left, 11), (S.right, 12)):
        chips(s, [(0.0355, 0.028), (0.0355, 0.072)], 60, k)
        chips(s, [(-0.0395, 0.030), (-0.0395, 0.068)], 60, k + 10)
        chips(s, [(-0.0265, 0.0365), (-0.0265, 0.0635), (0.0062, 0.0635), (0.0062, 0.0365), (-0.0265, 0.0365)], 60, k + 20, 0.0007)
        chips(s, [(-0.03, 0.0212), (0.034, 0.0212)], 30, k + 30)
    t = S.top
    chips(t, [(-0.0140, 0.0355), (0.0140, 0.0355)], 40, 41)
    chips(t, [(-0.0140, -0.0285), (0.0140, -0.0285)], 40, 42)
    t.rrect(-0.0130, 0.0130, -0.0360, -0.0020, 0.0022, -0.00020, line=0.00045)
    t.text(0.0, 0.0060, "UP", 0.0018, -0.00014, 200, anchor="mm")
    t.ribs(-0.0110, 0.0110, 0.0225, 0.0325, 0.0028, 0.0012, -0.0003)
    S.save()


def simple():
    """The fixed 2x: a cast olive housing (y -0.0215..0.0190, z 0.022..0.0725), worn hard."""
    S = Set("optic_2x")
    for s in S.sides:
        s.groove([(-0.0205, 0.0255), (0.0185, 0.0255)], 0.0005, -0.00024)
        s.groove([(-0.0130, 0.0655), (0.0185, 0.0655)], 0.0005, -0.00024)
        s.text(0.0000, 0.0085, "SL 0201", 0.0017, -0.00014, 140, anchor="mm")
    S.right.text(-0.0010, 0.0320, "2x FIXED", 0.0036, 0, 210, EB, "mm")
    S.left.text(-0.0010, 0.0320, "SHORELINE", 0.0032, 0, 205, EB, "mm", spacing=0.0002)
    S.left.text(-0.0105, 0.0608, "BAT", 0.0016, -0.00012, 200, anchor="mm")
    S.top.text(0.0, -0.0080, "UP", 0.0018, -0.00014, 200, anchor="mm")
    for s, k in ((S.left, 61), (S.right, 62)):
        chips(s, [(0.0180, 0.026), (0.0180, 0.070)], 40, k)
        chips(s, [(-0.0205, 0.032), (-0.0205, 0.064), (-0.0060, 0.0715), (0.0180, 0.0715)], 45, k + 10)
        chips(s, [(-0.0150, 0.0230), (0.0180, 0.0230)], 40, k + 20)
        chips(s, [(-0.0150, 0.0272), (0.0128, 0.0272), (0.0128, 0.0368), (-0.0150, 0.0368)], 30, k + 30, 0.0006)
    r = S.rear
    chips(r, [(-0.0190, 0.030), (-0.0190, 0.063), (-0.0135, 0.0700), (0.0135, 0.0700), (0.0190, 0.063), (0.0190, 0.030),
              (0.0135, 0.0240), (-0.0135, 0.0240)], 95, 63)
    chips(S.top, [(-0.0140, 0.0180), (0.0140, 0.0180)], 40, 64)
    chips(S.top, [(-0.0140, -0.0060), (0.0140, -0.0060)], 40, 65)
    S.save()


def prism():
    S = Set("optic_3x")
    for s in S.sides:
        for y, z in ((-0.0215, 0.0270), (0.0205, 0.0270), (-0.0215, 0.0640)):
            s.screw(y, z, 0.0016)
        s.groove([(-0.0250, 0.0232), (0.0240, 0.0232)], 0.0005, -0.00026)
        s.text(0.0000, 0.0085, "SL 3012", 0.0017, -0.00014, 140, anchor="mm")
        s.ribs(-0.0480, -0.0400, 0.0440, 0.0560, 0.0024, 0.0008, -0.0002, along="v")
        s.poly([(-0.0600, 0.0495), (-0.0560, 0.0495), (-0.0560, 0.0505), (-0.0600, 0.0505)], 210, "p")
    S.right.text(-0.0155, 0.0450, "P3", 0.0052, -0.00026, 205, EB, "mm")
    S.left.text(-0.0170, 0.0415, "3x", 0.0036, -0.00022, 205, EB, "mm")
    scale(S.left, -0.0050, 0.0130, 0.0640, 10, 5, 0.0010, numbers=("0", "5", "NV"))
    r = S.rear
    r.text(0.0, 0.0272, "SHORELINE", 0.0020, -0.00015, 180, anchor="mm", spacing=0.0002)
    scale(r, -0.0062, 0.0062, 0.0775, 8, 4, 0.0010)
    S.top.text(0.0, 0.0130, "UP", 0.0018, -0.00014, 200, anchor="mm")
    S.save()


def dmr():
    S = Set("optic_4x")
    for s in S.sides:
        s.text(-0.0830, 0.0425, "D4", 0.0062, 0, 205, EB, "mm")
        s.text(-0.0690, 0.0425, "4x32", 0.0026, 0, 190, anchor="mm")
        s.groove([(0.0055, 0.0290), (0.0055, 0.0560)], 0.0004, -0.0002)
        s.text(0.0240, 0.0090, "SL 4032", 0.0017, -0.00014, 140, anchor="mm")
        scale(s, -0.0165, -0.0035, 0.0625, 10, 5, 0.0009)
    for y in (0.0660, 0.0740):
        for s in S.sides:
            s.poly([(y - 0.0002, 0.0390), (y + 0.0002, 0.0390), (y + 0.0002, 0.0450), (y - 0.0002, 0.0450)], 190, "p")
    scale(S.rear, -0.0060, 0.0060, 0.0625, 8, 4, 0.0010, numbers=("", "0", ""))
    S.top.text(0.0, 0.0010, "UP", 0.0018, -0.00014, 200, anchor="mm")
    S.top.text(0.0, -0.0700, "SHORELINE OPTICS", 0.0022, 0, 190, anchor="mm")
    S.save()


def sniper():
    S = Set("optic_sniper")
    for s in S.sides:
        s.text(-0.1530, 0.0405, "SL12", 0.0090, 0, 210, EB, "mm")
        s.text(-0.2080, 0.0405, "SHORELINE", 0.0042, 0, 170, anchor="mm", spacing=0.0006)
        s.screw(-0.0230, 0.0300, 0.0018)
        s.screw(0.0230, 0.0300, 0.0018)
        s.screw(-0.0230, 0.0510, 0.0018)
        s.screw(0.0230, 0.0510, 0.0018)
        scale(s, 0.0890, 0.0955, 0.0370, 1, 1, 0.0008)
        # elevation scale round the turret's collar
        scale(s, -0.0110, 0.0110, 0.0633, 14, 5, 0.0010, numbers=("2", "3", "4"))
    S.right.text(-0.1530, 0.0320, "6-12x50 FFP", 0.0028, 0, 190, anchor="mm")
    S.left.text(-0.1530, 0.0320, "MIL 0.1", 0.0028, 0, 190, anchor="mm")
    S.left.text(0.0, 0.0250, "FOCUS", 0.0018, -0.00014, 190, anchor="mm")
    S.right.text(0.0, 0.0225, "R", 0.0022, -0.00014, 200, anchor="mm")
    arrow(S.right, 0.0, 0.0195, 0.0040)
    r = S.rear
    scale(r, -0.0135, 0.0135, 0.0633, 16, 4, 0.0012, numbers=("8", "9", "0", "1", "2"), size=0.0022)
    scale(r, 0.0290, 0.0440, 0.0405, 6, 3, 0.0010)
    r.text(0.0, 0.0672 + 0.0060, "UP", 0.0024, 0, 210, anchor="mm")
    t = S.top
    t.text(0.0, 0.1190, "6  8  10  12", 0.0030, 0, 215, anchor="mm")
    t.poly([(-0.0008, 0.0900), (0.0008, 0.0900), (0.0, 0.0935)], 220, "p")
    t.text(0.0, -0.1530, "SHORELINE OPTICS", 0.0030, 0, 170, anchor="mm")
    S.save()


def thermal():
    S = Set("optic_thermal")
    for s in S.sides:
        s.groove([(-0.0495, 0.0245), (0.0610, 0.0245)], 0.0005, -0.00026)
        for y, z in ((-0.0450, 0.0300), (0.0560, 0.0300), (-0.0450, 0.0780), (0.0560, 0.0780), (0.0150, 0.0300)):
            s.screw(y, z, 0.0018)
        s.text(-0.0800, 0.0690, "SL T8", 0.0030, 0, 180, EB, "mm")
    S.right.text(0.0400, 0.0600, "T8", 0.0090, 0, 210, EB, "mm")
    S.right.text(0.0400, 0.0520, "THERMAL 2-8x", 0.0024, 0, 195, anchor="mm")
    S.right.rrect(0.0270, 0.0530, 0.0365, 0.0465, 0.0010, 190, layer="p")
    S.right.text(0.0400, 0.0435, "640 x 480  50 Hz", 0.0018, 0, 0, anchor="mm")
    S.left.text(-0.0100, 0.0690, "SHORELINE", 0.0044, -0.00022, 200, anchor="mm", spacing=0.0005)
    S.left.text(-0.0080, 0.0420, "2x CR123  3V", 0.0020, 0, 200, anchor="mm")
    S.left.text(-0.0350, 0.0420, "+", 0.0030, 0, 200, anchor="mm")
    r = S.rear
    r.rrect(-0.0265, 0.0265, 0.0215, 0.0865, 0.0080, -0.00016, line=0.0005)
    r.text(0.0185, 0.0735, "STAT", 0.0014, 0, 200, anchor="mm")
    for x, z in ((-0.0215, 0.0790), (0.0225, 0.0260), (-0.0225, 0.0260)):
        r.screw(x, z, 0.0016)
    t = S.top
    for y, k in ((-0.0200, "W/B"), (-0.0060, "NUC"), (0.0080, "GAIN")):
        t.text(0.0125, y, k, 0.0019, 0, 210, anchor="lm")
    S.save()


def lenses():
    """What a coated lens shows from outside: a dark barrel behind it, rings of the glass groups, a coloured sheen."""
    import numpy as np
    from PIL import Image
    n = 512
    y, x = np.mgrid[0:n, 0:n] / (n - 1) * 2 - 1
    r = np.hypot(x, y)
    for name, sheen, sheen2, deep in (("objective", (0.10, 0.34, 0.30), (0.30, 0.08, 0.34), 0.62),
                                      ("ocular", (0.06, 0.16, 0.30), (0.10, 0.08, 0.26), 0.74)):
        im = np.zeros((n, n, 3)) + 0.010
        for rr, w, k in ((0.93, 0.03, 0.05), (deep, 0.02, 0.06), (deep * 0.7, 0.015, 0.035)):
            im += (k * np.exp(-((r - rr) / w) ** 2) * (0.35 + 0.65 * np.clip(0.5 - y * 0.6 - x * 0.3, 0, 1)))[..., None]
        a = np.hypot(x + 0.30, y + 0.34)
        im += np.asarray(sheen) * (0.55 * np.exp(-((a - 0.42) / 0.17) ** 2) * np.clip(-(x + y) * 0.9 + 0.35, 0, 1))[..., None]
        b = np.hypot(x - 0.26, y - 0.30)
        im += np.asarray(sheen2) * (0.60 * np.exp(-((b - 0.36) / 0.20) ** 2) * np.clip((x + y) * 0.8 + 0.25, 0, 1))[..., None]
        im *= np.clip((1.0 - r) / 0.05, 0.15, 1)[..., None]
        out = (np.clip(im, 0, 1) ** (1 / 2.2) * 255).astype(np.uint8)
        Image.fromarray(out).save(os.path.join(OUT, f"lens_{name}.png"))


if __name__ == "__main__":
    lenses()
    want = sys.argv[1:]
    for oid, f in dict(reddot=reddot, pistol_dot=pistol, projector=projector, optic_1_3x=var, optic_2x=simple, optic_3x=prism,
                       optic_4x=dmr, sniper=sniper, thermal=thermal).items():
        if not want or oid.replace("optic_", "") in want:
            f()
