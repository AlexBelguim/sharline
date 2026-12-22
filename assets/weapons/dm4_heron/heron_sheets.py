"""The HERON's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.79, 0.35, -0.18, 0.10)
TOP_BOX = (-0.34, 0.05, -0.03, 0.03)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def bird(s, u, v, k, m, depth=-0.0003, paint=0):
    """A standing heron, k metres tall at (u, v), looking to the muzzle (m mirrors it)."""
    body = [(0.02, 0.36), (-0.10, 0.50), (-0.14, 0.62), (-0.06, 0.74), (-0.08, 0.86), (-0.14, 0.89), (-0.44, 0.84),
            (-0.16, 0.97), (-0.04, 1.0), (0.05, 0.93), (0.06, 0.76), (-0.02, 0.64), (0.06, 0.58), (0.28, 0.48),
            (0.46, 0.28), (0.24, 0.34)]
    pts = [(u + m * a * k, v + b * k) for a, b in body]
    s.poly(pts, depth)
    if paint:
        s.poly(pts, paint, "p")
    for a, b in ((0.06, 0.02), (0.15, 0.10)):
        q = [(u + m * (a - 0.03) * k, v + (b - 0.02) * k), (u + m * (a + 0.03) * k, v + (b - 0.02) * k),
             (u + m * (a + 0.03) * k, v + 0.38 * k), (u + m * (a - 0.03) * k, v + 0.38 * k)]
        s.poly(q, depth)
        if paint:
            s.poly(q, paint, "p")


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1

    def at(y0, y1):
        return y0 if left else y1
    # ---- barrel and handguard
    s.text(-0.6650, 0.052, "7.62", 0.0036, -0.0002, 160, anchor="mm")
    s.groove([(-0.5330, 0.0545), (-0.5240, 0.0545)], 0.0005, -0.0002)
    s.groove([(-0.4760, 0.0545), (-0.1960, 0.0545)], 0.0005, -0.00022)
    s.groove([(-0.4760, 0.0380), (-0.1960, 0.0380)], 0.0004, -0.00018)
    s.groove([(-0.4760, 0.0715), (-0.1960, 0.0715)], 0.0004, -0.00018)
    s.groove([(-0.1950, 0.0360), (-0.1950, 0.0740)], 0.0007, -0.0003)
    s.text(-0.5020, 0.0690, "HOT", 0.0030, 0, 225, anchor="mm")
    s.poly([(-0.4930, 0.0676), (-0.4870, 0.0676), (-0.4900, 0.0712)], 215, "p")
    for k in range(4):
        s.text(-0.452 + k * 0.064, 0.0580, f"{4 - k}", 0.0018, -0.00015, 120, anchor="mm")
    # ---- upper receiver
    if left:
        s.text(-0.1450, 0.0625, "DM-4", 0.0080, -0.00028, 205, HEAVY, "lm")
        s.text(-0.1215, 0.0645, "MARKSMAN RIFLE", 0.0025, -0.0002, 170, anchor="lm", spacing=0.0002)
        s.text(-0.1215, 0.0605, "CAL 7.62 / BBL 20", 0.0021, -0.00016, 130, anchor="lm")
        for i in range(9):
            s.groove([(-0.0790 + i * 0.0030, 0.0560), (-0.0790 + i * 0.0030, 0.0670)], 0.0011, -0.0003)
        s.groove([(-0.1450, 0.0500), (-0.0560, 0.0500)], 0.0005, -0.0002)
        s.rrect(-0.0400, 0.0300, 0.0430, 0.0710, 0.003, -0.0002, line=0.0006)
        s.screw(-0.0340, 0.0660, 0.0014)
        s.screw(0.0240, 0.0480, 0.0014)
        s.text(-0.0050, 0.0590, "NL-762 08113", 0.0026, -0.00018, 140, anchor="mm", spacing=0.0002)
        s.text(-0.0050, 0.0535, "GAS 1 / 2 / S", 0.0019, -0.00014, 110, anchor="mm")
    else:
        s.text(-0.0600, 0.0365, "7.62", 0.0022, -0.00016, 150, anchor="mm")
        s.rrect(0.0020, 0.0360, 0.0430, 0.0700, 0.003, -0.0002, line=0.0006)
        s.text(0.0190, 0.0600, "UPPER", 0.0024, -0.00016, 120, anchor="mm")
        s.text(0.0190, 0.0530, "D2 1140", 0.0024, -0.00016, 120, anchor="mm")
        s.groove([(-0.1650, 0.0460), (-0.0980, 0.0460)], 0.0005, -0.0002)
        s.text(-0.1450, 0.0560, "DM-4", 0.0062, -0.00026, 190, HEAVY, "mm")
    # ---- lower: magwell billboard
    s.rrect(-0.1540, -0.0790, -0.0210, 0.0140, 0.003, -0.0002, line=0.0006)
    y = at(-0.1430, -0.0890)
    bird(s, y, -0.0175, 0.0270, m, -0.0003, 205)
    s.text(y + m * 0.0120, 0.0015, "HERON", 0.0092, -0.0003, 215, HEAVY)
    s.text(y + m * 0.0150, -0.0070, "NORTHLIGHT", 0.0024, -0.0002, 170, spacing=0.0002)
    s.text(y + m * 0.0150, -0.0112, "ORDNANCE", 0.0024, -0.0002, 170, spacing=0.0002)
    s.groove([(-0.1500, 0.0300), (-0.0900, 0.0300)], 0.0005, -0.0002)
    if left:
        s.text(-0.0170, 0.0205, "SAFE", 0.0020, -0.00018, 235, anchor="mm")
        s.text(0.0140, 0.0270, "FIRE", 0.0020, -0.00018, 235, anchor="mm")
    else:
        s.rrect(-0.0560, 0.0100, 0.0040, 0.0300, 0.0025, -0.0002, line=0.0005)
        s.text(-0.0100, 0.0230, "LOT 62-H", 0.0022, -0.00016, 120, anchor="mm")
        s.text(-0.0100, 0.0180, "SEMI ONLY", 0.0020, -0.00015, 110, anchor="mm")
    # ---- hinge and stocks
    s.groove([(0.0510, 0.0370), (0.0510, 0.0710)], 0.0006, -0.0002)
    s.screw(0.0710, 0.0620, 0.0021)
    s.screw(0.0710, 0.0170, 0.0021)
    s.groove([(0.0860, 0.0630), (0.2900, 0.0630)], 0.0007, -0.00028)
    s.groove([(0.0860, 0.0165), (0.2520, 0.0165)], 0.0007, -0.00028)
    s.screw(0.1900, 0.0640, 0.0021)
    s.screw(0.1900, 0.0160, 0.0021)
    s.text(0.1390, 0.0596, "DM-4 / MK 2", 0.0020, -0.00016, 110, anchor="mm")
    s.ribs(0.2180, 0.2420, -0.0420, -0.0040, 0.0042, 0.0015, -0.0003)
    s.screw(0.3060, 0.0480, 0.0020)
    s.screw(0.3060, -0.0480, 0.0020)
    for y in (0.3240, 0.3290):
        s.groove([(y, 0.0800), (y, -0.0700)], 0.0010, -0.00026)
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def top():
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.330, 0.036
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        if i % 2 == 0:
            s.text(0.0, -(mid + (i + 0.5 - (n - 1) / 2) * 0.010), f"{n - 1 - i}", 0.0019, -0.00014, 185, anchor="mm")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


def mag(cap, length, bend, left):
    s = Side((-0.21, -0.07, -0.18, 0.02), flip=not left)
    yf, zt, depth = -0.152, 0.012, 0.064

    def f(y, z):
        d = max(0.0, zt - 0.064 - z)
        return (y - bend * d * d, z)
    zb = zt - length
    z = zt - 0.062
    while z > zb + 0.016:
        s.groove([f(yf + 0.0110, z), f(yf + 0.0245, z - 0.002)], 0.0020, -0.00028)
        s.groove([f(yf + 0.0395, z - 0.002), f(yf + 0.0530, z)], 0.0020, -0.00028)
        z -= 0.0062
    y, z = f(yf + 0.0175, zt - 0.0550)
    s.text(y, z, "7.62", 0.0036, -0.00024, 170, anchor="mm")
    y, z = f(yf + 0.0465, zt - 0.0550)
    s.text(y, z, f"{cap}", 0.0044, -0.00024, 170, anchor="mm")
    s.save(os.path.join(OUT, f"sheet_mag_{cap}_{'left' if left else 'right'}.png"))


os.makedirs(OUT, exist_ok=True)
for lf in (True, False):
    side(lf)
    mag(10, 0.118, 0.0, lf)
    mag(20, 0.176, 0.55, lf)
top()
