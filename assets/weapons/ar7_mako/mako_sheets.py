"""The MAKO's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.60, 0.30, -0.20, 0.10)
TOP_BOX = (-0.60, 0.30, -0.03, 0.03)
MAG_BOX = (-0.26, -0.06, -0.26, 0.02)
OUT = os.path.join(HERE, "textures")
SLOT_Y = [-0.462 + 0.032 * k for k in range(9)]


def fin(s, u, v, k, m, depth=-0.00026, paint=0):
    """The maker's mark: a shark fin over two waves. m mirrors it so it always swims to the muzzle."""
    f = [(0.0, 0.0), (1.05, 0.0), (0.80, 0.30), (0.70, 0.62), (0.74, 1.0), (0.36, 0.72), (0.12, 0.34)]
    pts = [(u + m * a * k, v + b * k) for a, b in f]
    if depth:
        s.poly(pts, depth)
    if paint:
        s.poly(pts, paint, "p")
    for i in range(2):
        z = v - (0.16 + 0.17 * i) * k
        s.groove([(u - m * 0.12 * k, z), (u + m * (1.15 - 0.2 * i) * k, z)], 0.07 * k, depth)


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1          # reading direction in y
    # ---- handguard: slot numbers, a seam round the clamp, warning at the front
    for k, y in enumerate(SLOT_Y):
        s.text(y, 0.04775, f"{9 - k}", 0.0022, -0.00016, 120, anchor="mm")
    s.groove([(-0.1905, 0.018), (-0.1905, 0.074)], 0.0006, -0.00030)
    s.groove([(-0.1905, 0.0560), (-0.1690, 0.0560)], 0.0005, -0.00022)
    s.groove([(-0.4950, 0.0665), (-0.1920, 0.0665)], 0.0004, -0.00016)
    s.text(-0.484, 0.0605, "HOT", 0.0030, 0, 235, anchor="mm")
    s.poly([(-0.4875, 0.0540), (-0.4805, 0.0540), (-0.4840, 0.0580)], 215, "p")
    # ---- upper receiver
    s.groove([(-0.168, 0.0688), (0.016, 0.0688)], 0.0005, -0.0002)
    if left:
        s.text(-0.128, 0.0570, "AR-7", 0.0050, -0.00026, 150, anchor="lm")
        s.text(-0.1135, 0.0587, "CAL 5.56", 0.0021, -0.00018, 170, anchor="lm")
        s.text(-0.1135, 0.0553, "BARREL 14.5 / GAS MID", 0.0016, -0.00014, 120, anchor="lm")
        for i in range(9):
            s.groove([(-0.0640 + i * 0.0026, 0.0535), (-0.0640 + i * 0.0026, 0.0605)], 0.0009, -0.0003)
        s.rrect(-0.0240, 0.0060, 0.0510, 0.0640, 0.002, -0.0002, line=0.0005)
        s.screw(-0.0205, 0.0605, 0.0013)
        s.screw(0.0025, 0.0535, 0.0013)
    else:
        s.text(-0.060, 0.0592, "5.56", 0.0030, -0.00018, 150, anchor="mm")
        s.groove([(-0.150, 0.0510), (-0.0970, 0.0510)], 0.0005, -0.0002)
        s.text(-0.1230, 0.0590, "UPPER-B2 0714", 0.0018, -0.00014, 120, anchor="mm")
        s.rrect(-0.1470, -0.0990, 0.0545, 0.0635, 0.0016, -0.0002, line=0.0004)
    # ---- lower receiver: magwell billboard, serial, selector marks
    if left:
        fin(s, -0.1435, -0.0075, 0.0095, m, -0.00030, 205)
        s.text(-0.1310, -0.0025, "MAKO", 0.0070, -0.00030, 215, "BarlowCondensed-ExtraBold.ttf", "lm")
        s.text(-0.1310, -0.0088, "SHORELINE ARMS", 0.0020, -0.00018, 170, anchor="lm", spacing=0.0002)
        s.text(-0.1435, -0.0165, "SL-07 21946", 0.0026, -0.00020, 130, anchor="lm", spacing=0.0002)
        # selector: hub at y 0.006, z 0.0125
        s.text(-0.0215, 0.0125, "SAFE", 0.0019, -0.00018, 235, anchor="mm")
        s.text(0.0060, 0.0215, "SEMI", 0.0019, -0.00018, 235, anchor="mm")
        s.text(0.0225, 0.0100, "AUTO", 0.0019, -0.00018, 235, anchor="mm")
        s.rrect(-0.0540, -0.0270, 0.0020, 0.0210, 0.0022, -0.00022, line=0.0005)
        s.text(-0.0405, 0.0060, "LOT 88-C", 0.0016, -0.00014, 110, anchor="mm")
    else:
        fin(s, -0.1005, -0.0095, 0.0110, m, -0.00030, 205)
        s.text(-0.1170, -0.0045, "AR-7", 0.0085, -0.00030, 215, "BarlowCondensed-ExtraBold.ttf", "lm")
        s.text(-0.1000, -0.0165, "MULTI / 5.56", 0.0024, -0.0002, 130, anchor="lm", spacing=0.0002)
        s.rrect(-0.0560, -0.0040, 0.0040, 0.0200, 0.0024, -0.00022, line=0.0005)
        s.text(-0.0300, 0.0165, "SHORELINE ARMS", 0.0018, -0.00016, 130, anchor="mm", spacing=0.0002)
        s.text(-0.0300, 0.0078, "PROPERTY OF THE LINE", 0.0014, -0.00013, 90, anchor="mm")
        s.disc(-0.0720, 0.0090, 0.0078, -0.00012)
    s.groove([(-0.158, 0.0225), (-0.084, 0.0225)], 0.0004, -0.00016)
    # ---- grip: mould seam and a small maker's plate in the stipple
    s.groove([(0.004, -0.010), (0.034, -0.0145)], 0.0005, -0.0002)
    # ---- stock: seams, a sculpted long pocket, position marks
    s.groove([(0.1100, 0.0400), (0.1560, 0.0400), (0.1640, 0.0330), (0.2440, 0.0330)], 0.0007, -0.00032)
    s.groove([(0.1200, 0.0620), (0.1540, 0.0620), (0.2440, 0.0700)], 0.0007, -0.00028)
    s.rrect(0.1660, 0.2360, 0.0430, 0.0590, 0.004, -0.00026)
    s.ribs(0.1700, 0.1980, 0.0462, 0.0558, 0.0032, 0.0014, -0.00004)
    s.text(0.2180, 0.0510, "MK-4", 0.0044, -0.00036, 90, anchor="mm")
    s.groove([(0.2530, 0.0780), (0.2530, -0.0540)], 0.0006, -0.0003)
    s.screw(0.2490, 0.0640, 0.0020)
    s.screw(0.2490, -0.0460, 0.0020)
    s.ribs(0.1160, 0.1420, 0.0450, 0.0560, 0.0028, 0.0011, -0.0003, along="v")
    for y in (0.2590, 0.2650, 0.2700):
        s.groove([(y, 0.080), (y, -0.060)], 0.0010, -0.00022)
    # ---- charging handle and tube
    s.ribs(0.050, 0.110, 0.040, 0.060, 0.0100, 0.0005, -0.0002, along="v")
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def top():
    # drawn with -x to the right and -y up
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.493, 0.022
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        c = mid + (i + 0.5 - (n - 1) / 2) * 0.010       # the lands between the slots
        if i % 2 == 0:
            s.text(0.0, -c, f"T{n - 1 - i}", 0.0019, -0.00014, 185, anchor="mm")
    s.groove([(0.0, -0.030), (0.0, -0.046)], 0.0006, -0.0002)
    s.ribs(-0.021, 0.021, -0.0420, -0.0340, 0.0016, 0.0007, -0.00022, along="v")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


def mag(key, r_front, sweep, win, left):
    """A box magazine's moulded grip bars, in its own curved frame (build_mako.MagFrame)."""
    s = Side(MAG_BOX, flip=not left)
    D, yf, zt, zs = 0.064, -0.152, 0.012, -0.020
    L0, rm = zt - zs, r_front + D / 2
    U = L0 + rm * math.radians(sweep)

    def F(dm, u):
        t = min(max((u - 0.056) / 0.030, 0.0), 1.0)
        k = t * t * (3 - 2 * t)
        dm = -0.0055 * k + dm * (D + 0.0095 * k) / D
        th = max(0.0, (u - L0) / rm)
        r = r_front + dm
        return (yf + dm, zt - u) if u <= L0 else (yf - r_front + r * math.cos(th), zs - r * math.sin(th))
    n = int((U - 0.092) / 0.0058)
    for i in range(n + 1):
        u = 0.086 + i * 0.0058
        s.groove([F(0.0130, u), F(D * 0.56 - 0.0085, u - 0.0025)], 0.0021, -0.00026)
        s.groove([F(D * 0.56 + 0.0085, u - 0.0025), F(D - 0.0125, u)], 0.0021, -0.00026)
    pts = [F(D * 0.56 - 0.0066, win[0] + (win[1] - win[0]) * k / 12) for k in range(13)]
    s.groove(pts, 0.0004, -0.0002)
    pts = [F(D * 0.56 + 0.0066, win[0] + (win[1] - win[0]) * k / 12) for k in range(13)]
    s.groove(pts, 0.0004, -0.0002)
    y, z = F(0.0205, 0.0745)
    s.text(y, z, "5.56", 0.0042, -0.00026, 0, anchor="mm")
    s.save(os.path.join(OUT, f"sheet_{key}_{'left' if left else 'right'}.png"))


os.makedirs(OUT, exist_ok=True)
for lf in (True, False):
    mag("mag_30", 0.48, 15.0, (0.062, 0.142), lf)
    mag("mag_45", 0.46, 24.0, (0.064, 0.212), lf)
side(True)
side(False)
top()
