"""HORIZON's drawn side sheets: the thin panel lines of the drawing (run with system Python). No name or maker on it: nobody
knows who built it, so its marks are only a row of dots."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.31, 0.07, -0.13, 0.17)
OUT = os.path.join(HERE, "textures")
SCALE, OX, OY = 0.000397, 365, 480           # as in horizon_shape.py


def q(px, py):
    return (-(px - OX) * SCALE, -(py - OY) * SCALE)


def arc(r, a0, a1, n=30, c=(832, 372)):
    return [q(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), c[1] - r * math.sin(math.radians(a0 + (a1 - a0) * i / n)))
            for i in range(n + 1)]


def side(left):
    s = Side(BOX, flip=not left)
    line = lambda pts, w=0.00055, d=-0.0003: s.groove([q(*p) for p in pts], w, d)
    line([(536, 163), (606, 134), (700, 131), (836, 130)])                       # along the top shell's crest
    line([(836, 130), (930, 143), (1000, 163), (1080, 200), (1080, 362)])        # the upper gate
    line([(1080, 384), (1078, 476), (1048, 534), (985, 576), (930, 600), (836, 612)])
    line([(316, 243), (590, 243), (640, 272)])                                   # the side shell
    line([(462, 325), (600, 325)])
    line([(612, 548), (578, 632), (596, 664), (636, 640), (688, 622)])           # the toe
    line([(724, 612), (836, 612)])
    line([(326, 392), (396, 404), (402, 446), (358, 486), (332, 536), (312, 594)])   # the grip's shell
    s.groove(arc(199, 92, 146), 0.0005, -0.00025)                                # round the ring
    s.groove(arc(199, -88, 88), 0.0005, -0.00025)
    s.groove(arc(199, 224, 268), 0.0005, -0.00025)
    for i in range(5):                                                           # the only marks
        u, v = q(486 + 17 * i, 306)
        s.disc(u, v, 0.0013 if i < 4 else 0.0021, -0.0003)
        s.disc(u, v, 0.0011 if i < 4 else 0.0019, 60, "p")
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


os.makedirs(OUT, exist_ok=True)
side(True)
side(False)
