"""The WARDEN's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-1.12, 0.34, -0.13, 0.12)
TOP_BOX = (-0.66, -0.09, -0.03, 0.03)
MAG_BOX = (-0.31, -0.14, -0.13, 0.05)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def tower(s, u, v, k, depth=-0.0003, paint=0):
    """The maker's mark: a watchtower with a slit, k metres tall, standing on (u, v)."""
    pts = [(-0.30, 0), (0.30, 0), (0.24, 0.62), (0.40, 0.74), (0.40, 1.0), (0.22, 1.0), (0.22, 0.88), (0.09, 0.88),
           (0.09, 1.0), (-0.09, 1.0), (-0.09, 0.88), (-0.22, 0.88), (-0.22, 1.0), (-0.40, 1.0), (-0.40, 0.74),
           (-0.24, 0.62)]
    pts = [(u + a * k, v + b * k) for a, b in pts]
    slit = [(u - 0.05 * k, v + 0.20 * k), (u + 0.05 * k, v + 0.20 * k), (u + 0.05 * k, v + 0.52 * k),
            (u - 0.05 * k, v + 0.52 * k)]
    s.poly(pts, depth)
    s.poly(slit, 0.0)
    if paint:
        s.poly(pts, paint, "p")
        s.poly(slit, 0, "p")


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1                      # reading direction in y

    def at(y0, y1):                            # the end of a span where reading starts
        return y0 if left else y1
    # ---- brake and barrel
    s.groove([(-1.0010, 0.050), (-1.0010, 0.100)], 0.0008, -0.0003)
    s.poly([(-1.0140, 0.0710), (-1.0140, 0.0790), (-1.0190, 0.0750)], 200, "p")
    s.text(-0.9450, BZ, "12.7", 0.0050, -0.00024, 170, anchor="mm")
    s.text(-0.6900, BZ, "BBL 26 / 1:15", 0.0034, -0.0002, 130, anchor="mm", spacing=0.0003)
    # ---- handguard
    for k, y in enumerate((-0.585, -0.515, -0.445)):
        s.text(y, 0.0535, f"{3 - k}", 0.0030, -0.00018, 130, anchor="mm")
    s.groove([(-0.5450, 0.0935 - 0.0085), (-0.5450, 0.0480)], 0.0004, -0.00012)
    s.groove([(-0.6480, 0.0755), (-0.6200, 0.0755), (-0.6150, 0.0752), (-0.3700, 0.0752)], 0.0005, -0.00020)
    s.groove([(-0.3700, 0.0450), (-0.3700, 0.0870)], 0.0008, -0.00034)
    s.groove([(-0.6450, 0.0480), (-0.3720, 0.0480)], 0.0005, -0.00018)
    s.text(-0.3880, 0.0640, "50", 0.0100, -0.0003, 190, HEAVY, anchor="mm")
    s.poly([(-0.6440, 0.0800), (-0.6370, 0.0800), (-0.6405, 0.0850)], 215, "p")
    s.text(-0.6300, 0.0825, "HOT", 0.0036, 0, 225, anchor="mm")
    # ---- upper receiver
    s.groove([(-0.3340, 0.0605), (-0.1020, 0.0605)], 0.0005, -0.0002)
    s.groove([(-0.2880, 0.0600), (-0.2880, 0.0890)], 0.0005, -0.0002)
    if left:
        s.text(-0.2800, 0.0668, "VK-50 HEAVY RIFLE", 0.0040, -0.00024, 170, anchor="lm", spacing=0.0002)
        s.text(-0.1600, 0.0668, "CAL 12.7", 0.0032, -0.0002, 150, anchor="lm")
        s.rrect(-0.3270, -0.2940, 0.0660, 0.0850, 0.002, -0.0002, line=0.0005)
        for i in range(8):
            s.groove([(-0.3230 + i * 0.0036, 0.0690), (-0.3230 + i * 0.0036, 0.0820)], 0.0013, -0.00034)
    else:
        s.rrect(-0.3270, -0.2940, 0.0660, 0.0850, 0.002, -0.0002, line=0.0005)
        s.text(-0.3105, 0.0790, "UPPER", 0.0026, -0.00016, 130, anchor="mm")
        s.text(-0.3105, 0.0720, "C1 0386", 0.0026, -0.00016, 130, anchor="mm")
        s.text(-0.2700, BZ, "12.7", 0.0048, -0.00024, 180, anchor="mm")
        s.text(-0.1240, 0.0650, "OPEN", 0.0022, -0.00016, 160, anchor="mm")
        s.groove([(-0.1310, 0.0700), (-0.1170, 0.0700)], 0.0007, -0.0002)
    # ---- chassis: name, maker, serial
    y0 = at(-0.2920, -0.2050)
    tower(s, y0 + m * 0.0050, 0.0190, 0.0150, -0.0003, 205)
    s.text(y0 + m * 0.0125, 0.0300, "WARDEN", 0.0096, -0.0003, 215, HEAVY)
    s.text(y0 + m * 0.0125, 0.0212, "NORTHLIGHT ORDNANCE", 0.0025, -0.0002, 170, spacing=0.0002)
    s.text(y0 + m * 0.0615, 0.0300, "VK-50", 0.0044, -0.00022, 150)
    if left:
        s.text(-0.1760, 0.0370, "NL-50 00417", 0.0034, -0.0002, 150, anchor="mm", spacing=0.0002)
        s.text(-0.1760, 0.0308, "PROOF 12.7", 0.0024, -0.00016, 110, anchor="mm")
        s.text(-0.0530, 0.0345, "SAFE", 0.0026, -0.0002, 235, anchor="mm")
        s.text(-0.0225, 0.0180, "FIRE", 0.0026, -0.0002, 235, anchor="mm")
        s.disc(-0.0300, 0.0190, 0.0010, 235, "p")
    else:
        s.rrect(-0.1950, -0.1480, 0.0260, 0.0430, 0.003, -0.0002, line=0.0006)
        s.text(-0.1715, 0.0345, "LOT 50-A", 0.0032, -0.0002, 130, anchor="mm")
        s.text(-0.0400, 0.0350, "DO NOT RELEASE", 0.0020, -0.00015, 110, anchor="mm")
        s.text(-0.0400, 0.0310, "UNDER LOAD", 0.0020, -0.00015, 110, anchor="mm")
    s.groove([(-0.1350, 0.0550), (0.0180, 0.0550)], 0.0005, -0.0002)
    s.groove([(-0.1350, 0.0180), (-0.0120, 0.0180)], 0.0005, -0.0002)
    s.screw(0.0120, 0.0510, 0.0021)
    s.screw(0.0120, 0.0160, 0.0021)
    # ---- grip: mould seam, finger grooves
    s.groove([(-0.0480, -0.0250), (0.0010, -0.0160)], 0.0006, -0.00024)
    for i in range(3):
        z = -0.050 - 0.017 * i
        s.groove([(-0.0440 + 0.0045 * i, z), (-0.0385 + 0.0045 * i, z + 0.001)], 0.0016, -0.0003)
    # ---- stock (sand): seams, bolted plates, position marks
    s.screw(0.0330, 0.0510, 0.0026)
    s.screw(0.0330, 0.0200, 0.0026)
    s.groove([(0.0760, 0.0520), (0.1150, 0.0520)], 0.0008, -0.0003)
    s.groove([(0.0760, 0.0250), (0.1050, 0.0250), (0.1620, -0.0310)], 0.0008, -0.0003)
    s.ribs(0.0820, 0.1080, 0.0310, 0.0460, 0.0044, 0.0016, -0.0003, along="v")
    s.groove([(0.1420, 0.0440), (0.2150, 0.0440)], 0.0007, -0.0002)
    s.screw(0.2400, 0.0330, 0.0022)
    s.screw(0.2400, -0.0350, 0.0022)
    s.text(0.1900, -0.0720, "NORTHLIGHT", 0.0032, -0.00024, 90, anchor="mm", spacing=0.0003)
    s.groove([(0.2680, 0.0950), (0.2680, -0.0900)], 0.0008, -0.0003)
    for i in range(5):
        s.groove([(0.1450 + 0.008 * i, 0.0540), (0.1450 + 0.008 * i, 0.0575)], 0.0007, -0.0002)
        s.text(0.1450 + 0.008 * i, 0.0508, f"{i}", 0.0024, -0.00016, 90, anchor="mm")
    # cheek pad and butt pad ridges
    s.ribs(0.1150, 0.2400, 0.0930, 0.0985, 0.0060, 0.0014, -0.0003, along="v")
    for y in (0.2870, 0.2970, 0.3030):
        s.groove([(y, 0.0880), (y, -0.0840)], 0.0012, -0.00028)
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


BZ = 0.075


def top():
    # drawn with -x to the right and -y up
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.640, -0.110
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        if i % 2 == 0:
            s.text(0.0, -(mid + (i + 0.5 - (n - 1) / 2) * 0.010), f"{n - 1 - i}", 0.0022, -0.00015, 185, anchor="mm")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


def mag(cap, front, left):
    s = Side(MAG_BOX, flip=not left)
    a, b = -0.2990, -0.1540                     # front and rear face
    slope = -0.012 / (b - a)
    n = int((-0.012 - (front + 0.010)) / 0.0070)
    for i in range(n + 1):                      # grip bars either side of the window, along the sloped foot
        z = -0.016 - i * 0.0070
        for y, w in ((-0.2620, 0.0200), (-0.1970, 0.0110)):
            s.groove([(y, z + slope * (y - a)), (y + w, z + slope * (y + w - a))], 0.0024, -0.0003)
    s.rrect(-0.2380, -0.2150, front - 0.0030, 0.030, 0.0105, -0.00022, line=0.0006)
    s.text(-0.1700, 0.0060, "12.7", 0.0050, -0.00026, 150, anchor="mm")
    s.text(-0.2820, 0.0060, f"{cap} RD", 0.0040, -0.00024, 130, anchor="mm")
    s.save(os.path.join(OUT, f"sheet_mag_{cap}_{'left' if left else 'right'}.png"))


os.makedirs(OUT, exist_ok=True)
for lf in (True, False):
    side(lf)
    mag(5, -0.0545, lf)
    mag(8, -0.1055, lf)
top()
