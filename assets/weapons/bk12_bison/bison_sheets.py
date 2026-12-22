"""The BISON's drawn side sheets: engravings, seams, screws and painted marks (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.72, 0.26, -0.13, 0.12)
TOP_BOX = (-0.20, 0.03, -0.03, 0.03)
OUT = os.path.join(HERE, "textures")
HEAVY = "BarlowCondensed-ExtraBold.ttf"


def bison(s, u, v, k, depth=-0.0003, paint=0):
    """The maker's mark: a bison's head from the front, k metres wide, centred on (u, v)."""
    half = [(0.0, 0.26), (0.16, 0.26), (0.23, 0.18), (0.36, 0.20), (0.40, 0.36), (0.50, 0.20), (0.44, 0.04),
            (0.27, 0.02), (0.36, -0.06), (0.24, -0.08), (0.19, -0.26), (0.11, -0.40), (0.05, -0.50), (0.0, -0.46)]
    pts = [(u + a * k, v + b * k) for a, b in half] + [(u - a * k, v + b * k) for a, b in reversed(half[1:-1])]
    s.poly(pts, depth)
    if paint:
        s.poly(pts, paint, "p")
    for sg in (1, -1):
        eye = [(u + sg * a * k, v + b * k) for a, b in ((0.08, 0.02), (0.17, 0.06), (0.15, -0.02))]
        nose = [(u + sg * a * k, v + b * k) for a, b in ((0.02, -0.30), (0.08, -0.27), (0.06, -0.34))]
        for q in (eye, nose):
            s.poly(q, 0.0)
            if paint:
                s.poly(q, 0, "p")


def side(left):
    s = Side(BOX, flip=not left)
    m = 1 if left else -1

    def at(y0, y1):
        return y0 if left else y1
    # ---- receiver
    if left:
        bison(s, -0.1450, 0.0690, 0.0240, -0.0003, 200)
        s.text(-0.1270, 0.0725, "BISON", 0.0130, -0.00032, 205, HEAVY, "lm")
        s.text(-0.1270, 0.0608, "GRANITE ARMS CO.", 0.0030, -0.0002, 160, anchor="lm", spacing=0.0003)
        s.text(-0.0820, 0.0730, "BK-12", 0.0052, -0.00024, 160, anchor="lm")
        for i in range(7):
            s.groove([(-0.0820 + i * 0.0050, 0.0560), (-0.0780 + i * 0.0050, 0.0660)], 0.0016, -0.0003)
        s.rrect(-0.0130, 0.0350, 0.0520, 0.0820, 0.003, -0.00022, line=0.0006)
        s.text(0.0110, 0.0710, "GA-12 77031", 0.0032, -0.0002, 150, anchor="mm", spacing=0.0002)
        s.text(0.0110, 0.0635, "12 GAUGE", 0.0028, -0.00018, 130, anchor="mm")
        s.text(-0.0640, 0.0150, "PUSH TO OPEN", 0.0021, -0.00016, 160, anchor="mm")
    else:
        s.text(-0.1060, 0.0460, "12 GAUGE / 70 MM SHELLS ONLY", 0.0025, -0.00018, 150, anchor="mm", spacing=0.0002)
        bison(s, 0.0180, 0.0690, 0.0220, -0.0003, 195)
        s.text(-0.0210, 0.0690, "BK-12", 0.0090, -0.0003, 200, HEAVY, "mm")
        s.groove([(-0.1780, 0.0500), (-0.1780, 0.0860)], 0.0006, -0.0003)
        s.text(-0.1660, 0.0680, "R3", 0.0034, -0.0002, 120, anchor="mm")
    s.groove([(-0.1900, 0.0330), (0.0480, 0.0330)], 0.0005, -0.0002)
    # ---- lower
    s.groove([(-0.1880, -0.0045), (-0.0760, -0.0045)], 0.0006, -0.00024)
    s.text(at(-0.1700, -0.0880), 0.0080, "TUBE FED / LOAD BELOW", 0.0024, -0.00018, 130, spacing=0.0002)
    s.rrect(-0.0200, 0.0280, 0.0060, 0.0200, 0.0025, -0.0002, line=0.0005)
    s.text(0.0040, 0.0130, "FIRE" if left else "SAFE", 0.0030, -0.00018, 200, anchor="mm")
    # ---- wrist
    s.groove([(0.0580, 0.0800), (0.0580, 0.0100)], 0.0007, -0.0003)
    s.text(0.0880, 0.0520, "BK", 0.0060, -0.00028, 110, HEAVY, "mm")
    # ---- band, barrel, tube
    s.groove([(-0.6590, 0.0580), (-0.6330, 0.0580)], 0.0005, -0.0002)
    s.text(-0.5400, 0.064, "12 GA  CYL BORE", 0.0032, -0.0002, 150, anchor="mm", spacing=0.0003)
    s.text(-0.4250, 0.064, "PROOF", 0.0026, -0.00018, 120, anchor="mm")
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


def top():
    s = Side((-TOP_BOX[3], -TOP_BOX[2], -TOP_BOX[1], -TOP_BOX[0]))
    y0, y1 = -0.185, 0.016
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
