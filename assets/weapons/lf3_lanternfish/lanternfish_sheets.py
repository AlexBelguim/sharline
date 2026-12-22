"""The LANTERNFISH's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.67, 0.34, -0.13, 0.11)
TOP_BOX = (-0.20, 0.02, -0.03, 0.03)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def fish(s, u, v, k, m, depth=-0.0003, paint=0):
    """The maker's mark: a lanternfish with its lure, k metres long, swimming to the muzzle, centred on (u, v)."""
    def put(pts, d, p):
        q = [(u + m * a * k, v + b * k) for a, b in pts]
        s.poly(q, d)
        if paint:
            s.poly(q, p, "p")
    put([(-0.40, 0.04), (-0.28, 0.22), (-0.06, 0.29), (0.14, 0.20), (0.30, 0.05), (0.50, 0.24), (0.44, 0.0),
         (0.50, -0.24), (0.30, -0.05), (0.12, -0.20), (-0.08, -0.27), (-0.28, -0.22), (-0.42, -0.10), (-0.22, -0.05)],
        depth, paint)
    put([(-0.27, 0.06), (-0.21, 0.12), (-0.15, 0.06), (-0.21, 0.0)], 0.0, 0)
    line = [(u + m * a * k, v + b * k) for a, b in ((-0.10, 0.26), (-0.16, 0.44), (-0.32, 0.50), (-0.44, 0.40))]
    s.groove(line, 0.045 * k, depth)
    s.disc(u - m * 0.46 * k, v + 0.36 * k, 0.065 * k, depth)
    if paint:
        s.disc(u - m * 0.46 * k, v + 0.36 * k, 0.065 * k, paint, "p")


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1

    def at(y0, y1):
        return y0 if left else y1
    # ---- receiver: the dark inset carries the name
    y = at(-0.1150, -0.0480)
    fish(s, at(-0.1050, -0.1000) if left else -0.0580, 0.0580, 0.0230, m, -0.0003, 205)
    y = -0.0900 if left else -0.0720
    s.text(y, 0.0640, "LF-3", 0.0098, -0.0003, 215, HEAVY)
    s.text(y, 0.0535, "LANTERNFISH", 0.0038, -0.00022, 180, spacing=0.0002)
    s.text(y, 0.0465, "BEAM RIFLE / CLASS 4", 0.0022, -0.00018, 140)
    s.text(-0.1380, 0.0580, "HEAT", 0.0022, -0.00016, 200, anchor="mm")
    s.groove([(-0.2030, 0.0310), (0.0500, 0.0310)], 0.0005, -0.0002)
    s.groove([(-0.1950, 0.0850), (-0.1950, 0.0250)], 0.0006, -0.0003)
    s.text(0.0300, 0.0640, "TL", 0.0074, -0.0003, 120, HEAVY, "mm")
    s.text(0.0230, 0.0520, "TRENCH LABS", 0.0024, -0.0002, 150, anchor="mm", spacing=0.0002)
    s.text(at(-0.1700, -0.0800), 0.0150, "TL-3 04926", 0.0030, -0.0002, 150, spacing=0.0002)
    if left:
        s.text(-0.0190, 0.0350, "OFF", 0.0022, -0.00018, 160, anchor="mm")
        s.text(0.0200, 0.0350, "ON", 0.0022, -0.00018, 160, anchor="mm")
    s.screw(-0.1990, 0.0780, 0.0019)
    s.screw(0.0500, 0.0350, 0.0019)
    # ---- handguard
    s.groove([(-0.4850, 0.0315), (-0.2050, 0.0315)], 0.0005, -0.0002)
    s.text(-0.3900, 0.0200, "DO NOT LOOK INTO THE LENS", 0.0032, -0.0002, 215, anchor="mm", spacing=0.0002)
    s.groove([(-0.4300, 0.0130), (-0.3300, 0.0130)], 0.0005, -0.0002)
    for i in range(6):
        s.poly([(-0.3420 + i * 0.0040, 0.0245), (-0.3400 + i * 0.0040, 0.0245), (-0.3420 + i * 0.0040, 0.0275),
                (-0.3440 + i * 0.0040, 0.0275)], 200, "p")
    s.screw(-0.2160, 0.0200, 0.0024)
    # ---- grip
    for i in range(6):
        z = -0.030 - 0.0088 * i
        s.groove([(0.0010 + i * 0.0004, z), (0.0205 + i * 0.0004, z - 0.002)], 0.0022, -0.00030)
    # ---- stock
    s.groove([(0.0700, 0.0560), (0.1220, 0.0640), (0.2820, 0.0640)], 0.0007, -0.0003)
    s.groove([(0.0700, 0.0320), (0.1180, 0.0270)], 0.0007, -0.0003)
    s.text(0.2200, 0.0705, "TRENCH LABS", 0.0034, -0.00024, 130, anchor="mm", spacing=0.0003)
    s.screw(0.0750, 0.0440, 0.0026)
    s.screw(0.2820, 0.0500, 0.0024)
    s.screw(0.2820, -0.0420, 0.0024)
    for y in (0.3140, 0.3200):
        s.groove([(y, 0.0800), (y, -0.0600)], 0.0010, -0.00026)
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def cell(key, left):
    """The power cells (they lie along the gun under the handguard)."""
    s = Side((-0.32, -0.08, -0.06, 0.02), flip=not left)
    s.rrect(-0.1890, -0.1010, -0.0250, -0.0070, 0.003, -0.00022, line=0.0006)
    end = -0.294 if key == "cell_hc" else -0.222
    s.text(-0.2090, -0.0160, "HC" if key == "cell_hc" else "STD", 0.0034, -0.00022, 190, anchor="mm")
    if key == "cell_hc":
        s.text(-0.2620, -0.0160, "HIGH CHARGE", 0.0034, -0.0002, 200, anchor="mm", spacing=0.0002)
        s.text(-0.2620, -0.0225, "KEEP DRY", 0.0024, -0.00018, 160, anchor="mm")
        s.ribs(-0.2850, -0.2380, -0.0340, -0.0290, 0.0045, 0.0015, -0.0003, along="v")
    s.groove([(end + 0.004, -0.0300), (end + 0.004, 0.0)], 0.0008, -0.0003)
    s.save(os.path.join(OUT, f"sheet_{key}_{'left' if left else 'right'}.png"))


def top():
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.193, 0.010
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        if i % 2 == 0:
            s.text(0.0, -(mid + (i + 0.5 - (n - 1) / 2) * 0.010), f"{n - 1 - i}", 0.0019, -0.00014, 185, anchor="mm")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


os.makedirs(OUT, exist_ok=True)
for lf in (True, False):
    side(lf)
    cell("cell_std", lf)
    cell("cell_hc", lf)
top()
