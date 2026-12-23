"""LANDFALL VALLEY v0.3 (STORY_LAYOUT.md): the numbers the game is generated from. The places, the streets, the
village's lots, the drops and the extracts are story_layout.py's (the approved plan); this file adds the ground's
shape and the royale, and keeps the names gen.py and gen_dressing.py read. v0.2's file is layout_v02.py.

Design frame: metres, x east, y north, z up, origin at the play area's south-west corner.
"""
import math

import story_layout as S

W, H = S.SIZE, S.SIZE           # play area: 800 x 800
C = S.SQUARE_C                  # the centre: Landfall Square
SPRINT = 7.0

# ---------------------------------------------------------------- the river
RIVER = [tuple(map(float, p)) for p in S.RIVER]
RIVER_W = S.RIVER_W
RIVER_BED = -1.5
BANK_IN, BANK_OUT = 2.0, 12.0

# crossings: (id, name, (x, y) the middle, kind, the plan's two ends)
CROSSINGS = [(bid, name, ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0), kind, (a, b)) for bid, name, kind, a, b in S.BRIDGES]

# ---------------------------------------------------------------- streets, places, lots
STREETS = S.STREETS             # (name, kind, width, points); kind: high, street, lane, track, path
ROADS = {name: pts for name, kind, w, pts in S.STREETS}
PLACES = S.PLACES
LOTS = S.lots() + S.CLOSE_LOTS
HIGHWAY_LINE_X = 783.0

WOODS = [("wood_%d" % k, poly) for k, poly in enumerate(S.WOODS)]
FIELDS = [(crop, rect) for rect, crop in S.FIELDS]
# the power line: from the Substation on Pylon Hill down past the Gas Station to the Water Works
PYLONS = [(694, 700), (718, 630), (728, 560), (730, 452), (702, 402)]

# ---------------------------------------------------------------- relief
VALLEY_Z = 3.5
# (name, (x, y), height m, half-height radius m, note)
HILLS = [
    ("Silo Rise", (150, 270), 18.0, 110.0, "the Silo Farm on its shoulder, the silo on the yard's east side"),
    ("Pylon Hill", (690, 712), 26.0, 95.0, "the Substation on top; the line runs down to the works"),
    ("North Ridge", (250, 785), 18.0, 120.0, "the North Woods' ridge over the river; the Logging Camp on it"),
    ("Orchard Bank", (565, 150), 10.0, 90.0, "the orchard's rows down its west face"),
]
HOLLOWS = []
# the town's terrace over the river (the old 'centre' block of the terrain: one terrace, no pad on top)
CENTRE_HILL = [("the town terrace", 150.0, 6.0), ("(no upper terrace)", 1.0, 6.0)]
CENTRE_FACE = 1.0
RAMP_W, RAMP_RUN, RAMP_SIDE, RAMP_START = 0.1, 0.5, 50.0, 0.0
DIKE_Y = (0, 28)
DIKE_TOP = 8.0
HIGHWAY_X = (770, 800)
HIGHWAY_TOP = 12.0

# ---------------------------------------------------------------- drops, extracts, royale
DROPS = S.DROPS
EXTRACTS = [(xid, name, at, cond) for xid, name, at, cond in S.EXTRACTS]
END_JITTER = 12.0
# (phase, wait s, shrink s, radius m, damage /s)
PHASES = [(1, 130, 50, 330, 5), (2, 90, 45, 215, 8), (3, 80, 40, 135, 12), (4, 70, 35, 78, 16),
          (5, 60, 30, 36, 20), (6, 50, 30, 0, 25)]
DROP_BAND = 0.62


def dist(a, b):
    return math.hypot(a[0] - b[0], a[1] - b[1])


def _river_dist(x, y):
    best = 1e9
    for (ax, ay), (bx, by) in zip(RIVER, RIVER[1:]):
        dx, dy = bx - ax, by - ay
        t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)))
        best = min(best, math.hypot(x - ax - t * dx, y - ay - t * dy))
    return best


def _smooth(a, b, v):
    t = max(0.0, min(1.0, (v - a) / (b - a)))
    return t * t * (3 - 2 * t)


def height(x, y):
    """The designed ground height (z) at (x, y), before the pads (vetf_map_landfall ground::natural_in)."""
    z = VALLEY_Z
    rd = _river_dist(x, y)
    z += 6.0 * _smooth(20.0, 250.0, rd)
    for name, (hx, hy), h, r, note in HILLS:
        d2 = ((x - hx) ** 2 + (y - hy) ** 2) / (r * r)
        z += h * math.exp(-0.693 * d2)
    for name, (hx, hy), h, r in HOLLOWS:
        d2 = ((x - hx) ** 2 + (y - hy) ** 2) / (r * r)
        z += h * math.exp(-0.693 * d2)
    z += 1.5 * math.sin(x / 61.0 + 0.7) * math.cos(y / 47.0 - 0.3)
    dc = math.hypot(x - C[0], y - C[1])
    (_, r1, z1), (_, r2, z2) = CENTRE_HILL
    zc = z1 * (1.0 - _smooth(r1 - 10.0, r1 + 60.0, dc))
    if dc < r2 + CENTRE_FACE:
        zc = max(zc, z1 + (z2 - z1) * (1.0 - _smooth(r2, r2 + CENTRE_FACE, dc)))
    dy = y - C[1]
    if r2 - 1.0 < dy < RAMP_START + RAMP_RUN + 1.0:
        t = min(1.0, max(0.0, (dy - RAMP_START) / RAMP_RUN))
        zr = z2 - (z2 - z1) * t - max(0.0, abs(x - C[0]) - RAMP_W / 2) * RAMP_SIDE
        zc = max(zc, zr)
    z = max(z, VALLEY_Z + zc)
    half = RIVER_W / 2
    out = max(BANK_OUT, 2.8 * (z - RIVER_BED) - BANK_IN)
    if rd < half + out:
        z = RIVER_BED + (z - RIVER_BED) * _smooth(half - BANK_IN, half + out, rd)
    if y < DIKE_Y[1]:
        z = max(z, DIKE_TOP * (1.0 - _smooth(DIKE_Y[1] - 14, DIKE_Y[1], y)) + z * _smooth(DIKE_Y[1] - 14, DIKE_Y[1], y))
    w = max(18.0, 2.8 * abs(z - HIGHWAY_TOP))
    if HIGHWAY_X[0] - w < x:
        k = _smooth(HIGHWAY_X[0] - w, HIGHWAY_X[0], x)
        z = z * (1 - k) + HIGHWAY_TOP * k
    return z
