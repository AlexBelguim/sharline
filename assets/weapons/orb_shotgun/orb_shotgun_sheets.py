"""The orb shotgun's drawn side sheets: thin panel lines (run with system Python). No name or maker on it, only a row of dots."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
from sheets import Side  # noqa: E402

BOX = (-0.60, 0.20, -0.13, 0.25)
OUT = os.path.join(HERE, "textures")
SCALE, OX, OY = 0.00058, 322, 500            # as in orb_shotgun_shape.py


def q(px, py):
    return (-(px - OX) * SCALE, -(py - OY) * SCALE)


def arc(r, a0, a1, n=30, c=(604, 352)):
    return [q(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), c[1] - r * math.sin(math.radians(a0 + (a1 - a0) * i / n)))
            for i in range(n + 1)]


def side(left):
    s = Side(BOX, flip=not left)
    line = lambda pts, w=0.0007, d=-0.0003: s.groove([q(*p) for p in pts], w, d)
    line([(84, 280), (222, 257), (238, 270), (256, 291)])                      # the stock's shell
    line([(196, 243), (206, 322)], 0.0006)
    line([(296, 332), (480, 336), (494, 304)], 0.0006)                         # the side plate
    line([(410, 270), (470, 238), (590, 234)])                                 # the top shell
    s.groove(arc(119, 6, 84), 0.0006, -0.0003)                                 # round the ring
    s.groove(arc(119, -84, -6), 0.0006, -0.0003)
    s.groove(arc(130, 176, 262), 0.0007, -0.0003)                              # the frame, round the socket
    line([(862, 248), (862, 303)])                                             # the body
    line([(1126, 440), (1196, 440)])
    line([(880, 292), (1080, 292)], 0.0006)
    line([(960, 248), (980, 264), (1090, 264), (1106, 248)], 0.0006)
    line([(1216, 262), (1286, 262)])                                           # the block
    line([(1216, 494), (1286, 494)])
    line([(1232, 262), (1232, 494)], 0.0006)
    line([(790, 447), (1080, 447)], 0.0006)                                    # the pump
    line([(300, 418), (340, 420), (346, 456), (312, 478), (274, 540), (264, 590)], 0.0007)   # the grip's shell
    line([(130, 385), (350, 385), (372, 400)], 0.0007)                         # the frame
    for i in range(5):                                                         # the only marks
        u, v = q(985 + 20 * i, 277)
        s.disc(u, v, 0.0016 if i < 4 else 0.0026, -0.0003)
        s.disc(u, v, 0.0014 if i < 4 else 0.0024, 60, "p")
    s.save(os.path.join(OUT, "sheet_left.png" if left else "sheet_right.png"))


os.makedirs(OUT, exist_ok=True)
side(True)
side(False)
