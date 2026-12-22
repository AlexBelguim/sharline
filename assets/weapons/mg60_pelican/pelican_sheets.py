"""The PELICAN's drawn side sheets: engravings, seams and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.85, 0.36, -0.17, 0.17)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"
MAKER = "DRYDOCK MACHINE WORKS"


def pelican(s, u, v, k, d=-0.0003, paint=205, face=-1):
    """The maker's mark: a pelican's head and neck, k metres tall, its bill toward -u for face = -1."""
    def put(pts, d=d, paint=paint):
        q = [(u - face * a * k, v + b * k) for a, b in pts]
        s.poly(q, d)
        s.poly(q, paint, "p")
    put([(0.20, 0.50), (0.32, 0.46), (0.38, 0.34), (0.36, 0.20), (0.30, 0.06), (0.32, -0.10), (0.42, -0.28), (0.46, -0.50),
         (0.14, -0.50), (0.18, -0.30), (0.14, -0.10), (0.14, 0.10), (0.18, 0.24), (0.06, 0.30), (0.08, 0.42)])
    put([(0.04, 0.38), (0.04, 0.32), (-0.78, 0.02), (-0.82, 0.05)])                                     # the bill
    put([(0.12, 0.25), (0.10, 0.06), (0.00, -0.12), (-0.16, -0.18), (-0.34, -0.12), (-0.74, 0.00)])     # the pouch
    s.disc(u - face * 0.20 * k, v + 0.38 * k, 0.035 * k, 0.0)
    s.disc(u - face * 0.20 * k, v + 0.38 * k, 0.035 * k, 0, "p")


def side(left):
    s = Side(BOX, flip=not left)
    if left:                                                # the ejection side: the big name behind the port
        pelican(s, -0.1010, 0.0610, 0.0440)
        s.text(-0.0720, 0.0660, "PELICAN", 0.0170, -0.00034, 210, HEAVY, "lm")
        s.text(-0.0715, 0.0500, MAKER, 0.0036, -0.0002, 170, anchor="lm", spacing=0.0002)
        s.text(-0.0715, 0.0440, "MG-60  CAL 7.62 LINKED", 0.0030, -0.0002, 150, anchor="lm", spacing=0.0002)
        s.text(-0.1890, 0.0370, "KEEP CLEAR", 0.0034, 0, 200, anchor="mm")
    else:
        s.text(0.0180, 0.0490, "MG-60", 0.0130, -0.0003, 205, HEAVY, "mm")
        s.text(-0.0550, 0.0360, "DM-60 04417", 0.0034, -0.0002, 150, anchor="mm", spacing=0.0002)
        s.rrect(-0.0760, -0.0340, 0.0305, 0.0415, 0.002, -0.0002, line=0.0005)
    s.text(0.0300, 0.0370, "F", 0.0036, 0, 220, anchor="mm")
    s.text(0.0300, 0.0230, "S", 0.0036, 0, 220, anchor="mm")
    s.groove([(-0.2460, 0.0930), (0.0640, 0.0930)], 0.0005, -0.0002)
    s.groove([(-0.2300, 0.0330), (-0.1300, 0.0330)], 0.0005, -0.0002)
    # feed cover, gas block, handguard
    s.text(0.0170, 0.1075, "LIFT", 0.0030, -0.00018, 170, anchor="mm")
    s.groove([(-0.4700, 0.0190), (-0.2700, 0.0190)], 0.0007, -0.00026)
    # the box: its label over the ribs
    s.rrect(-0.2140, -0.1760, -0.0690, -0.0400, 0.002, -0.0002, line=0.0006)
    s.text(-0.1950, -0.0500, "7.62", 0.0100, 0, 215, HEAVY, "mm")
    s.text(-0.1950, -0.0630, "LINKED", 0.0036, 0, 190, anchor="mm")
    if left:
        s.text(-0.1220, -0.0530, "BERTH 01", 0.0050, 0, 200, HEAVY, "mm")
        s.text(-0.1220, -0.0610, "CREW ONLY", 0.0032, 0, 180, anchor="mm")
    else:
        pelican(s, -0.1200, -0.0545, 0.0250, -0.0002, 200)
    s.groove([(-0.2200, -0.1450), (-0.1000, -0.1450)], 0.0010, -0.0003)
    # stock
    for y in (0.1450, 0.2400):
        s.groove([(y, 0.0900), (y + 0.004, 0.0640)], 0.0006, -0.0002)
    s.text(0.1940, 0.0760, "DRYDOCK", 0.0070, -0.00026, 190, HEAVY, "mm", spacing=0.0004)
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


os.makedirs(OUT, exist_ok=True)
side(True)
side(False)
