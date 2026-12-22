"""The WALRUS's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.62, 0.33, -0.14, 0.13)
TOP_BOX = (-0.20, 0.03, -0.03, 0.03)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def walrus(s, u, v, k, depth=-0.0003, paint=0):
    """The maker's mark: a walrus head from the front, k metres tall, centred on (u, v)."""
    def put(half, d, p, mirror=True):
        pts = [(u + a * k, v + b * k) for a, b in half]
        if mirror:
            pts += [(u - a * k, v + b * k) for a, b in reversed(half)]
        s.poly(pts, d)
        if paint:
            s.poly(pts, p, "p")
    put([(0.0, 0.50), (0.15, 0.48), (0.26, 0.38), (0.29, 0.22), (0.40, 0.08), (0.41, -0.06), (0.30, -0.15), (0.0, -0.13)],
        depth, paint)
    for sg in (1, -1):
        put([(sg * a, b) for a, b in ((0.10, -0.12), (0.22, -0.12), (0.19, -0.35), (0.12, -0.50), (0.11, -0.32))], depth,
            paint, False)
        put([(sg * a, b) for a, b in ((0.09, 0.22), (0.17, 0.26), (0.17, 0.19), (0.10, 0.17))], 0.0, 0, False)
        for i in range(3):
            put([(sg * a, b) for a, b in ((0.13 + 0.07 * i, 0.03), (0.16 + 0.07 * i, 0.03), (0.16 + 0.07 * i, -0.01),
                                          (0.13 + 0.07 * i, -0.01))], 0.0, 0, False)
    put([(0.0, 0.10), (0.07, 0.10), (0.04, 0.04), (0.0, 0.03)], 0.0, 0)


def side(left):
    s = Side(BOX, flip=not left)

    def at(y0, y1):
        return y0 if left else y1
    # ---- receiver
    if left:
        walrus(s, -0.1500, 0.0745, 0.0400, -0.0003, 200)
        s.text(-0.1270, 0.0830, "WALRUS", 0.0175, -0.00034, 210, HEAVY, "lm")
        s.text(-0.1270, 0.0665, "TUSK ORDNANCE", 0.0040, -0.00022, 170, anchor="lm", spacing=0.0004)
        s.text(-0.1270, 0.0590, "WR-8 / 8 GAUGE HEAVY", 0.0030, -0.0002, 150, anchor="lm", spacing=0.0002)
        for i in range(6):
            s.groove([(-0.0480 + i * 0.0055, 0.0550), (-0.0430 + i * 0.0055, 0.0680)], 0.0019, -0.00034)
        s.text(0.0260, 0.0700, "TO-8 00958", 0.0032, -0.0002, 150, anchor="mm", spacing=0.0002)
        s.rrect(0.0040, 0.0480, 0.0620, 0.0780, 0.003, -0.00022, line=0.0006)
    else:
        walrus(s, 0.0230, 0.0740, 0.0340, -0.0003, 200)
        s.text(-0.0260, 0.0760, "WR-8", 0.0140, -0.0003, 205, HEAVY, "mm")
        s.text(-0.1050, 0.0510, "8 GAUGE ONLY", 0.0036, -0.0002, 170, anchor="mm", spacing=0.0003)
        s.text(-0.1700, 0.0750, "R1", 0.0040, -0.0002, 120, anchor="mm")
    s.groove([(-0.1950, 0.0375), (0.0520, 0.0375)], 0.0005, -0.0002)
    # ---- belly plate
    s.groove([(-0.1960, -0.0060), (-0.0780, -0.0060)], 0.0006, -0.00024)
    s.text(at(-0.1720, -0.0880), 0.0100, "LOAD BELOW / PUMP TO CHAMBER", 0.0030, -0.0002, 150, spacing=0.0002)
    # ---- shroud
    for k in range(5):
        s.text(-0.252 - k * 0.050, 0.0555, f"{k + 1}", 0.0030, -0.00018, 120, anchor="mm")
    s.groove([(-0.4550, 0.0850), (-0.2250, 0.0850)], 0.0006, -0.00024)
    s.text(-0.2770, 0.0700, "HOT", 0.0046, 0, 225, anchor="mm")
    s.poly([(-0.2820, 0.0750), (-0.2720, 0.0750), (-0.2770, 0.0810)], 215, "p")
    # ---- pump
    s.groove([(-0.4500, 0.0355), (-0.3180, 0.0355)], 0.0008, -0.0003)
    s.groove([(-0.4500, -0.0100), (-0.3180, -0.0100)], 0.0008, -0.0003)
    s.text(-0.3270, 0.0130, "8", 0.0110, -0.00032, 190, HEAVY, "mm")
    # ---- stock
    s.text(0.1780, 0.0480, "TUSK", 0.0150, -0.00034, 190, HEAVY, "mm")
    s.text(0.1780, 0.0330, "ORDNANCE", 0.0046, -0.00022, 150, anchor="mm", spacing=0.0004)
    s.ribs(0.1900, 0.2380, -0.0200, 0.0180, 0.0052, 0.0020, -0.00032)
    s.groove([(0.0700, 0.0830), (0.2600, 0.0800)], 0.0008, -0.0003)
    s.screw(0.0800, 0.0600, 0.0030)
    s.screw(0.0800, 0.0280, 0.0030)
    s.screw(0.2640, 0.0660, 0.0028)
    s.screw(0.2640, -0.0420, 0.0028)
    for y in (0.2900, 0.2960):
        s.groove([(y, 0.1000), (y, -0.0700)], 0.0012, -0.00028)
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def top():
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.188, 0.014
    mid = (y0 + y1) / 2
    n = int((y1 - y0 - 0.006) / 0.010) + 1
    for i in range(n - 1):
        if i % 2 == 0:
            s.text(0.0, -(mid + (i + 0.5 - (n - 1) / 2) * 0.010), f"{n - 1 - i}", 0.0019, -0.00014, 185, anchor="mm")
    s.save(os.path.join(OUT, "sheet_top.png"), as_top=True)


os.makedirs(OUT, exist_ok=True)
side(True)
side(False)
top()
