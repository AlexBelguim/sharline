"""The holo sight's drawn sheets: seams, screws, engravings (system Python). Mount space, metres."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "gunlib"))
from sheets import Side  # noqa: E402

OUT = os.path.join(HERE, "textures", "rework")
BOX = (-0.045, 0.045, -0.010, 0.075)
REAR = (-0.030, 0.030, -0.010, 0.075)
os.makedirs(OUT, exist_ok=True)


def side(left):
    s = Side(BOX, flip=not left)
    # hood flank: a framed armour field with screws, behind it a vent
    s.rrect(0.0202, 0.0318, 0.0330, 0.0565, 0.0015, -0.00020, line=0.00045)
    s.screw(0.0225, 0.0540, 0.0013)
    s.screw(0.0295, 0.0355, 0.0013)
    if left:
        s.text(0.0260, 0.0472, "H1", 0.0046, -0.00026, 200, "BarlowCondensed-ExtraBold.ttf", "mm")
        s.text(0.0260, 0.0420, "1.25x", 0.0018, -0.00015, 170, anchor="mm")
        s.text(0.0140, 0.0238, "CR123", 0.0016, -0.00014, 170, anchor="mm")
    else:
        s.text(0.0260, 0.0470, "LASER", 0.0021, 0, 225, anchor="mm")
        s.text(0.0260, 0.0438, "CLASS 1", 0.0014, 0, 190, anchor="mm")
        s.poly([(0.0236, 0.0492), (0.0284, 0.0492), (0.0260, 0.0530)], 225, "p")
        s.poly([(0.0249, 0.0500), (0.0271, 0.0500), (0.0260, 0.0518)], 0, "p")
        s.text(0.0170, 0.0285, "U", 0.0016, -0.00014, 200, anchor="mm")
        s.text(0.0170, 0.0140, "R", 0.0016, -0.00014, 200, anchor="mm")
    s.groove([(-0.0335, 0.0165), (-0.0020, 0.0165)], 0.0004, -0.0002)
    s.text(-0.0100, 0.0190 if left else 0.0195, "SL 4417", 0.0016, -0.00014, 130, anchor="mm")
    s.save(os.path.join(OUT, "holo_left.png" if left else "holo_right.png"))


def rear():
    s = Side(REAR, flip=True)
    # a hairline round the window frame, the button plate's marks
    s.rrect(-0.0187, 0.0187, 0.0343, 0.0612, 0.0056, -0.00012, line=0.0003)
    for x, t in ((0.0085, "+"), (-0.0085, "-")):
        s.text(x, 0.0168, t, 0.0022, 0, 210, anchor="mm")
    s.text(0.0, 0.0163, "PWR", 0.0013, 0, 190, anchor="mm")
    s.save(os.path.join(OUT, "holo_rear.png"))


def top():
    s = Side((-0.030, 0.030, -0.045, 0.045))
    s.rrect(-0.0140, 0.0140, -0.0305, -0.0212, 0.0015, -0.00018, line=0.0004)
    s.text(0.0, -0.0258, "SHORELINE OPTICS", 0.0017, -0.00016, 170, anchor="mm", spacing=0.0002)
    s.ribs(0.0010, 0.0150, 0.0150, 0.0270, 0.0021, 0.0009, -0.0002)
    s.save(os.path.join(OUT, "holo_top.png"), as_top=True)


side(True)
side(False)
rear()
top()
