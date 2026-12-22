"""The MASTIFF's and the WREN's drawn side sheets: engravings, seams and painted marks (run with system Python)."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.27, 0.09, -0.15, 0.08)
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def paw(s, u, v, k, depth=-0.0003, paint=0):
    """The MASTIFF's mark: a paw print, k metres wide, centred on (u, v)."""
    def oval(a, b, ra, rb, turn=0.0):
        pts = []
        for i in range(20):
            t = 2 * math.pi * i / 20
            x, y = ra * math.cos(t), rb * math.sin(t)
            pts.append((u + (a + x * math.cos(turn) - y * math.sin(turn)) * k,
                        v + (b + x * math.sin(turn) + y * math.cos(turn)) * k))
        s.poly(pts, depth)
        if paint:
            s.poly(pts, paint, "p")
    oval(0.0, -0.20, 0.27, 0.20)
    oval(-0.17, -0.28, 0.13, 0.13)
    oval(0.17, -0.28, 0.13, 0.13)
    for a, b, t in ((-0.40, 0.08, 0.35), (-0.15, 0.27, 0.10), (0.15, 0.27, -0.10), (0.40, 0.08, -0.35)):
        oval(a, b, 0.095, 0.15, t)


def wren(s, u, v, k, m, depth=-0.0003, paint=0):
    """The WREN's mark: a small round bird with a cocked tail, k metres long, looking to the muzzle."""
    pts = [(-0.50, 0.16), (-0.34, 0.24), (-0.22, 0.32), (-0.08, 0.26), (0.10, 0.12), (0.22, 0.16), (0.34, 0.50),
           (0.46, 0.46), (0.36, 0.06), (0.22, -0.16), (0.0, -0.28), (-0.20, -0.20), (-0.32, 0.0), (-0.34, 0.14)]
    q = [(u + m * a * k, v + b * k) for a, b in pts]
    s.poly(q, depth)
    if paint:
        s.poly(q, paint, "p")
    s.disc(u - m * 0.23 * k, v + 0.20 * k, 0.035 * k, 0.0)
    if paint:
        s.disc(u - m * 0.23 * k, v + 0.20 * k, 0.035 * k, 0, "p")
    for a in (-0.06, 0.06):
        s.groove([(u + m * a * k, v - 0.24 * k), (u + m * (a - 0.02) * k, v - 0.46 * k)], 0.04 * k, depth)


def mastiff(left):
    s = Side(BOX, flip=not left)

    def at(y0, y1):
        return y0 if left else y1
    # slide
    s.groove([(-0.2000, 0.0605), (0.0450, 0.0605)], 0.0004, -0.00016)
    s.groove([(-0.1960, 0.0200), (-0.1960, 0.0600)], 0.0006, -0.0003)
    if left:
        paw(s, -0.1830, 0.0490, 0.0125, -0.0003, 200)
        s.text(-0.1730, 0.0490, "MASTIFF", 0.0110, -0.00034, 210, HEAVY, "lm")
        s.text(-0.1200, 0.0520, "HC-50 HAND CANNON", 0.0030, -0.0002, 190, anchor="lm", spacing=0.0002)
        s.text(-0.1200, 0.0465, "CAL .50 / IRONHOUND", 0.0025, -0.0002, 170, anchor="lm", spacing=0.0002)
        s.text(-0.0400, 0.0490, "IH-50 0231", 0.0028, -0.0002, 170, anchor="mm", spacing=0.0002)
    else:
        paw(s, -0.1000, 0.0490, 0.0125, -0.0003, 200)
        s.text(-0.1100, 0.0490, "HC-50", 0.0110, -0.00034, 210, HEAVY, "lm")
        s.text(-0.1480, 0.0520, "CAL .50", 0.0030, -0.0002, 190, anchor="lm", spacing=0.0002)
        s.text(-0.1480, 0.0465, "IRONHOUND", 0.0027, -0.0002, 170, anchor="lm", spacing=0.0002)
        s.text(-0.0520, 0.0375, "KEEP CLEAR", 0.0020, -0.00016, 150, anchor="mm")
    # dust cover
    s.groove([(-0.1300, 0.0130), (0.0400, 0.0130)], 0.0005, -0.0002)
    s.text(-0.1130, 0.0030, "READ THE MANUAL. REALLY.", 0.0021, -0.00017, 150, anchor="mm", spacing=0.0001)
    s.text(-0.1130, -0.0040, "FRAME 0231", 0.0024, -0.00018, 130, anchor="mm", spacing=0.0002)
    s.ribs(-0.1320, -0.0940, -0.0150, -0.0090, 0.0042, 0.0014, -0.0003, along="v")
    # grip panel: diamond ring round the screws
    for y, z in ((0.022, -0.030), (0.034, -0.084)):
        s.disc(y, z, 0.0062, -0.0002)
    save(s, "mastiff", left)


def wren_side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1
    # slide
    if left:
        wren(s, -0.1210, 0.0315, 0.0090, m, -0.00028, 220)
        s.text(-0.1130, 0.0315, "WREN", 0.0064, -0.00028, 220, HEAVY, "lm")
        s.text(-0.0890, 0.0333, "FP-57 LIGHT PISTOL", 0.0021, -0.00018, 190, anchor="lm", spacing=0.0001)
        s.text(-0.0890, 0.0297, "CAL 5.7 x 28", 0.0020, -0.00018, 170, anchor="lm", spacing=0.0001)
        s.text(-0.0350, 0.0315, "SB 41907", 0.0024, -0.00018, 170, anchor="mm", spacing=0.0001)
    else:
        wren(s, -0.0770, 0.0315, 0.0090, m, -0.00028, 220)
        s.text(-0.0850, 0.0315, "FP-57", 0.0064, -0.00028, 220, HEAVY, "lm")
        s.text(-0.1060, 0.0315, "CAL 5.7", 0.0024, -0.00018, 180, anchor="lm", spacing=0.0001)
    s.groove([(-0.1380, 0.0275), (-0.0180, 0.0275)], 0.0003, -0.00014)
    s.groove([(-0.1400, 0.0180), (-0.0180, 0.0180)], 0.0004, -0.00016)
    # frame and shroud
    s.text(-0.1200, 0.0035, "SONGBIRD", 0.0052, -0.00026, 200, HEAVY, "mm", spacing=0.0004)
    s.groove([(-0.1500, -0.0040), (-0.0880, -0.0040)], 0.0005, -0.0002)
    s.groove([(-0.1500, 0.0110), (0.0200, 0.0110)], 0.0005, -0.0002)
    s.text(-0.1700, 0.0335, "57", 0.0062, -0.00028, 200, HEAVY, "mm")
    s.screw(-0.1530, 0.0035, 0.0016)
    s.screw(-0.0840, 0.0035, 0.0016)
    s.groove([(-0.0070, -0.0160), (0.0400, -0.0160)], 0.0004, -0.00016)
    save(s, "wren", left)


def save(s, gun, left):
    folder = {"mastiff": "hc50_mastiff", "wren": "fp57_wren"}[gun]
    out = os.path.join(HERE, "..", folder, "textures")
    os.makedirs(out, exist_ok=True)
    s.save(os.path.join(out, f"sheet_{'left' if left else 'right'}.png"))


for lf in (True, False):
    mastiff(lf)
    wren_side(lf)
