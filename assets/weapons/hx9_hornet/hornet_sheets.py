"""The HORNET's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.28, 0.24, -0.12, 0.10)
TOP_BOX = (-0.22, 0.07, -0.03, 0.03)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def hornet(s, u, v, k, depth=-0.0003, paint=0):
    """The maker's mark: a striped hornet from above, k metres long, centred on (u, v)."""
    def put(pts, d, p):
        q = [(u + a * k, v + b * k) for a, b in pts]
        s.poly(q, d)
        if paint:
            s.poly(q, p, "p")
    abdomen = [(0.17 * math.sin(math.pi * t) ** 0.7 * sg, 0.08 - 0.58 * t)
               for sg, ts in ((1, range(0, 13)), (-1, range(12, -1, -1))) for t in [i / 12 for i in ts]]
    put(abdomen, depth, paint)
    for z in (-0.07, -0.20, -0.32):
        put([(-0.20, z), (0.0, z - 0.05), (0.20, z), (0.20, z - 0.045), (0.0, z - 0.095), (-0.20, z - 0.045)], 0.0, 0)
    put([(-0.11, 0.10), (0.11, 0.10), (0.13, 0.25), (0.0, 0.31), (-0.13, 0.25)], depth, paint)
    put([(-0.08, 0.33), (0.08, 0.33), (0.10, 0.43), (0.0, 0.50), (-0.10, 0.43)], depth, paint)
    for sg in (1, -1):
        put([(sg * 0.14, 0.22), (sg * 0.50, 0.02), (sg * 0.46, -0.10), (sg * 0.30, -0.08), (sg * 0.13, 0.13)], depth,
            paint)


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1

    def at(y0, y1):
        return y0 if left else y1
    # ---- upper
    s.groove([(-0.2190, 0.0285), (0.0740, 0.0285)], 0.0005, -0.00022)
    s.groove([(-0.2120, 0.0560), (-0.1300, 0.0560)], 0.0005, -0.0002)
    s.groove([(-0.1330, 0.0240), (-0.1330, 0.0730)], 0.0006, -0.0003)
    s.text(-0.2095, 0.0400, "HOT", 0.0030, 0, 225, anchor="mm")
    if left:
        s.text(-0.1130, 0.0545, "HX-9", 0.0110, -0.0003, 215, HEAVY, "lm")
        s.text(-0.0810, 0.0570, "SUBMACHINE GUN", 0.0025, -0.0002, 180, anchor="lm", spacing=0.0002)
        s.text(-0.0810, 0.0525, "CAL 9 x 19", 0.0023, -0.00018, 150, anchor="lm")
        s.text(-0.1130, 0.0405, "VESPER ARMS / VA-9 30552", 0.0022, -0.00018, 140, anchor="lm", spacing=0.0002)
        s.rrect(-0.0320, 0.0330, 0.0440, 0.0700, 0.003, -0.00022, line=0.0006)
        for i in range(7):
            s.groove([(-0.0240 + i * 0.0040, 0.0490), (-0.0200 + i * 0.0040, 0.0650)], 0.0016, -0.00034)
        s.screw(0.0270, 0.0650, 0.0016)
        s.screw(0.0270, 0.0490, 0.0016)
        s.text(-0.0170, 0.0345, "SAFE", 0.0020, -0.00018, 235, anchor="mm")
        s.text(0.0140, 0.0385, "SEMI", 0.0020, -0.00018, 235, anchor="mm")
        s.text(0.0140, 0.0335, "AUTO", 0.0020, -0.00018, 235, anchor="mm")
    else:
        s.text(-0.0750, 0.0520, "HX-9", 0.0090, -0.0003, 205, HEAVY, "mm")
        s.text(-0.0750, 0.0420, "CAL 9 x 19", 0.0022, -0.00018, 150, anchor="mm")
        s.text(-0.0150, 0.0250, "KEEP CLEAR", 0.0020, -0.00016, 150, anchor="mm")
        s.rrect(0.0120, 0.0360, 0.0340, 0.0690, 0.003, -0.00022, line=0.0006)
        s.text(0.0240, 0.0550, "LOT", 0.0024, -0.00016, 120, anchor="mm")
        s.text(0.0240, 0.0480, "9-C", 0.0024, -0.00016, 120, anchor="mm")
    # ---- lower and magazine well
    s.groove([(-0.1450, 0.0180), (0.0600, 0.0180)], 0.0005, -0.0002)
    hornet(s, at(-0.1130, -0.0830), -0.0300, 0.0230, -0.0003, 210)
    s.text(at(-0.1235, -0.0700), 0.0010, "HORNET", 0.0088, -0.0003, 215, HEAVY)
    s.text(at(-0.1235, -0.0700), -0.0085, "VESPER ARMS", 0.0023, -0.0002, 170, spacing=0.0002)
    s.groove([(-0.1225, -0.0510), (-0.0690, -0.0510)], 0.0006, -0.00026)
    s.ribs(-0.1200, -0.0710, -0.0600, -0.0545, 0.0044, 0.0014, -0.0003, along="v")
    s.text(-0.0750, -0.0350, "9", 0.0050, -0.00022, 130, anchor="mm")
    s.groove([(-0.0400, 0.0120), (0.0420, 0.0120)], 0.0004, -0.00018)
    s.screw(0.0640, 0.0160, 0.0018)
    # ---- stock adapter
    s.screw(0.0770, 0.0680, 0.0024)
    s.screw(0.0770, 0.0230, 0.0024)
    s.text(0.0770, 0.0455, "HX", 0.0050, -0.00026, 90, HEAVY, "mm")
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def top():
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.210, 0.058
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        if i % 2 == 0:
            s.text(0.0, -(mid + (i + 0.5 - (n - 1) / 2) * 0.010), f"{n - 1 - i}", 0.0019, -0.00014, 185, anchor="mm")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


def mag(cap, length, left):
    s = Side((-0.13, -0.07, -0.25, 0.03), flip=not left)
    yf, zt = -0.1160, 0.022
    z = zt - 0.098
    while z > zt - length + 0.018:
        s.groove([(yf + 0.0080, z), (yf + 0.0128, z - 0.0015)], 0.0018, -0.00026)
        s.groove([(yf + 0.0232, z - 0.0015), (yf + 0.0280, z)], 0.0018, -0.00026)
        z -= 0.0058
    s.text(yf + 0.0105, zt - 0.0910, f"{cap}", 0.0034, -0.00022, 170, anchor="mm")
    s.text(yf + 0.0258, zt - 0.0910, "9", 0.0034, -0.00022, 170, anchor="mm")
    s.save(os.path.join(OUT, f"sheet_mag_{cap}_{'left' if left else 'right'}.png"))


os.makedirs(OUT, exist_ok=True)
for lf in (True, False):
    side(lf)
    mag(30, 0.184, lf)
    mag(45, 0.250, lf)
top()
