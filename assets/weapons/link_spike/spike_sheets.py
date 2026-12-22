"""The link spike's drawn side sheets: seams, screws and marks on the grip shell (run with system Python)."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.17, 0.08, -0.03, 0.03)


def side(left):
    s = Side(BOX, flip=not left)
    s.groove([(-0.0205, -0.030), (-0.0205, 0.030)], 0.0006, -0.0003)          # panel seams round the shell
    s.groove([(0.0475, -0.030), (0.0475, 0.030)], 0.0006, -0.0003)
    s.groove([(-0.0205, 0.0088), (-0.0120, 0.0062), (0.0385, 0.0062), (0.0475, 0.0088)], 0.0005, -0.00026)
    s.text(-0.0100, 0.0092, "LK-2", 0.0036, -0.0002, 150, anchor="lm")
    s.text(0.0370, 0.0090, "LINK SPIKE", 0.0019, -0.00016, 120, anchor="rm", spacing=0.0001)
    s.save(os.path.join(HERE, "textures", f"sheet_{'left' if left else 'right'}.png"))


os.makedirs(os.path.join(HERE, "textures"), exist_ok=True)
side(True)
side(False)
