#!/usr/bin/env python3
"""HULLFALL's story data and dressing (design/maps/colony_wreck/STORY_LAYOUT.md, approved in DIRECTION_LOG 72).

Writes, from the tables below:
- `story.ron`: what the map's code reads (embedded by `vetf_map_hullfall::story`): the forest's stands, the roads
  and their state, the places big and small, the nests, the long lanes, the claim line and its gates, the thrown
  wreckage and the spawn routes. The trees, the ground's paint and the story tests come from it.
- `dressing/*.ron`: the kit layer, one document per zone (MAP_KIT 3.1).

Run it from anywhere: `python gen_dressing.py`. Then `kit_check hullfall` must be clean. Design frame: x east,
y north, z up, metres; yaw 0 = east, counter-clockwise. Edit the tables here, not the .ron files.
"""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "dressing")

# ------------------------------------------------------------------------------------------------ the scar's frame
S0 = (870.0, 640.0)
_d = (-0.829, -0.559)
_l = math.hypot(*_d)
D = (_d[0] / _l, _d[1] / _l)
N = (-D[1], D[0])
SCAR_W = [(0, 10), (40, 26), (110, 30), (250, 28), (440, 34), (560, 32), (650, 32)]


# The scar's bends (the sim's `layout::BENDS`): from s, to s, how far its middle swings to the south-east (m). None
# along a hull section.
BENDS = [(110.0, 247.0, 13.0), (436.0, 552.0, -10.0)]


def bend(s):
    return sum(out * math.sin(math.pi * (s - a) / (b - a)) ** 2 for a, b, out in BENDS if a < s < b)


def q(s, t=0.0):
    """The point `s` metres along the scar and `t` across from its middle (the sim's `layout::q`)."""
    t += bend(s)
    return (S0[0] + D[0] * s + N[0] * t, S0[1] + D[1] * s + N[1] * t)


def st(p):
    r = (p[0] - S0[0], p[1] - S0[1])
    s = r[0] * D[0] + r[1] * D[1]
    return (s, r[0] * N[0] + r[1] * N[1] - bend(s))


def scar_w(s):
    s = min(max(s, 0.0), 650.0)
    for (a, wa), (b, wb) in zip(SCAR_W, SCAR_W[1:]):
        if s <= b:
            return wa + (wb - wa) * (s - a) / (b - a)
    return SCAR_W[-1][1]


SCAR_DEG = math.degrees(math.atan2(D[1], D[0]))   # the scar's bearing (toward the gorge)
CRATER = q(391.5, 120.0)


def f(v):
    return ("%.2f" % v).rstrip("0").rstrip(".") if isinstance(v, float) else str(v)


def val(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, str):
        return '"%s"' % v
    if isinstance(v, tuple):
        return "(%s)" % ", ".join(val(x) for x in v)
    if isinstance(v, list):
        return "[%s]" % ", ".join(val(x) for x in v)
    return f(float(v)) if isinstance(v, float) else str(v)


def seg_dist(p, a, b):
    ab = (b[0] - a[0], b[1] - a[1])
    l2 = ab[0] ** 2 + ab[1] ** 2
    k = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2))
    return math.dist(p, (a[0] + ab[0] * k, a[1] + ab[1] * k))


def line_dist(p, pts):
    return min(seg_dist(p, a, b) for a, b in zip(pts, pts[1:]))


def inside(p, poly):
    c = False
    for i in range(len(poly)):
        a, b = poly[i], poly[i - 1]
        if (a[1] > p[1]) != (b[1] > p[1]):
            x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
            if p[0] < x:
                c = not c
    return c


def offset(pts, d):
    """The polyline moved `d` metres to its left."""
    out = []
    for i, p in enumerate(pts):
        a, b = pts[max(i - 1, 0)], pts[min(i + 1, len(pts) - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        n = math.hypot(dx, dy)
        out.append((p[0] - dy / n * d, p[1] + dx / n * d))
    return out


def clip(poly, a, b):
    """The part of `poly` left of the line a -> b (Sutherland-Hodgman, one half plane)."""
    def side(p):
        return (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    out = []
    for i in range(len(poly)):
        p, c = poly[i - 1], poly[i]
        sp, sc = side(p), side(c)
        if sc >= 0:
            if sp < 0:
                k = sp / (sp - sc)
                out.append((p[0] + (c[0] - p[0]) * k, p[1] + (c[1] - p[1]) * k))
            out.append(c)
        elif sp >= 0:
            k = sp / (sp - sc)
            out.append((p[0] + (c[0] - p[0]) * k, p[1] + (c[1] - p[1]) * k))
    return out


def along(pts, every, start=0.0):
    """Points every `every` m along a polyline, with the bearing there."""
    out, carry = [], start
    for a, b in zip(pts, pts[1:]):
        L = math.dist(a, b)
        yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        x = carry
        while x <= L:
            k = x / L
            out.append(((a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k), yaw))
            x += every
        carry = x - L
    return out


def plen(pts):
    return sum(math.dist(a, b) for a, b in zip(pts, pts[1:]))


# ------------------------------------------------------------------------------------------------ the story's tables
# The forest's stands (STORY_LAYOUT 4): polygons over the old stand that covers everything else.
BURN = [q(262, -34), (628, 560), (640, 610), (668, 650), (780, 684), (892, 692), (922, 626), (878, 524),
        q(60, 46), q(110, 62), q(200, 72), q(268, 52), q(268, 30), q(110, 30), q(40, 26), q(0, 10), q(40, -26),
        q(110, -24)]
ROWS = {  # id: (polygon, row bearing in design degrees, name)
    "block_4": ([(432, 562), (538, 596), (562, 502), q(450, -50), q(556, -48), (332, 400), (304, 470), (292, 556),
                 (330, 588)], SCAR_DEG, "Block 4"),
    "block_8": ([(110, 60), (300, 40), (330, 120), (285, 160), (112, 186)], 168.0, "Block 8"),
    "block_11": ([(700, 40), (880, 40), (900, 120), (850, 232), (770, 176), (690, 120)], 90.0, "Block 11"),
}
THICKETS = {  # id: (polygon, name)
    "mill_thicket": ([(520, 318), (445, 277), (390, 238), (400, 185), (450, 176), (540, 192), (548, 262)],
                     "the Mill Thicket"),
    "rim_belt": ([(188, 600), (214, 600), (240, 470), (252, 420), (216, 420), (200, 470)], "the Rim Belt"),
    "block_10": ([(850, 250), (930, 236), (955, 300), (900, 350), (840, 320)], "Block 10"),
    "old_burn": ([(480, 700), (628, 690), (640, 742), (500, 760)], "the Old Burn"),
}
CUTS = {  # open on purpose
    "west_cut": ([(115, 192), (285, 166), (302, 226), (276, 290), (120, 284)], 75.0, "the West Cut (Block 7)"),
    "dish_block": ([(905, 60), (998, 60), (998, 186), (930, 190), (900, 130)], 10.0, "Dish Block"),
}
# the Screen: the strip of old stand the fire did not reach, between the camp and the holds
SCREEN = [(566, 600), (628, 566), (632, 528), q(330, -40), (566, 506)]

# Roads: (name, state, width, points). "used": the claim's trucks and the crawler; "old": eleven winters unused.
ROADS = [
    ("Haul Road", "used", 7.0, [(1000, 470), (905, 430), (830, 330), (745, 232), (605, 160), (485, 128), (412, 108),
                                (330, 138), (180, 170), (58, 198)]),
    ("Fire Road", "used", 6.0, [(905, 430), (884, 520), (930, 625), (898, 700), (780, 692), (650, 652), (548, 606)]),
    ("Recovery Track", "used", 6.0, [(548, 606), (548, 600), (600, 540), q(262, -44), q(262, -18)]),
    ("Mast Spur", "used", 4.0, [(700, 668), (716, 716), (700, 754)]),
    ("Tail Spur", "used", 5.0, [(926, 632), q(-30, -14), q(22, -17)]),
    ("Crater Cut", "used", 5.0, [(700, 215), (660, 232), (626, 258), (616, 286)]),
    ("Ranger's Trail", "old", 4.0, [(548, 606), (420, 572), (300, 600), (248, 610)]),
    ("West Bank Track", "old", 4.0, [(242, 610), (150, 560), (118, 520), (90, 380), (70, 260), (58, 198)]),
    ("Lookout Track", "old", 4.0, [(500, 596), (470, 650), (446, 690), (432, 726)]),
    ("Dish Spur", "old", 4.0, [(800, 296), (870, 205), (940, 150), (976, 118)]),
    ("Mill Ride", "old", 6.0, [(488, 178), (481, 300), q(500, 36)]),
    ("Crest Path", "old", 2.0, [(432, 736), (500, 764), (600, 770), (700, 762)]),
    ("Skid Trail", "old", 3.0, [(250, 262), (190, 240), (150, 215), (58, 198)]),
    ("Rim Path", "old", 2.0, [(242, 612), (214, 676), (192, 733)]),
    ("Junction Cut", "used", 5.0, [q(420, 52), q(420, 24)]),
]
# the spawn routes (STORY_LAYOUT 11.6)
ROUTES = [
    [(8, 650), (150, 620), (242, 610), (300, 600), (420, 572), (500, 520), q(470, -34)],
    [(8, 380), (88, 380), (70, 260), (120, 186), (330, 138), (412, 108), (486, 176), (481, 300)],
    [(300, 8), (350, 100), (412, 108)],
    [(900, 792), (905, 700), (924, 640), q(20, -18)],
    [(992, 300), (905, 420), (800, 405), (682, 392), (650, 350)],
    [(818, 8), (780, 140), (742, 196), (700, 215), (626, 258)],
]
LANES = [((488, 180), (482, 298)), ((326, 140), (184, 170)), ((656, 656), (776, 692))]

CAMP, LOOKOUT, MAST, PINEWATCH, SAWMILL = (540, 600), (430, 735), (700, 762), (905, 430), (485, 135)
LIFEBOAT, RANGER, LANDING, DISH, ROPEHEAD = (742, 196), (118, 520), (58, 198), (976, 118), (652, 702)

# big places: id, name, centre, radius of its footprint (m), tier
BIG = [
    ("tail", "The Tail", q(67, 0), 40, "L3"), ("ember", "Ember Field", q(177, 0), 60, "L2"),
    ("hold_aft", "Hold Aft", q(292, 0), 42, "L3"), ("hold_fore", "Hold Fore", q(391, 2), 42, "L3"),
    ("furrow", "The Furrow", q(495, 0), 55, "L2"), ("bow", "The Bow", q(605, 0), 45, "L3"),
    ("listener", "The Listener", CRATER, 60, "L4"), ("camp", "Recovery Camp", CAMP, 45, "L2"),
    ("lookout", "Fire Lookout", LOOKOUT, 20, "L1"), ("mast", "Ridge Mast", MAST, 20, "L1"),
    ("pinewatch", "Pinewatch", PINEWATCH, 55, "L2"), ("sawmill", "Sawmill", SAWMILL, 45, "L2"),
    ("lifeboat", "The Lifeboat", LIFEBOAT, 15, "L3"), ("ranger", "Ranger Post", RANGER, 20, "L1"),
    ("first_camp", "First Camp", LANDING, 38, "L1"), ("freight_pad", "Freight Pad", DISH, 20, "L1"),
]
DEADMAN = (425.0, 458.0)
FIN = (300.0, 470.0)
# small places: id, name, kind, point, layer
SMALL = [
    ("p01", "The Shear", "the_shear", (905, 668), "F"), ("p02", "Ropeway foot", "ropeway_foot", (902, 512), "C"),
    ("p03", "Bogged log truck", "stranded_vehicle", (808, 694), "C"),   # (east of the Burn's lane)
    ("p04", "The Hot Spot", "thrown_tank", (735, 628), "F"), ("p05", "Pod in the pines", "thrown_pod", (660, 690), "F"),
    ("p06", "Tarp camp", "camp", (285, 592), "U"), ("p07", "The drive fin", "thrown_fin", FIN, "F"),
    ("p08", "Bee yard", "bee_yard", (335, 700), "D"), ("p09", "Ranger's truck", "stranded_vehicle", (88, 400), "D"),
    ("p10", "The feller", "machine_at_work", (190, 240), "D"), ("p11", "Far anchor", "ropeway_anchor", (262, 392), "C"),
    ("p12", "Spilled load", "stranded_vehicle", (372, 126), "D"), ("p13", "Sunk pod", "thrown_pod", (352, 212), "F"),
    ("p14", "Deer stand", "deer_stand", (572, 222), "D"), ("p15", "Bogged bowser", "stranded_vehicle", (640, 246), "C"),
    ("p16", "The Spill", "thrown_pod", (682, 392), "F"), ("p17", "Survey van", "stranded_vehicle", (800, 405), "C"),
    ("p18", "East gate", "gate", (978, 470), "D"), ("p19", "Planters' trailer", "camp", (862, 170), "D"),
    ("p20", "The deadman", "deadman", DEADMAN, "C"), ("p21", "Gauging hut", "works", (190, 735), "D"),
]
# nests: id, name, where, bearing, half angle, range, the floor's height (STORY_LAYOUT 4's table: absolute, or over
# the ground for the deer stand)
NESTS = [
    ("N1", "Fire Lookout cab", LOOKOUT, -52.0, 10.0, 320.0, 40.0, False),
    ("N2", "Ropeway Head", ROPEHEAD, -99.0, 6.0, 232.0, 22.0, False),
    ("N3", "Tail roof hatch", q(67, 0), 214.0, 13.0, 212.0, 28.0, False),
    ("N4", "Bow bridge", q(636, 0), 214.0, 27.0, 214.0, 14.0, False),
    ("N5", "Deer Stand", (574, 220), 68.0, 21.0, 112.0, 6.0, True),   # the watchtower's cab floor
]
UNLINKED = [(896, 440), (500, 146), (124, 528), (748, 206), (285, 592)]


def claim_line():
    """The claim line: 75 m either side of the scar's axis, round the first touch, bulging out round the crater (its
    far side, so the crater and the survey site at the Cut Gate are inside), ending at the gorge on both sides of the
    Bow (the open end is the gorge: the last point and the first). The plan's table drew the bulge on the near side
    (a dent that left the crater out); STORY_LAYOUT 8.2's text and the Cut Gate want it outside."""
    c, r = CRATER, 60.0
    north = [q(s, -76) for s in range(-26, 616, 20)] + [q(616, -76), q(628, -40)]
    south = [q(628, 40)] + [q(s, 76) for s in range(616, -27, -20)]
    k = next(i for i, p in enumerate(south) if math.dist(p, c) < r + 6)
    out = [p for p in south if math.dist(p, c) >= r + 6]
    # where the line t = 76 meets the circle: the crater sits 44 m beyond it
    far = math.degrees(math.atan2(N[1], N[0]))          # away from the scar
    half = math.degrees(math.acos((120.0 - 76.0) / r))   # from the far direction to each meeting point
    a0, a1 = far - (180.0 - half), far + (180.0 - half)  # the west meeting point, round the far side, the east one
    n = int((a1 - a0) / 12.0)
    bulge = [(c[0] + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)),
              c[1] + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
    if math.dist(bulge[0], out[k - 1]) > math.dist(bulge[-1], out[k - 1]):
        bulge.reverse()
    south = out[:k] + bulge + out[k:]
    cap = [q(-40, 50), q(-58, 0), q(-40, -50)]
    # from the gorge on the south side, round the first touch, back to the gorge on the north side
    return south + cap + north


CLAIM = claim_line()


def crossing(road, near):
    """Where a road crosses the claim line (the crossing nearest `near`)."""
    pts = next(p for n, _s, _w, p in ROADS if n == road)
    best = None
    for a, b in zip(pts, pts[1:]):
        for c, d in zip(CLAIM, CLAIM[1:]):
            r, s_ = (b[0] - a[0], b[1] - a[1]), (d[0] - c[0], d[1] - c[1])
            den = r[0] * s_[1] - r[1] * s_[0]
            if abs(den) < 1e-9:
                continue
            k = ((c[0] - a[0]) * s_[1] - (c[1] - a[1]) * s_[0]) / den
            u = ((c[0] - a[0]) * r[1] - (c[1] - a[1]) * r[0]) / den
            if 0 <= k <= 1 and 0 <= u <= 1:
                x = (a[0] + r[0] * k, a[1] + r[1] * k)
                if best is None or math.dist(x, near) < math.dist(best, near):
                    best = x
    return best


# the three gates where the claim's tracks cross the line (STORY_LAYOUT 8.2): the Recovery Track, the Fire Road
# where it comes in to the Tail Spur from the north, the Crater Cut
GATES = {"north_gate": crossing("Recovery Track", q(262, -76)), "tail_gate": crossing("Fire Road", (907, 574)),
         "cut_gate": crossing("Crater Cut", (618, 262))}

# thrown wreckage (STORY_LAYOUT 3, test 14): id, kind, where, yaw, lift (m over the ground), the trace if outside the
# throw. Pods, plates and the fin are built by the map's code; the tank is a kit piece.
SUNK_POD = (355.5, 214.0)   # on the gravel bar beside the river, half under
SPILL = [(q(292, 80 + 25 * k)[0], q(292, 80 + 25 * k)[1]) for k in range(3)]
WRECKAGE = [
    ("fin", "fin", FIN, 70.0, 0.0, "gouges"),
    ("pod_in_pines", "pod", (660, 690), 35.0, 3.4, "topped"),
    ("sunk_pod", "pod", SUNK_POD, 70.0, 0.0, ""),
    ("hot_spot_tank", "tank", (735, 628), 120.0, 0.0, "burn"),   # the fire it lit runs back to the scar
    ("spill_1", "pod", SPILL[0], SCAR_DEG + 80, 0.0, ""),
    ("spill_2", "pod", SPILL[1], SCAR_DEG + 65, 0.0, ""),
    ("spill_3", "pod", SPILL[2], SCAR_DEG + 95, 0.0, ""),
    ("ember_plate_1", "plate", q(122, -24), SCAR_DEG + 20, 0.0, ""),
    ("ember_plate_2", "plate", q(205, 44), SCAR_DEG - 30, 0.0, ""),
]
# the fin's skip gouges: in a line from the fin back toward the Furrow
_fur = q(495, 0)
FIN_GOUGES = [(FIN[0] + (_fur[0] - FIN[0]) * k, FIN[1] + (_fur[1] - FIN[1]) * k) for k in (0.22, 0.45, 0.68)]
# the pod's trace: three topped pines in a line from it back toward the scar (it tore through their crowns)
POD_TRACE = [(672, 672), (684, 654), (697, 636)]


# ------------------------------------------------------------------------------------------------ keeping routes open
# a colliding piece may not stand in a path tagged `route` (the kit check's `route_blocked`): pieces are kept a
# margin clear of every road and track, moved off it when they would stand in it, lines are cut where they cross
ROUTE_MARGIN = 0.6
ART_ONLY = {"chute_canopy", "thicket", "flag_line", "road_ribbon", "tree_snag_art"}


def route_lines():
    return [(pts, w / 2.0) for _n, _s, w, pts in ROADS]


def footprint(x, y, size, yaw, step=0.75):
    """Points over a box's footprint."""
    c, s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    hl, hw = size[0] / 2.0, size[1] / 2.0
    nu, nv = max(1, math.ceil(2 * hl / step)), max(1, math.ceil(2 * hw / step))
    out = []
    for i in range(nu + 1):
        u = -hl + 2 * hl * i / nu
        for j in range(nv + 1):
            v = -hw + 2 * hw * j / nv
            out.append((x + c * u - s * v, y + s * u + c * v))
    return out


def route_hit(pts, margin=ROUTE_MARGIN):
    """The road a set of points stands in (with its nearest point), or None. (The check grows a piece's box by the
    road's half width along each of its axes, so a corner is clear only at the half width times root two.)"""
    for rp, hw in route_lines():
        for p in pts:
            if line_dist(p, rp) < hw * 1.42 + margin:
                return rp, p
    return None


def nearest_on(p, pts):
    best = None
    for a, b in zip(pts, pts[1:]):
        ab = (b[0] - a[0], b[1] - a[1])
        l2 = ab[0] ** 2 + ab[1] ** 2
        k = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / l2))
        c = (a[0] + ab[0] * k, a[1] + ab[1] * k)
        if best is None or math.dist(p, c) < math.dist(p, best):
            best = c
    return best


def off_routes(x, y, size, yaw, extra=()):
    """(x, y) moved the least way off every road so the box stands clear (None: it could not be)."""
    for _ in range(40):
        pts = footprint(x, y, size, yaw)
        for e in extra:
            pts += footprint(*e)
        hit = route_hit(pts)
        if hit is None:
            return x, y
        rp, p = hit
        c = nearest_on((x, y), rp)
        dx, dy = x - c[0], y - c[1]
        n = math.hypot(dx, dy)
        if n < 1e-6:
            a, b = rp[0], rp[1]
            dx, dy, n = -(b[1] - a[1]), b[0] - a[0], math.dist(a, b)
        x, y = x + dx / n * 0.5, y + dy / n * 0.5
    return None


# ------------------------------------------------------------------------------------------------ the kit documents
class Doc:
    def __init__(self, name, about):
        self.name, self.about = name, about
        self.pieces, self.paths, self.areas, self.rules = [], [], [], []
        self.ids = set()
        self.moved = []

    def note(self, text):
        self.pieces.append("        // " + text)

    def rule_note(self, text):
        self.rules.append("        // " + text)

    def piece(self, id, kit, x, y, size, yaw=0.0, z=0.0, settings=None, collides=None, tilt=None, on_ground=True,
              fixed=False):
        assert id not in self.ids, id
        self.ids.add(id)
        # (`fixed`: a building a track ends at stands where it is)
        if collides is not False and kit not in ART_ONLY and z < 2.4 and not fixed:
            moved = off_routes(x, y, size, yaw)
            assert moved is not None, id
            if math.dist(moved, (x, y)) > 0.01:
                self.moved.append((id, round(math.dist(moved, (x, y)), 1)))
            x, y = moved
        s = '        (id: "%s", kit: "%s", position: [%s, %s, %s], dimensions_m: [%s, %s, %s], yaw_deg: %s' % (
            id, kit, f(float(x)), f(float(y)), f(float(z)), f(float(size[0])), f(float(size[1])), f(float(size[2])),
            f(float(yaw % 360.0)))
        if tilt:
            s += ", tilt_deg: [%s, %s]" % (f(float(tilt[0])), f(float(tilt[1])))
        if on_ground:
            s += ", on_ground: true"
        if collides is not None:
            s += ", collides: %s" % val(collides)
        if settings:
            s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
        self.pieces.append(s + "),")

    def line(self, id, kit, pts, size_wh, max_len, settings=None, gap=0.0, min_len=None, **kw):
        """A run of straight pieces along a polyline, each at most `max_len` long (+X along the run), cut where it
        crosses a road (a gap the road's width and a margin)."""
        cut = []
        clear = size_wh[0] / 2.0 + ROUTE_MARGIN + 0.3
        for a, b in zip(pts, pts[1:]):
            L = math.dist(a, b)
            k = max(1, math.ceil(L / 0.5))
            ok = [route_hit([(a[0] + (b[0] - a[0]) * i / k, a[1] + (b[1] - a[1]) * i / k)], clear) is None
                  for i in range(k + 1)]
            i = 0
            while i <= k:
                if not ok[i]:
                    i += 1
                    continue
                j = i
                while j + 1 <= k and ok[j + 1]:
                    j += 1
                pa = (a[0] + (b[0] - a[0]) * i / k, a[1] + (b[1] - a[1]) * i / k)
                pb = (a[0] + (b[0] - a[0]) * j / k, a[1] + (b[1] - a[1]) * j / k)
                cut.append((pa, pb))
                i = j + 1
        if min_len is None:
            min_len = 10.0 if kit == "pole_line" else 2.0
        n = 0
        for a, b in cut:
            length = math.dist(a, b)
            if length < min_len + gap:
                continue
            k = max(1, math.ceil(length / max_len))
            yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
            for i in range(k):
                t0, t1 = i / k, (i + 1) / k
                cx = a[0] + (b[0] - a[0]) * (t0 + t1) / 2
                cy = a[1] + (b[1] - a[1]) * (t0 + t1) / 2
                self.piece("%s_%d" % (id, n), kit, cx, cy, (length / k - gap, size_wh[0], size_wh[1]), yaw,
                           settings=settings, **kw)
                n += 1
        return n

    def area_piece(self, id, kit, outline, h, settings=None):
        assert id not in self.ids, id
        self.ids.add(id)
        st_ = ""
        if settings:
            st_ = ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
        self.pieces.append('        (id: "%s", kit: "%s", outline: [%s], on_ground: true%s),' % (
            id, kit, ", ".join("[%s, %s]" % (f(float(x)), f(float(y))) for x, y in outline), st_))

    def ribbon(self, id, kit, pts, width, settings=None, step=6.0, max_len=380.0):
        pts = [(float(x), float(y)) for x, y in pts]
        dense = [pts[0]]
        for a, b in zip(pts, pts[1:]):
            k = max(1, math.ceil(math.dist(a, b) / step))
            dense += [(a[0] + (b[0] - a[0]) * i / k, a[1] + (b[1] - a[1]) * i / k) for i in range(1, k + 1)]
        runs, run, far = [], [dense[0]], 0.0
        for a, b in zip(dense, dense[1:]):
            far += math.dist(a, b)
            run.append(b)
            if far >= max_len:
                runs.append(run)
                run, far = [b], 0.0
        if len(run) > 1:
            runs.append(run)
        for n, run in enumerate(runs):
            pid = "%s_%d" % (id, n) if len(runs) > 1 else id
            assert pid not in self.ids, pid
            self.ids.add(pid)
            st_ = ""
            if settings:
                st_ = ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
            self.pieces.append('        (id: "%s", kit: "%s", points: [%s], width_m: %s, on_ground: true%s),' % (
                pid, kit, ", ".join("[%s, %s, 0]" % (f(x), f(y)) for x, y in run), f(float(width)), st_))

    def path(self, id, pts, width, tags):
        self.paths.append('        (id: "%s", points: [%s], width_m: %s, tags: [%s]),' % (
            id, ", ".join("[%s, %s, 0]" % (f(float(p[0])), f(float(p[1]))) for p in pts), f(float(width)),
            ", ".join('"%s"' % t for t in tags)))

    def area(self, id, outline, tags):
        self.areas.append('        (id: "%s", outline: [%s], tags: [%s]),' % (
            id, ", ".join("[%s, %s]" % (f(float(p[0])), f(float(p[1]))) for p in outline),
            ", ".join('"%s"' % t for t in tags)))

    def rule(self, text):
        self.rules.append("        " + text.strip() + ",")

    def write(self):
        out = ["// HULLFALL's dressing: %s" % self.about,
               "// Written by ../gen_dressing.py from the story layout's tables: edit that, not this file.", "(",
               "    schema: 2,", '    map_id: "hullfall",', "    seed: 3138,",
               "    env: (wind_from_deg: 270.0),"]
        for key, items in (("areas", self.areas), ("paths", self.paths), ("pieces", self.pieces),
                           ("rules", self.rules)):
            if items:
                out += ["    %s: [" % key] + items + ["    ],"]
        out.append(")")
        MOVED.extend(self.moved)
        with open(os.path.join(OUT, self.name + ".ron"), "w", encoding="utf-8", newline="\n") as fh:
            fh.write("\n".join(out) + "\n")


class RP(str):
    """A rule's piece, written out; it remembers its box for the route check."""
    pass


def P(kit, size=None, at=None, yaw=None, id=None, **settings):
    """A rule's piece."""
    s = 'kit: "%s"' % kit
    if id:
        s = 'id: "%s", ' % id + s
    if at is not None:
        s += ", at: [%s, %s]" % (f(float(at[0])), f(float(at[1])))
    if yaw is not None:
        s += ", yaw_deg: %s" % f(float(yaw))
    if size:
        t = "(%s, %s, %s)" % tuple(f(float(v)) for v in size)
        s += ", size: (%s, %s)" % (t, t)
    if settings:
        s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
    r = RP("(" + s + ")")
    r.kit, r.size, r.at, r.yaw = kit, size, at or (0.0, 0.0), yaw or 0.0
    return r


def ring(kit, count, radius, arc=(0, 360), size=None, **settings):
    return P(kit, size, **settings)[:-1] + ", count: (%d, %d), radius_m: (%s, %s), arc_deg: (%s, %s))" % (
        count[0], count[1], f(float(radius[0])), f(float(radius[1])), f(float(arc[0])), f(float(arc[1])))


MOVED_CLUSTERS = []
SMALL_CLEAR = {}
SMALL_AT = {}
MOVED = []


def cluster(d, id, at, yaw, purpose, about, centre, parts=(), rings=(), radius=10.0, seed=1):
    """A place with a story: a centre piece, named parts at offsets in the place's own frame, a loose ring. The
    whole place moves off a road it would stand in."""
    assert '"' not in about
    boxes = []
    for pc in [centre] + list(parts):
        if pc.size and pc.kit not in ART_ONLY and pc.kit not in ("pole_line",):
            boxes.append((pc.at, pc.size, pc.yaw))

    def world(a):
        out = []
        for (px, py), size, py_ in boxes:
            wx, wy = local(a, yaw, px, py)
            out.append((wx, wy, size, yaw + py_))
        return out

    x, y = at
    for _ in range(60):
        pts = []
        for b in world((x, y)):
            pts += footprint(*b)
        hit = route_hit(pts)
        if hit is None:
            break
        rp, p = hit
        c = nearest_on(p, rp)
        dx, dy = p[0] - c[0], p[1] - c[1]
        if math.hypot(dx, dy) < 0.3:
            c = nearest_on((x, y), rp)
            dx, dy = x - c[0], y - c[1]
        if math.hypot(dx, dy) < 0.3:
            a, b = rp[0], rp[1]
            dx, dy = -(b[1] - a[1]), b[0] - a[0]
        n = math.hypot(dx, dy)
        x, y = x + dx / n * 0.5, y + dy / n * 0.5
    else:
        raise AssertionError(id)
    if math.dist((x, y), at) > 0.01:
        MOVED_CLUSTERS.append((id, round(math.dist((x, y), at), 1)))
    at = (x, y)
    SMALL_CLEAR[id.split('_')[0]] = radius
    SMALL_AT[id.split('_')[0]] = at
    r = '(id: "%s", tool: "cluster", at: [%s, %s], yaw_deg: %s, seed: %d, purpose: "%s",\n' % (
        id, f(float(at[0])), f(float(at[1])), f(float(yaw)), seed, purpose)
    r += '         about: "%s",\n         centre: %s' % (about, centre)
    if parts:
        r += ",\n         parts: [%s]" % ",\n                 ".join(parts)
    if rings:
        r += ",\n         ring: [%s]" % ",\n                ".join(rings)
    r += ",\n         radius_m: %s)" % f(float(radius))
    d.rule(r)


def grid(d, id, origin, yaw, cols, rows, pitch, piece, purpose, about, missing=0.0, jitter=0.0, seed=1, yj=0.0):
    d.rule('(id: "%s", tool: "grid", origin: [%s, %s], yaw_deg: %s, cols: %d, rows: %d, pitch_m: (%s, %s), '
           'piece: %s, missing: %s, jitter_m: %s, yaw_jitter_deg: %s, seed: %d, avoid: [Routes(1.5)], purpose: "%s", '
           'about: "%s")'
           % (id, f(float(origin[0])), f(float(origin[1])), f(float(yaw)), cols, rows, f(float(pitch[0])),
              f(float(pitch[1])), piece, f(float(missing)), f(float(jitter)), f(float(yj)), seed, purpose, about))


def towards(a, b):
    return math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))


def local(origin, yaw, x, y):
    c, s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    return (origin[0] + c * x - s * y, origin[1] + s * x + c * y)


# ------------------------------------------------------------------------------------------------ the claim (3)
def claim():
    d = Doc("claim", "the claim line, its patrol path and its three gates (STORY_LAYOUT 8.2).")
    d.path("hf_claim_line", CLAIM, 2.0, ["claim"])
    d.path("hf_patrol_path", offset(CLAIM, 4.0), 2.0, ["patrol"])
    d.note("the claim line: a yellow lamp stake every 12 m with a tag flag, 75 m off the scar, round the crater; "
           "gaps where the three tracks come through the gates (no lamps on the open end: the gorge)")
    gaps = [GATES[g] for g in GATES]
    runs, run = [], []
    for p in CLAIM:
        if any(math.dist(p, g) < 9.0 for g in gaps):
            if len(run) > 1:
                runs.append(run)
            run = []
            continue
        run.append(p)
    if len(run) > 1:
        runs.append(run)
    for i, r in enumerate(runs):
        d.line("stakes_%d" % i, "flag_line", r, (0.3, 1.8), 36.0, {"kind": "lamps", "every_m": 12.0}, gap=1.0)
    d.note("the patrol's path: worn by the HOUND pairs along the inside of the line")
    d.ribbon("patrol_path", "road_ribbon", offset(CLAIM, 4.0), 2.5,
             {"surface": "gravel", "ruts": False, "windrow": 0.0, "poles_every_m": 0.0}, step=8.0)
    # the gates: mesh panels on blocks either side of the track, a light tower, a sentry booth, a barrier
    for name, g in GATES.items():
        # the line's direction at the gate
        k = min(range(len(CLAIM) - 1), key=lambda i: seg_dist(g, CLAIM[i], CLAIM[i + 1]))
        a, b = CLAIM[k], CLAIM[k + 1]
        yaw = towards(a, b)
        ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        # the inside of the line is to the left (the line runs counter-clockwise? check by the scar's axis)
        left = (-uy, ux)
        mid = q(300, 0)
        if (mid[0] - g[0]) * left[0] + (mid[1] - g[1]) * left[1] < 0:
            left = (uy, -ux)
        d.note("%s: mesh panels either side of the track, a light tower, a sentry booth, a boom" % name)
        for side in (-1, 1):
            c = (g[0] + ux * side * 8.0, g[1] + uy * side * 8.0)
            d.piece("%s_panels_%s" % (name, "a" if side < 0 else "b"), "fence_chain_link", c[0], c[1],
                    (8.0, 0.2, 2.2), yaw, settings={"on_blocks": True})
        d.piece(name + "_boom", "boom_barrier", g[0] + ux * 1.0, g[1] + uy * 1.0, (7.0, 0.35, 1.1), yaw)
        bo = (g[0] + ux * 6.5 + left[0] * 4.0, g[1] + uy * 6.5 + left[1] * 4.0)
        d.piece(name + "_booth", "gate_booth", bo[0], bo[1], (2.6, 1.9, 3.05), yaw + 90)
        lt = (g[0] - ux * 7.0 + left[0] * 5.0, g[1] - uy * 7.0 + left[1] * 5.0)
        d.piece(name + "_light", "light_tower", lt[0], lt[1], (3.6, 2.4, 8.6), yaw + 30)
        jb = (g[0] + ux * 5.5 - left[0] * 4.0, g[1] + uy * 5.5 - left[1] * 4.0)
        d.piece(name + "_block", "jersey_barrier", jb[0], jb[1], (3.0, 0.62, 0.9), yaw + 15)
    d.write()


# ------------------------------------------------------------------------------------------------ the camp (3)
# the camp's yard: north of where the Fire Road ends (the gate) and the Ranger's Trail begins
CAMP_GATE = (548.0, 606.0)
_e1 = (0.9115, 0.411)        # along the Fire Road's last stretch, east-north-east
_e2 = (-0.9666, -0.2568)     # along the Ranger's Trail, west-south-west
_n1 = (-0.411, 0.9115)
_n2 = (-0.2568, 0.9666)


def _gp(e, n, u, v):
    return (CAMP_GATE[0] + e[0] * u + n[0] * v, CAMP_GATE[1] + e[1] * u + n[1] * v)


CAMP_FENCE = [_gp(_e1, _n1, 6, 7), _gp(_e1, _n1, 40, 7), (575.0, 655.0), (505.0, 640.0), _gp(_e2, _n2, 36, 7),
              _gp(_e2, _n2, 6, 7)]   # the gate between the last corner and the first
CAMP_YAW = 24.3


def camp():
    d = Doc("camp", "Recovery Camp: its fence and gate, the plant on the east edge, the toilets, the lights, the sort "
            "yard south of the roads (STORY_LAYOUT 6). The site office and the cabin stack are the map's code.")
    mesh = (0.2, 2.4)
    d.note("the fence: temporary mesh panels in concrete feet round the yard north of the road's end, one gate to the "
           "Fire Road")
    d.line("fence", "fence_chain_link", CAMP_FENCE, mesh, 6.0, settings={"on_blocks": True})
    g0, g1 = CAMP_FENCE[-1], CAMP_FENCE[0]
    d.piece("gate_notices", "notice_board", *local(g0, CAMP_YAW, -1.5, 1.2), (1.6, 0.5, 2.0), CAMP_YAW)
    d.note("the plant on the east edge, away from the cabins: two gensets, the bowser, the gas cage")
    for i, (u, v) in enumerate([(31.0, 12.0), (31.0, 16.0)]):
        d.piece("genset_%d" % i, "genset", *_gp(_e1, _n1, u, v), (3.2, 1.3, 1.9), CAMP_YAW)
    d.piece("bowser", "fuel_bowser", *_gp(_e1, _n1, 30.0, 23.0), (4.2, 1.9, 2.6), CAMP_YAW)
    d.piece("gas_cage", "gas_cage", *_gp(_e1, _n1, 30.0, 30.0), (1.6, 0.9, 1.95), CAMP_YAW + 90)
    d.note("toilets by the west fence; lights over the yard; the crew's lift and cable")
    for i in range(3):
        d.piece("toilet_%d" % i, "toilet", 510.0, 625.0 + 1.5 * i, (1.2, 1.2, 2.35), 0.0)
    d.piece("yard_light_1", "light_tower", *_gp(_e1, _n1, 18.0, 32.0), (3.6, 2.4, 8.6), 250.0)
    d.piece("yard_light_2", "light_tower", 512.0, 636.0, (3.6, 2.4, 8.6), 300.0)
    d.piece("scissor_lift", "scissor_lift", *_gp(_e1, _n1, 14.0, 22.0), (2.5, 1.2, 2.55), CAMP_YAW + 10)
    d.piece("yard_reel_1", "cable_reel", *_gp(_e1, _n1, 20.0, 15.0), (1.0, 1.7, 1.7), CAMP_YAW)
    d.piece("yard_reel_2", "cable_reel", *_gp(_e1, _n1, 22.5, 15.0), (1.0, 1.7, 1.7), CAMP_YAW)
    d.rule_note("the sort yard south of the roads: stripped parts in tagged rows, as the crawler brought them")
    o, yaw = (506.0, 580.0), 15.0
    row = lambda k: local(o, yaw, 0.0, -7.0 * k)
    grid(d, "sort_plate_racks", row(0), yaw, 4, 1, (8.0, 3.0), P("flatrack", (6.06, 2.44, 2.9)),
         "sort_yard", "Racks of hull plate cut from the holds, tagged and waiting for the mast ropeway.",
         missing=0.2, jitter=0.2, seed=3)
    grid(d, "sort_pods", row(1), yaw, 4, 1, (8.0, 3.0), P("container", (6.06, 2.44, 2.59)),
         "sort_yard", "A row of the hauler's cargo pods dragged out of the holds, numbered in yellow.",
         missing=0.25, jitter=0.15, seed=4)
    grid(d, "sort_reels", row(2), yaw, 9, 1, (3.4, 3.0), P("cable_reel", (1.0, 1.7, 1.7)),
         "sort_yard", "The hauler's power cable rewound on reels, a row of them.", missing=0.3, seed=5)
    d.note("light towers at the sort yard's corners")
    for i, (u, v) in enumerate([(-6.0, 4.0), (32.0, 4.0), (-6.0, -19.0), (34.0, -19.0)]):
        d.piece("sort_light_%d" % i, "light_tower", *local(o, yaw, u, v), (3.6, 2.4, 8.6), 45.0 + 90 * i)
    d.write()


# ------------------------------------------------------------------------------------------------ the forest (4)
def forest():
    d = Doc("forest", "the forest's thickets as one merged piece each (STORY_LAYOUT 4; the trees are the map's code).")
    for k, (poly, name) in THICKETS.items():
        parts = [poly]
        if k == "mill_thicket":
            # the Mill Ride runs through it: the thicket either side of the ride, 4 m off its line
            a, b = (488.0, 178.0), (481.0, 300.0)
            ux, uy = (b[0] - a[0]) / math.dist(a, b), (b[1] - a[1]) / math.dist(a, b)
            lx, ly = -uy, ux
            west = clip(poly, (a[0] + lx * 4, a[1] + ly * 4), (b[0] + lx * 4, b[1] + ly * 4))
            east = clip(poly, (b[0] - lx * 4, b[1] - ly * 4), (a[0] - lx * 4, a[1] - ly * 4))
            parts = [west, east]
        out = []
        for p in parts:
            xs = [v[0] for v in p]
            ys = [v[1] for v in p]
            if max(xs) - min(xs) > 140:
                m = (min(xs) + max(xs)) / 2
                out += [clip(p, (m, 0), (m, 1)), clip(p, (m, 1), (m, 0))]
            elif max(ys) - min(ys) > 140:
                m = (min(ys) + max(ys)) / 2
                out += [clip(p, (1, m), (0, m)), clip(p, (0, m), (1, m))]
            else:
                out.append(p)
        d.note("%s: planted about fifteen years ago, never thinned since the Hush" % name)
        for i, p in enumerate(out):
            d.area_piece("%s_%d" % (k, i), "thicket", p, 4.5, {"density": 1.0, "edge_m": 6.0})
    d.write()


# ------------------------------------------------------------------------------------------------ roads (5)
POWER = [(1000, 478), (905, 440), (836, 338), (752, 240)]
POWER_DOWN = [(752, 240), (700, 214)]
POWER_REST = [(700, 214), (610, 168), (500, 150)]
PHONE = [(905, 440), (888, 520), (934, 624), (912, 666)]
PHONE_AFTER = [(898, 704), (780, 696), (650, 656), (552, 614)]
PHONE_UP = [(500, 600), (470, 652), (446, 692), (433, 726)]
PHONE_W = [(548, 612), (420, 578), (300, 606), (248, 616), (150, 566), (122, 528)]


def roads():
    d = Doc("roads", "the roads and tracks (their state), the power line and the fire phone, the block boards "
            "(STORY_LAYOUT 8.1, 8.3).")
    for name, state, w, pts in ROADS:
        rid = "hf_" + name.lower().replace("'", "").replace(" ", "_")
        d.path(rid, pts, w, ["route", "road", state])
    for i, r in enumerate(ROUTES):
        d.path("hf_spawn_route_%d" % (i + 1), r, 3.0, ["spawn_route"])
    d.note("the roads in use: gravel with the claim's ruts (the abandoned tracks are the ground's own grass)")
    for name, state, w, pts in ROADS:
        if state == "used":
            rid = name.lower().replace(" ", "_")
            d.ribbon("road_" + rid, "road_ribbon", pts, min(max(w - 1.0, 2.5), 14.0),
                     {"surface": "gravel", "ruts": True, "windrow": 0.0, "poles_every_m": 0.0})
    d.note("the power line: East Gate, Pinewatch, along the Haul Road's north side to the Sawmill's substation; three "
           "poles down where the Lifeboat took the line")
    d.line("power", "pole_line", POWER, (2.4, 8.0), 105.0, {"every_m": 35.0})
    d.line("power_down", "pole_line", POWER_DOWN, (2.4, 8.0), 70.0, {"every_m": 20.0, "state": "down",
                                                                     "wires": False})
    d.line("power_mill", "pole_line", POWER_REST, (2.4, 8.0), 105.0, {"every_m": 35.0, "state": "leaning"})
    d.note("the fire phone: one wire on short poles beside the Fire Road to the lookout and on to the Ranger Post; cut "
           "at the Shear")
    ph = {"every_m": 35.0}
    d.line("phone_s", "pole_line", PHONE, (1.2, 6.0), 70.0, ph)
    d.line("phone_n", "pole_line", PHONE_AFTER, (1.2, 6.0), 70.0, ph)
    d.line("phone_up", "pole_line", PHONE_UP, (1.2, 6.0), 70.0, ph)
    d.line("phone_w", "pole_line", PHONE_W, (1.2, 6.0), 70.0, {"every_m": 35.0, "state": "leaning"})
    d.note("the district's block boards at the blocks' corners, and the map board at the East Gate")
    for i, (x, y, yaw) in enumerate([(326, 132, 200), (690, 128, 160), (440, 570, 290), (862, 262, 230),
                                     (908, 192, 130), (128, 286, 0)]):
        d.piece("block_board_%d" % i, "notice_board", x, y, (1.2, 0.4, 1.8), yaw)
    d.write()


# ------------------------------------------------------------------------------------------------ the district (5)
# the district's buildings (DIRECTION_LOG 76-77): the kit's `building_shell`, each a main block the size its cabin
# was (so the furniture and the loot the map's code puts inside still stand where they did), with a lean-to or an
# annex on its west or east end (`wing`: its share of the whole length), a roof of its own, a porch or a canopy.
# `at` is the main block's middle, its front (the door) on its -y side, as the cabins were.
def shell(d, id, at, yaw, main, eave, form="box", wing=0.0, flip=False, wing_open=(), openings=None, fixed=False,
          **settings):
    w, dp = main
    share, wing = wing, w * wing / (1.0 - wing)
    length = w + wing
    shift = (wing * 0.5 if flip else -wing * 0.5) if wing else 0.0
    x, y = local(at, yaw, shift, 0.0)
    roof = settings.get("roof", "pitched")
    rise = {"pitched": 0.31 * dp, "hipped": 0.31 * dp, "mono": 0.14 * dp, "flat": 0.6, "sawtooth": 2.4}[roof]
    if openings is None:
        # the cabin's: a door in the middle of the front with a window either side, a window in each other wall
        openings = [("s", w * 0.5, 0, "door", 1.2, 2.2, 0.0),
                    ("s", w * 0.225, 0, "window", 1.2, 1.0, 1.0), ("s", w * 0.775, 0, "window", 1.2, 1.0, 1.0),
                    ("n", w * 0.5, 0, "window", 1.2, 1.0, 1.0),
                    ("w", dp * 0.5, 0, "window", 1.2, 1.0, 1.0), ("e", dp * 0.5, 0, "window", 1.2, 1.0, 1.0)]
    st = {"footprint": "walls", "form": form, "floors": 1, "floor_h_m": eave, "stairs": False, "vary": 0,
          "door_side": "s", "style": "plank", "openings": list(openings) + list(wing_open)}
    if wing:
        st["wing_share"] = share
        st["flip"] = flip
    st.update(settings)
    before = len(d.moved)
    d.piece(id, "building_shell", x, y, (length, dp, round(eave + rise, 2)), yaw, settings=st, fixed=fixed)
    assert len(d.moved) == before, id + " stands on a road: its furniture and loot would not move with it"



def district():
    d = Doc("district", "the district's own things: the deer fence, Pinewatch's yard, the Sawmill's yards, the "
            "Ranger Post, First Camp and the Freight Pad (STORY_LAYOUT 5, 6, 8.2).")
    d.note("the deer fence: the district's boundary on the south and east edges, a stile now and then; the East Gate "
           "and the Dish Spur's stock gate are gaps in it")
    south = [(30, 4.5), (440, 4.5)]
    south2 = [(470, 4.5), (996, 4.5)]
    east = [(995.5, 4.5), (995.5, 110)]
    east2 = [(995.5, 126), (995.5, 462)]
    east3 = [(995.5, 478), (995.5, 796)]
    for nm, run in (("s1", south), ("s2", south2), ("e1", east), ("e2", east2), ("e3", east3)):
        d.line("deer_" + nm, "fence_deer", run, (0.3, 2.0), 30.0)
    d.piece("deer_stile_1", "fence_deer", 250.0, 4.5, (6.0, 0.3, 2.0), 0.0, settings={"stile": True})
    d.piece("deer_stile_2", "fence_deer", 995.5, 300.0, (6.0, 0.3, 2.0), 90.0, settings={"stile": True})
    d.note("the stock gate at the Dish Spur's end, chained")
    d.piece("stock_gate", "fence_chain_link", 995.5, 118.0, (12.0, 0.2, 1.8), 90.0, settings={"state": "leaning"})
    d.note("Pinewatch: the crew bus at its stop, the district yard's truck and fuel tank, two cars in the yard, the "
           "store's charging stop, woodpiles on the back walls")
    pw = PINEWATCH
    d.note("Pinewatch's houses, clinic and store (`building_shell`, DIRECTION_LOG 77): the furniture inside is the "
           "map's code")
    homes = [
        ((-25, 10), 15, dict(roof="pitched", colour="cream", porch="porch", chimneys=1)),
        ((-20, 35), -10, dict(form="lean_to", wing=0.25, roof="pitched", colour="green", porch="canopy",
                              wing_open=[("s1", 1.3, 0, "door", 0.9, 2.0, 0.0)])),
        ((20, 25), 25, dict(roof="hipped", colour="sand", porch="porch")),
        ((30, -15), 5, dict(form="annex", wing=0.27, roof="pitched", colour="blue", porch="porch", chimneys=1,
                            wing_open=[("w1", 2.3, 0, "window", 1.0, 1.0, 1.0)])),
        ((-5, -30), 35, dict(roof="hipped", colour="grey", porch="canopy", chimneys=1)),
        ((-35, -15), -20, dict(form="lean_to", wing=0.23, flip=True, roof="pitched", colour="teal", porch="porch",
                               wing_open=[("n1", 1.2, 0, "window", 0.9, 0.9, 1.1)])),
    ]
    for i, (o, yaw, kw) in enumerate(homes):
        shell(d, "pw_home_%d" % (i + 1), (pw[0] + o[0], pw[1] + o[1]), yaw, (8.0, 6.0), 2.9, use="house", **kw)
    shell(d, "pw_clinic", (pw[0] + 8, pw[1] - 16), 10, (12.0, 8.0), 3.2, form="annex", wing=0.23, use="office",
          roof="hipped", colour="white", porch="canopy", roof_colour="sheet",
          wing_open=[("s1", 1.8, 0, "window", 1.2, 1.0, 1.0)])
    shell(d, "pw_store", (pw[0] + 14, pw[1] + 42), -5, (12.0, 8.0), 3.2, form="lean_to", wing=0.21, flip=True,
          use="shop", roof="pitched", colour="coral", porch="none",
          openings=[("s", 6.0, 0, "door", 1.3, 2.3, 0.0), ("s", 2.7, 0, "shop", 3.2, 1.9, 0.6),
                    ("s", 9.4, 0, "window", 1.4, 1.2, 1.0), ("n", 6.0, 0, "window", 1.2, 1.0, 1.0),
                    ("w", 4.0, 0, "window", 1.2, 1.0, 1.0)],
          wing_open=[("s1", 1.6, 0, "big_door", 2.2, 2.3, 0.0)])
    d.piece("pw_bus", "truck", pw[0] - 8, pw[1] + 18, (11.0, 2.5, 3.2), 100.0, settings={"kind": "bus", "colour": 1})
    d.piece("pw_bus_shelter", "bench", pw[0] - 4.5, pw[1] + 17, (1.8, 0.65, 0.85), 100.0)
    d.piece("pw_yard_truck", "truck", pw[0] + 40, pw[1] + 4, (9.0, 2.5, 3.2), 5.0, settings={"kind": "flat"})
    d.piece("pw_yard_tank", "tank", pw[0] + 46, pw[1] - 8, (5.0, 2.4, 2.6), 90.0, settings={"lying": True})
    d.piece("pw_car_1", "truck", pw[0] + 34, pw[1] + 14, (5.2, 2.0, 1.9), 95.0, settings={"kind": "pickup",
                                                                                        "colour": 2})
    d.piece("pw_car_2", "service_van", pw[0] + 40, pw[1] + 16, (5.2, 2.1, 2.55), 92.0)
    d.piece("pw_charger", "ev_charger", pw[0] + 9, pw[1] + 36.5, (0.6, 0.45, 1.55), 85.0)
    for i, (x, y, yaw) in enumerate([(-30, 14, 15), (-24, 39, -10), (34, -18, 5), (-40, -18, -20)]):
        d.piece("pw_woodpile_%d" % i, "log_pile", pw[0] + x, pw[1] + y, (3.0, 1.2, 1.2), yaw,
                settings={"kind": "logs"})
    d.piece("pw_bins", "wheelie_bins", pw[0] + 20, pw[1] + 40, (2.3, 0.85, 1.25), -5.0)
    d.note("a cabin's furniture slid out into a heap by the bins: the night of the Hush they took the beds for the "
           "camp")
    d.piece("pw_furniture", "furniture_heap", pw[0] + 24, pw[1] + 36, (3.0, 2.0, 1.4), 20.0,
            settings={"kind": "mixed", "lean": False})
    d.note("the Sawmill, in the order the wood moved: the log yard on the bridge side, the drying yard's stickered "
           "stacks north of the shed, the substation where the power line ends")
    sm = SAWMILL
    d.note("the mill's saw hall: a plank works hall under a sawtooth roof, its ends open for the logs in and the "
           "boards out (the saw and the conveyor are the map's code)")
    shell(d, "mill_hall", local(sm, 15, 0.0, 5.0), 15, (20.0, 10.4), 5.4, use="works", roof="sawtooth",
          colour="sand", porch="none",
          openings=[("w", 5.2, 0, "big_door", 5.0, 4.2, 0.0), ("e", 5.2, 0, "big_door", 4.4, 4.2, 0.0),
                    ("s", 3.0, 0, "door", 1.2, 2.2, 0.0), ("s", 8.0, 0, "window", 2.0, 1.4, 1.4),
                    ("s", 13.0, 0, "window", 2.0, 1.4, 1.4), ("s", 17.5, 0, "big_door", 3.0, 3.2, 0.0),
                    ("n", 4.0, 0, "window", 2.0, 1.4, 1.4), ("n", 10.0, 0, "door", 1.2, 2.2, 0.0),
                    ("n", 16.0, 0, "window", 2.0, 1.4, 1.4)])
    grid(d, "mill_drying_stacks", local(sm, 15, -12, 22), 15.0, 4, 2, (5.0, 4.0),
         P("pallets", (2.5, 2.1, 2.2)), "drying_yard",
         "Sawn boards stickered to dry in stacks on the yard north of the shed; nobody came for the last of them.",
         missing=0.25, jitter=0.15, seed=7)
    d.piece("mill_substation", "substation", *local(sm, 15, 18, -14), (2.6, 1.6, 2.35), 15.0)
    d.piece("mill_log_truck", "truck", *local(sm, 15, -24, -16), (12.0, 2.5, 3.4), 195.0,
            settings={"kind": "log", "load": "logs", "load_amt": 0.4})
    d.note("the Ranger Post: a woodpile, the fuel store")
    rp = RANGER
    # (the West Bank Track ends at the post's door: the house stands north of the track's end)
    shell(d, "ranger_post", local(rp, 20, -3.5, 8.5), 20, (8.0, 6.0), 2.8, use="house", roof="pitched", colour="green",
          porch="porch", roof_colour="sheet", chimneys=1)
    d.piece("ranger_woodpile", "log_pile", *local(rp, 20, -3.5, 12.8), (4.0, 1.4, 1.5), 20.0,
            settings={"kind": "logs"})
    d.piece("ranger_fuel", "drums", *local(rp, 20, 6.0, -5.5), (1.2, 1.2, 1.05), 20.0)
    d.piece("ranger_tank", "tank", *local(rp, 20, 9.5, -5.0), (3.0, 1.6, 1.7), 110.0, settings={"lying": True})
    d.note("First Camp: the claim crew's cold camp under a tarp by the landing's hut, their generator, their mast's "
           "fuel")
    lc = LANDING
    d.note("the logging crew's hut, its porch facing the landing")
    shell(d, "landing_hut", (lc[0] - 20, lc[1] + 15), 60, (7.0, 5.0), 2.7, use="house", roof="pitched",
          colour="brick", porch="porch", chimneys=1)
    d.piece("fc_tarp", "tent", lc[0] + 2.0, lc[1] + 16.0, (4.5, 3.6, 2.4), 300.0, settings={"kind": "tarp",
                                                                                         "paint": "olive"})
    d.piece("fc_genset", "genset", lc[0] - 3.0, lc[1] - 15.0, (3.2, 1.3, 1.9), 0.0)
    d.piece("fc_drums", "drums", lc[0] + 1.0, lc[1] - 16.0, (1.2, 1.2, 1.05), 0.0)
    d.piece("fc_crates", "crates", lc[0] + 6.0, lc[1] + 13.0, (2.2, 1.5, 1.65), 20.0)
    d.note("the Freight Pad: the scale shed and three stacks of banded lumber never sent")
    dp = DISH
    d.piece("fp_scale_shed", "site_cabin", dp[0] - 14.0, dp[1] - 6.0, (5.0, 2.8, 2.6), 80.0)
    for i, (x, y) in enumerate([(-10.0, 10.0), (-6.5, 12.5), (-14.0, 13.0)]):
        d.piece("fp_lumber_%d" % i, "pallets", dp[0] + x, dp[1] + y, (2.5, 2.1, 1.8), 15.0 * i)
    d.note("the Fire Lookout's foot: the keeper's woodpile and the fire-tool cache")
    d.piece("lk_woodpile", "log_pile", LOOKOUT[0] - 12, LOOKOUT[1] - 8, (4.0, 1.4, 1.3), 30.0,
            settings={"kind": "logs"})
    d.piece("lk_tools", "hose_cabinet", LOOKOUT[0] - 9, LOOKOUT[1] + 10, (1.0, 0.45, 1.75), 210.0)
    d.note("the Ridge Mast: two cell crates at its foot")
    d.piece("mast_cells_1", "crates", MAST[0] + 6, MAST[1] - 4, (2.2, 1.5, 1.65), 10.0)
    d.piece("mast_cells_2", "crates", MAST[0] + 6, MAST[1] - 6.5, (2.2, 1.5, 1.65), 0.0)
    d.note("the Mast Spur: a hand cart with an empty cell cradle, halfway up")
    d.piece("mast_spur_cart", "cargo_sledge", 709.0, 714.0, (3.0, 1.6, 1.2), 75.0, settings={"load": "none",
                                                                                         "tarp": False})
    d.note("the Lifeboat: its orange drogue in the crowns 40 m short of it, on the line it came down (a landmark over "
           "the trees); the three poles it took lie by the Haul Road (the power line's `down` run)")
    d.piece("lifeboat_drogue", "chute_canopy", 770.0, 225.0, (11.0, 10.0, 3.0), 40.0, z=6.6)
    d.write()


# ------------------------------------------------------------------------------------------------ ropeways (5)
# (each zipline's ends as the map's code has them: Z1 lookout -> camp, Z2 derrick -> far anchor, Z3 Tail roof ->
# ropeway foot, Z4 ropeway head -> Hold Aft's deck)
Z_GROUND = {"Z1": ((528.0, 630.0), LOOKOUT), "Z2": ((258.0, 395.0), q(521, -14)),
            "Z3": ((902.0, 512.0), q(70, -22)), "Z4": (ROPEHEAD, q(300, -8))}


def ropeways():
    d = Doc("ropeways", "the four ropeways' towers at their ground ends (STORY_LAYOUT 8.3).")
    for z, (end, other) in Z_GROUND.items():
        yaw = towards(end, other)
        head = z == "Z4"
        # just behind the cable's end, so the rider leaves the line in front of it
        bx, by = local(end, yaw, -4.5, 0.0)
        d.note("%s: the %s" % (z, "ropeway head with its winch" if head else "anchor the rope comes down to"))
        d.piece("tower_%s" % z.lower(), "ropeway_tower", bx, by, (6.0, 4.0, 9.0 if head else 7.0), yaw,
                settings={"end": "head" if head else "anchor", "winch": head, "style": "timber"})
    d.write()


# ------------------------------------------------------------------------------------------------ cuts (5)
def cuts():
    d = Doc("cuts", "the cut blocks: slash rows along the felling direction, log decks at the skid trails "
            "(STORY_LAYOUT 4, 9).")
    for k, (poly, bearing, name) in CUTS.items():
        d.area("hf_" + k, poly, ["cut", "open"])
    d.rule_note("the West Cut's slash rows: lopped branches left in rows along the felling direction")
    grid(d, "west_cut_slash", (132.0, 208.0), 75.0, 6, 7, (13.5, 22.0),
         P("log_pile", (13.0, 3.0, 1.2), kind="slash"), "slash_rows",
         "The feller's lopped branches, left in rows along the way it felled the block.", missing=0.3, seed=11, yj=6)
    grid(d, "dish_block_slash", (918.0, 76.0), 100.0, 6, 3, (14.0, 22.0),
         P("log_pile", (13.0, 3.0, 1.2), kind="slash"), "slash_rows",
         "Dish Block's slash rows, from the season it was felled to clear the sky for the dish.", missing=0.35,
         seed=12, yj=6)
    d.note("log decks where the skid trail meets the landing and at the West Cut's edge")
    d.piece("deck_skid_1", "log_pile", 205.0, 232.0, (11.0, 3.6, 2.5), 160.0, settings={"kind": "logs"})
    d.piece("deck_skid_2", "log_pile", 162.0, 210.0, (10.0, 3.6, 2.3), 165.0, settings={"kind": "logs"})
    d.write()


# ------------------------------------------------------------------------------------------------ the scar (6)
def scar():
    d = Doc("scar", "the claim's work in the scar: the Ember Field's search grid and tag rows, the crawler's windrow, "
            "the cribbing under the Bow, the cutting station, the junction, the loading stage (STORY_LAYOUT 6).")
    d.note("the Ember Field's search grid: tape lanes every 25 m across, three lanes along")
    for i, s in enumerate(range(120, 246, 25)):
        d.piece("tape_x_%d" % i, "flag_line", *q(s, 0), (32.0, 0.3, 1.0), SCAR_DEG + 90,
                settings={"kind": "tape", "every_m": 4.0})
    for j, t in enumerate((-16.5, 16.5)):
        d.line("tape_s_%d" % j, "flag_line", [q(120, t), q(245, t)], (0.3, 1.0), 25.0,
               {"kind": "tape", "every_m": 4.0}, gap=1.0)
    d.note("numbered stakes at the grid's crossings")
    k = 0
    for s in range(120, 246, 25):
        for t in (-16.5, 0.0, 16.5):
            d.piece("stake_%d" % k, "flag_line", *q(s + 1.5, t + 1.5), (2.0, 0.3, 1.2), SCAR_DEG,
                    settings={"kind": "capped", "every_m": 2.0})
            k += 1
    d.rule_note("the tag rows on the swept north side: wreckage tagged and laid in rows to be lifted out")
    grid(d, "ember_tag_rows", q(128, -22), SCAR_DEG, 12, 1, (9.0, 3.0), P("scrap_heap", (3.0, 2.4, 1.2)),
         "tag_rows", "Wreckage from the search grid, tagged and laid out in a row on the swept north side.",
         missing=0.3, jitter=0.4, seed=21, yj=20)
    d.rule_note("the crawler's windrow: the debris its blade pushed off its lane, along the south side of the floor")
    # (outside Hold Fore's shaped skin: its low flank lies 30 m out from the hold's middle)
    windrow = [q(336, 27), q(380, 34), q(420, 33), q(470, 23)]
    d.rule('(id: "crawler_windrow", tool: "along_path", path: "hf_crawler_lane", piece: %s, every_m: 9.0, '
           'jitter_m: 1.2, purpose: "windrow", about: "Debris the crawler pushed off its lane in one long low '
           'windrow.")' % P("scrap_heap", (4.0, 2.6, 1.0)))
    d.path("hf_crawler_lane", windrow, 3.0, ["windrow"])
    d.note("cribbing under the Bow's stern: squared timbers in crossed layers, where the crew dug in to hold it")
    for i, t in enumerate((-9.0, 0.0, 9.0)):
        d.piece("cribbing_%d" % i, "log_pile", *q(553.5, t), (4.0, 3.0, 2.0), SCAR_DEG + 90,
                settings={"kind": "cribbing"})
    d.note("the cutting station at the Tail Spur's end: racks of cut plate, gas cages, the crew's lift for a scaffold")
    d.piece("cut_rack_1", "flatrack", *q(10, -24), (6.06, 2.44, 2.9), SCAR_DEG)
    d.piece("cut_rack_2", "flatrack", *q(18, -27), (6.06, 2.44, 2.9), SCAR_DEG + 6)
    d.piece("cut_gas_1", "gas_cage", *q(4, -19), (1.6, 0.9, 1.95), SCAR_DEG)
    d.piece("cut_gas_2", "gas_cage", *q(6.5, -19.5), (1.6, 0.9, 1.95), SCAR_DEG + 4)
    d.piece("cut_lift", "scissor_lift", *q(24, -21), (2.5, 1.2, 2.55), SCAR_DEG + 90)
    d.note("the junction on Hold Fore's south flank (SW1b): the cable drums and a relay cabinet")
    d.piece("junction_cabinet", "substation", *q(420, 29.5), (2.6, 1.6, 2.35), SCAR_DEG)
    for i, s in enumerate((410.0, 413.0, 427.0)):
        d.piece("junction_drum_%d" % i, "cable_reel", *q(s, 30.0), (1.0, 1.7, 1.7), SCAR_DEG)
    d.note("the mast ropeway's loading stage off Hold Aft's north flank, clear of the shaped hull's skin: slung pods waiting to go up, the chain hoist")
    for i, s in enumerate((288.0, 296.0, 304.0)):
        d.piece("stage_pod_%d" % i, "container", *q(s, -35.0), (6.06, 2.44, 2.59), SCAR_DEG + 90,
                settings={"colour": 3, "snow_cap": False})
    d.piece("stage_hoist", "survey_tripod", *q(312, -34.0), (3.0, 3.0, 3.8), SCAR_DEG, settings={"kind": "winch"})
    d.note("the salvage crew's lift bags by the stage: one staked out ready, one flat on the ground")
    d.piece("stage_bag_1", "lift_bag", *q(292, -41.0), (2.0, 2.0, 2.5), SCAR_DEG, settings={"state": "staked"})
    d.piece("stage_bag_2", "lift_bag", *q(298, -41.5), (2.0, 2.0, 1.8), SCAR_DEG + 30, settings={"state": "flat"})
    d.write()


# ------------------------------------------------------------------------------------------------ the ring (6)
def ring_doc():
    d = Doc("ring", "the blowdown ring round the crater: whole trees lying away from it, each placed (STORY_LAYOUT 9); "
            "the survey tents at the Cut Gate.")
    c = CRATER
    road_pts = [pts for _n, _s, _w, pts in ROADS]
    n = 0
    for i in range(80):
        a = 2 * math.pi * i / 80 + 0.05 * math.sin(i * 2.3)
        r0 = 48 + 32 * ((i * 37) % 11) / 11.0
        ln = 11.0 + (i % 5)
        root = (c[0] + r0 * math.cos(a), c[1] + r0 * math.sin(a))
        mid = (c[0] + (r0 + ln / 2) * math.cos(a), c[1] + (r0 + ln / 2) * math.sin(a))
        tip = (c[0] + (r0 + ln) * math.cos(a), c[1] + (r0 + ln) * math.sin(a))
        s_, t_ = st(root)
        s2, t2 = st(tip)
        if t_ < scar_w(s_) + 16 or t2 < scar_w(s2) + 16:
            continue
        if any(line_dist(p, pts) < 6.0 for pts in road_pts for p in (root, mid, tip)):
            continue
        if any(math.dist(p, sp) < 10 for p in (root, mid, tip) for sp in SPILL):
            continue
        if r0 + ln > 96:
            continue
        d.piece("blowdown_%d" % n, "log_fallen", mid[0], mid[1], (ln, 3.2, 2.6), math.degrees(a),
                settings={"root_plate": True, "branches": n % 3 != 0})
        n += 1
    d.note("the survey site at the Cut Gate: two tents, the racks' crates, a tripod over the floor")
    cg = GATES["cut_gate"]
    d.piece("survey_tent_1", "tent", cg[0] - 9, cg[1] + 6, (4.0, 3.0, 2.4), 70.0, settings={"kind": "ridge",
                                                                                          "paint": "yellow"})
    d.piece("survey_tent_2", "tent", cg[0] - 9, cg[1] + 12, (4.0, 3.0, 2.4), 80.0, settings={"kind": "ridge",
                                                                                           "paint": "yellow"})
    d.piece("survey_crates", "crates", cg[0] + 8, cg[1] + 8, (2.2, 1.5, 1.65), 10.0)
    d.piece("survey_cage", "lashing_cage", cg[0] + 8.5, cg[1] + 11.5, (2.4, 1.2, 1.9), 10.0)
    d.write()
    return n


# ------------------------------------------------------------------------------------------------ small places (6)
def small():
    d = Doc("small", "the 21 small places, each a one-look story (STORY_LAYOUT 7).")
    fire_road = ROADS[1][3]
    haul = ROADS[0][3]

    def road_yaw(pts, p):
        k = min(range(len(pts) - 1), key=lambda i: seg_dist(p, pts[i], pts[i + 1]))
        return towards(pts[k], pts[k + 1])

    sh = (905.0, 668.0)
    yaw = road_yaw(fire_road, sh)
    # in the road's frame: the anchor on the road's east verge, the swath crossing it (snags clear of the road)
    c = nearest_on(sh, fire_road)
    anchor = local(c, yaw, 0.0, -9.0)
    cluster(d, "p01_the_shear", anchor, yaw, "the_shear",
            "The hauler's belly took the tops off the pines and two phone poles on its way in: topped trunks in a "
            "swath across the Fire Road, a torn antenna blade in the verge, the phone wire down.",
            P("scrap_heap", (3.0, 2.0, 1.6)),
            parts=[P("tree_snag", (6.0, 3.0, 5.5), (-8.0, -3.0), 160, "snag_1"),
                   P("tree_snag", (7.0, 3.0, 4.5), (4.0, -5.0), 150, "snag_2"),
                   P("tree_snag", (6.0, 3.0, 6.0), (12.0, -2.5), 170, "snag_3"),
                   P("tree_snag", (6.0, 3.0, 6.5), (-4.0, 18.5), 155, "snag_4"),
                   P("tree_snag", (5.0, 2.6, 4.0), (8.0, 20.0), 165, "snag_5"),
                   P("pole_line", (12.0, 1.2, 6.0), (-2.0, 23.0), 10, "phone_down", state="down", wires=False)],
            radius=30)
    cluster(d, "p02_ropeway_foot", (906.0, 520.0), 200, "ropeway_foot",
            "The cell ropeway's foot by the Fire Road: a flatbed trailer on its legs being loaded for the mast, six "
            "cell crates, two of them strapped on.",
            P("truck", (9.0, 2.5, 2.4), kind="flat", load_amt=0.0),
            parts=[P("crates", (2.2, 1.5, 1.65), (-1.5, 0.0), 0, "strapped_1"),
                   P("crates", (2.2, 1.5, 1.65), (1.2, 0.0), 0, "strapped_2"),
                   P("crates", (2.2, 1.5, 1.65), (2.0, 4.5), 10, "cells_1"),
                   P("crates", (2.2, 1.5, 1.65), (-1.0, 4.8), 0, "cells_2")],
            rings=[ring("crates", (1, 2), (5, 7), (60, 140), (2.2, 1.5, 1.65))], radius=10)
    lt = (808.0, 693.0)
    cluster(d, "p03_bogged_log_truck", lt, road_yaw(fire_road, lt) + 4, "stranded_vehicle",
            "A district log truck hauling hull ribs to the Mast Spur sank its back axle in the Fire Road's soft "
            "verge; planks and a jack under the wheel, the ribs still chained on.",
            P("truck", (12.0, 2.5, 3.4), kind="log", load="hull_ribs", load_amt=0.8),
            parts=[P("pallets", (1.6, 1.0, 0.65), (-4.0, -2.4), 15, "planks"),
                   P("drums", (0.6, 0.6, 0.53), (-2.2, -2.2), 0, "jack")], radius=9)
    cluster(d, "p04_hot_spot", (735.0, 628.0), 120, "thrown_tank",
            "A fuel tank thrown clear landed here and lit the wood: the Burn's start, its thickest snags round the "
            "split tank.",
            P("tank", (8.0, 3.4, 3.4), lying=True, paint="white"),
            parts=[P("tree_snag", (5.0, 2.6, 7.0), (-7.0, 6.0), 40, "snag_1"),
                   P("tree_snag", (5.0, 2.6, 6.0), (8.0, -6.0), 200, "snag_2"),
                   P("scrap_heap", (3.0, 2.4, 1.0), (5.5, 3.5), 30, "tank_skin")], radius=11)
    cluster(d, "p05_pod_in_the_pines", (660.0, 690.0), 35, "thrown_pod",
            "A cargo pod hangs in three snapped pines; the crew stacked pallets under it to reach it and never got "
            "it down. What fell out of it lies below.",
            P("tree_snag", (3.0, 2.4, 6.0), (-4.5, 2.6)),
            parts=[P("tree_snag", (3.0, 2.4, 6.5), (4.5, 2.6), 0, "snag_2"),
                   P("tree_snag", (3.0, 2.4, 5.5), (0.0, -3.2), 0, "snag_3"),
                   P("pallets", (1.25, 1.05, 1.3), (-1.5, -4.8), 10, "step"),
                   P("crates", (1.1, 0.75, 0.83), (3.5, -5.0), 40, "fallen_crate")],
            radius=8)
    for i, (x, y) in enumerate(POD_TRACE):
        d.piece("pod_trace_%d" % i, "tree_snag", x, y, (7.0, 2.6, 5.0 + i), towards((660, 690), q(150, -60)))
    cluster(d, "p06_tarp_camp", (284.0, 590.0), 330, "camp",
            "Unlinked squatters watch the footbridge from under a tarp tied between two trunks: a dead fire, a "
            "stash under a log, a tripwire of cans.",
            P("tent", (4.5, 3.6, 2.4), kind="tarp", paint="blue"),
            parts=[P("log_fallen", (7.0, 2.0, 1.6), (1.0, -4.5), 5, "stash_log", root_plate=False, branches=False),
                   P("drums", (0.6, 0.6, 0.53), (3.5, 1.0), 0, "fire"),
                   P("flag_line", (6.0, 0.3, 0.8), (-1.0, 4.5), 0, "cans", kind="guide_line", every_m=2.0)],
            radius=8)
    cluster(d, "p07_drive_fin", (FIN[0] + 6.0, FIN[1] - 5.0), 0, "thrown_fin",
            "A drive fin sheared off as the bow slewed and skipped like a stone: three gouges in a line run back "
            "toward the Furrow (the fin itself is the map's own piece).",
            P("scrap_heap", (2.6, 2.0, 0.9)),
            parts=[P("scrap_heap", (2.4, 2.0, 0.8), (-5.0, 8.0), 30, "torn_skin")], radius=10)
    cluster(d, "p08_bee_yard", (335.0, 700.0), 15, "bee_yard",
            "The district beekeeper's glade: two rows of painted hives, one row tipped and clawed open, the honey "
            "shed, a handcart, the sagging electric fence.",
            P("hive_row", (6.0, 0.6, 1.0), count=6),
            parts=[P("hive_row", (6.0, 0.6, 1.0), (0.0, -3.0), 0, "row_2", count=6, tipped=True),
                   P("site_cabin", (3.6, 2.4, 2.4), (-8.0, -1.5), 90, "honey_shed"),
                   P("cargo_sledge", (3.0, 1.6, 1.2), (5.5, 3.0), 20, "handcart", load="none", tarp=False),
                   P("flag_line", (16.0, 0.3, 1.0), (0.0, 4.5), 0, "fence", kind="guide_line", every_m=4.0)],
            radius=10)
    tr = (91.0, 398.0)
    cluster(d, "p09_rangers_truck", tr, 260, "stranded_vehicle",
            "The ranger's pickup, nose down where eleven winters washed the West Bank Track out; the fallen sign "
            "beside it.",
            P("truck", (5.4, 2.0, 1.9), kind="pickup", colour=3),
            parts=[P("notice_board", (1.2, 0.4, 1.8), (2.0, 4.0), 70, "fallen_sign")], radius=7)
    cluster(d, "p10_the_feller", (190.0, 240.0), 75, "machine_at_work",
            "The district's harvester stopped mid-row in the West Cut, a trunk still in its head; the half-felled "
            "row stands beside it.",
            P("plant_vehicle", (8.0, 3.0, 3.5), kind="harvester", trunk_in_head=True),
            parts=[P("log_pile", (8.0, 3.0, 1.6), (-3.0, -6.5), 0, "felled", kind="logs")], radius=9)
    cluster(d, "p11_far_anchor", (264.0, 388.0), 25, "ropeway_anchor",
            "The west end of the first-camp ropeway: what the crew ferried over on day one and left, a cargo sled "
            "and crates under a net.",
            P("cargo_sledge", (5.0, 2.2, 1.6), load="crates", tarp=True),
            parts=[P("crates", (2.2, 1.5, 1.65), (2.0, -4.0), 10, "crates_1"),
                   P("crates", (2.2, 1.5, 1.65), (-1.0, -4.4), 0, "crates_2"),
                   P("cargo_net", (4.0, 0.3, 2.0), (0.5, -5.3), 5, "net", rail=False)], radius=7)
    sp = (372.0, 121.0)
    cluster(d, "p12_spilled_load", sp, road_yaw(haul, sp) + 12, "stranded_vehicle",
            "A loaded log truck was left at the bridge's west end; its stakes rotted and the load rolled down the "
            "bank.",
            P("truck", (12.0, 2.5, 3.4), kind="log", load="spilled", load_amt=0.4),
            parts=[P("log_pile", (8.0, 2.6, 1.0), (1.0, -6.0), 8, "rolled_1", kind="logs"),
                   P("log_pile", (6.0, 2.0, 0.9), (-4.0, -8.5), -12, "rolled_2", kind="logs")], radius=10)
    cluster(d, "p13_sunk_pod", (SUNK_POD[0] + 1.0, SUNK_POD[1] + 9.0), 160, "thrown_pod",
            "A pod rolled off the rim into the river and lies half under on a gravel bar, a drift of branches "
            "against it (the pod is the map's own piece).",
            P("log_pile", (8.0, 2.6, 1.0), kind="slash"),
            parts=[P("log_fallen", (9.0, 2.0, 1.6), (6.0, 3.0), 20, "drifted_trunk", root_plate=False,
                     branches=True)], radius=12)
    hold = q(292, 0)
    away = towards(hold, SPILL[1])
    mid = ((SPILL[0][0] + SPILL[1][0]) / 2, (SPILL[0][1] + SPILL[1][1]) / 2)
    cluster(d, "p16_the_spill", mid, away, "thrown_pod",
            "Three pods thrown from Hold Aft when it rolled, in a line through a lane of flattened trees, the "
            "knocked-down trunks pointing away from the hold (the pods are the map's own pieces).",
            P("log_fallen", (13.0, 2.4, 1.8), root_plate=False, branches=True),
            parts=[P("log_fallen", (13.0, 2.4, 1.8), (-12.0, 7.0), 4, "flattened_2", root_plate=True,
                     branches=True),
                   P("log_fallen", (12.0, 2.4, 1.8), (-11.0, -7.5), -5, "flattened_3", root_plate=False,
                     branches=False),
                   P("log_fallen", (15.0, 2.4, 1.8), (14.0, -7.0), 3, "flattened_4", root_plate=True,
                     branches=True),
                   P("log_fallen", (12.0, 2.4, 1.8), (27.0, 7.5), -3, "flattened_5", root_plate=False,
                     branches=True),
                   P("scrap_heap", (2.6, 2.0, 0.9), (25.0, -5.0), 30, "torn_skin")], radius=40)
    cluster(d, "p14_deer_stand", (574.0, 220.0), 68, "deer_stand",
            "A forester's hide for the deer count on the thicket's edge, before the fall: a plank box on four legs "
            "with its ladder, a salt-lick post (nest N5).",
            P("watchtower", (3.0, 3.0, 8.6), blind_sides="nsw", lamp=False, windows=False),
            parts=[P("call_post", (0.3, 0.3, 2.0), (9.0, 4.0), 0, "salt_lick", lit=False)], radius=10)
    cluster(d, "p15_bogged_bowser", (646.0, 241.0), 160, "stranded_vehicle",
            "The camp's second fuel bowser sank on the Crater Cut on its way to the survey racks; its hose still "
            "run out, two drums beside it.",
            P("fuel_bowser", (4.2, 1.9, 2.6)),
            parts=[P("drums", (1.2, 1.2, 1.05), (-1.0, -3.2), 0, "drums"),
                   P("flag_line", (6.0, 0.3, 0.8), (5.0, 0.0), 0, "hose", kind="guide_line", every_m=6.0)],
            radius=8)
    cluster(d, "p17_survey_van", (800.0, 400.0), 175, "stranded_vehicle",
            "A district service van the crew took to lay cable from the hamlet's substation toward the crater; "
            "the reel ran out here, the cable lies back toward Pinewatch.",
            P("service_van", (5.2, 2.1, 2.55)),
            parts=[P("cable_reel", (1.0, 1.7, 1.7), (-4.5, 0.0), 0, "empty_reel"),
                   P("flag_line", (30.0, 0.3, 0.8), (-20.0, -2.0), 180, "cable", kind="guide_line", every_m=12.0)],
            radius=36)
    cluster(d, "p18_east_gate", (986.0, 476.0), 180, "gate",
            "The district's gate on the Haul Road, where the map's story starts for anyone who reads signs: the "
            "booth, the boom, the district's map board.",
            P("gate_booth", (2.6, 1.9, 3.05)),
            parts=[P("boom_barrier", (7.0, 0.35, 1.1), (-3.0, -6.0), 90, "boom"),
                   P("notice_board", (2.2, 0.5, 2.2), (2.5, 3.5), 180, "map_board")], radius=9)
    cluster(d, "p19_planters_trailer", (858.0, 172.0), 125, "camp",
            "The last planting crew's caravan at Block 11's edge, trays of seedlings dead in their racks, the water "
            "tank.",
            P("site_cabin", (6.0, 2.4, 2.6)),
            parts=[P("pallets", (2.4, 1.2, 1.6), (0.0, 3.0), 0, "seedling_racks"),
                   P("pallets", (2.4, 1.2, 1.6), (3.0, 3.0), 0, "seedling_racks_2"),
                   P("ibc", (1.2, 1.0, 1.18), (-4.0, 2.4), 0, "water_tank")], radius=7)
    dm_yaw = towards(DEADMAN, q(556, -10))
    cluster(d, "p20_the_deadman", DEADMAN, dm_yaw, "deadman",
            "A tractor chained to three big pines, its winch cable running 100 m to the Bow's stern to hold it. "
            "Each settle drags it a metre; the gouges behind it are the metres it lost.",
            P("plant_vehicle", (5.0, 3.2, 3.2), kind="dozer"),
            parts=[P("crates", (1.1, 0.75, 0.83), (-1.0, 3.0), 0, "toolbox"),
                   P("flag_line", (6.0, 0.3, 0.8), (-5.5, 0.0), 0, "chain", kind="guide_line", every_m=3.0)],
            radius=8)
    # the gauge's cable-car crosses the gorge square to the river: the hut and its tower 1 m back from the west lip,
    # an anchor on the east rim, the ropes between them (KR-098; the rim's ground is at 0 on the west, -0.6 east)
    gx, gy = 213.78, 737.0                      # on the river's middle line
    ge = (0.9769, 0.2137)                       # across the gorge, eastward
    gyaw = math.degrees(math.atan2(ge[1], ge[0]))
    # (5.5 m north along the rim, so the Rim Path ends beside the hut and not under the tower)
    hut_at = (gx - 26.5 * ge[0] - 5.5 * ge[1], gy - 26.5 * ge[1] + 5.5 * ge[0])
    cluster(d, "p21_gauging_hut", hut_at, gyaw, "works",
            "The district's river gauge on the west rim, its hand cable-car stuck mid-span over the gorge (not a "
            "crossing).",
            P("site_cabin", (3.6, 2.6, 2.6)),
            parts=[P("ropeway_tower", (5.0, 3.6, 7.0), (6.0, 0.5), 0, "cable_tower", end="anchor", winch=False,
                     style="steel")], radius=8)
    hut = SMALL_AT["p21"]
    assert math.dist(hut, hut_at) < 0.01, "the gauging hut was moved off a road: its ropes no longer span the gorge"
    a0 = local(hut, gyaw, 8.5, 0.5)             # the tower's +s end, where its rope leaves it
    span, rope_z, east_z = 38.0, 6.6, -0.6
    a1 = (a0[0] + ge[0] * span, a0[1] + ge[1] * span)
    mid = ((a0[0] + a1[0]) / 2, (a0[1] + a1[1]) / 2)
    d.note("the gauge's cable-car: the ropes over the gorge, the car stuck short of the middle, the east anchor")
    # (the piece's foot is on the river's bed, 12.5 m down: lifted so its top is the west tower's rope)
    d.piece("gauge_span", "ropeway_span", mid[0], mid[1], (span, 1.6, 4.0), gyaw, z=12.5 + rope_z - 4.0,
            settings={"sag_m": 2.4, "far_m": -east_z, "car": "hand", "car_at": 0.42})
    d.piece("gauge_far_tower", "ropeway_tower", a1[0] + ge[0] * 2.5, a1[1] + ge[1] * 2.5, (5.0, 3.6, 7.0), gyaw + 180,
            settings={"end": "anchor", "winch": False, "style": "steel"})
    d.write()


# ------------------------------------------------------------------------------------------------ story.ron
# the built places' level yards (the ground is flat there and no tree stands): middle, half sizes, turn
YARDS = [
    ("camp", (540, 608), (52, 42), 20), ("pinewatch", PINEWATCH, (55, 50), 0), ("sawmill", SAWMILL, (40, 32), 15),
    ("lifeboat", LIFEBOAT, (14, 10), 30), ("ranger", RANGER, (18, 14), 20), ("first_camp", LANDING, (30, 24), 0),
    ("freight_pad", DISH, (20, 18), 0), ("lookout", LOOKOUT, (12, 12), 0), ("mast", MAST, (12, 12), 0),
    ("ropehead", ROPEHEAD, (8, 8), 0), ("pod", (660, 690), (6, 6), 35), ("fin", FIN, (8, 8), 70),
]
RULES = {
    "route_place_m": 170.0, "small_apart_m": 60.0, "lane_clear_m": 20.0, "ropeway_clear_m": 6.0, "view_budget": 0.04,
    "view_grid_m": 10.0, "throw_m": 180.0, "nest_max_places": 2, "nest_max_inside": 1, "max_stranded": 5,
    "max_per_kind": 3, "old_cell_m": 9.0, "row_along_m": 4.0, "row_across_m": 4.5, "burn_cell_m": 9.0,
}
# small places a little closer on purpose (the layout's pairs), none yet
CLOSE_PAIRS = []


def pt(p):
    return "(%s, %s)" % (f(float(p[0])), f(float(p[1])))


def pts(ps):
    return "[%s]" % ", ".join(pt(p) for p in ps)


def write_story(small_clear):
    o = ["// HULLFALL's story layout as the map's code reads it (design/maps/colony_wreck/STORY_LAYOUT.md).",
         "// Written by gen_dressing.py: edit that, not this file.", "("]
    o.append("    burn: %s," % pts(BURN))
    o.append("    screen: %s," % pts(SCREEN))
    o.append("    rows: [")
    for k, (poly, bearing, name) in ROWS.items():
        o.append('        (id: "%s", name: "%s", bearing_deg: %s, outline: %s),' % (k, name, f(float(bearing)),
                                                                                   pts(poly)))
    o.append("    ],")
    o.append("    thickets: [")
    for k, (poly, name) in THICKETS.items():
        o.append('        (id: "%s", name: "%s", outline: %s),' % (k, name, pts(poly)))
    o.append("    ],")
    o.append("    cuts: [")
    for k, (poly, bearing, name) in CUTS.items():
        o.append('        (id: "%s", name: "%s", bearing_deg: %s, outline: %s),' % (k, name, f(float(bearing)),
                                                                                   pts(poly)))
    o.append("    ],")
    o.append("    roads: [")
    for name, state, w, ps in ROADS:
        o.append('        (name: "%s", used: %s, width_m: %s, line: %s),' % (name, val(state == "used"),
                                                                           f(float(w)), pts(ps)))
    o.append("    ],")
    o.append("    yards: [")
    for k, c, h, yaw in YARDS:
        o.append('        (id: "%s", at: %s, half: %s, yaw_deg: %s),' % (k, pt(c), pt(h), f(float(yaw))))
    o.append("    ],")
    o.append("    big: [")
    for k, name, c, r, tier in BIG:
        o.append('        (id: "%s", name: "%s", at: %s, radius_m: %s, tier: "%s", inside_claim: %s),' % (
            k, name, pt(c), f(float(r)), tier, val(inside(c, CLAIM))))
    o.append("    ],")
    o.append("    small: [")
    for k, name, kind, c, layer in SMALL:
        o.append('        (id: "%s", name: "%s", kind: "%s", at: %s, layer: "%s", clear_m: %s),' % (
            k, name, kind, pt(SMALL_AT.get(k, c)), layer, f(float(small_clear.get(k, 8.0)))))
    o.append("    ],")
    o.append("    nests: [")
    for k, name, eye, bearing, half, rng, floor, over in NESTS:
        o.append('        (id: "%s", name: "%s", at: %s, facing_deg: %s, half_deg: %s, range_m: %s, floor_z: %s, '
                 'over_ground: %s),' % (k, name, pt(eye), f(bearing), f(half), f(rng), f(floor), str(over).lower()))
    o.append("    ],")
    o.append("    lanes: [%s]," % ", ".join("(%s, %s)" % (pt(a), pt(b)) for a, b in LANES))
    o.append("    routes: [")
    for r in ROUTES:
        o.append("        %s," % pts(r))
    o.append("    ],")
    o.append("    claim: %s," % pts(CLAIM))
    o.append("    patrol: %s," % pts(offset(CLAIM, 4.0)))
    o.append("    gates: [%s]," % ", ".join('("%s", %s)' % (k, pt(g)) for k, g in GATES.items()))
    o.append("    wreckage: [")
    for k, kind, c, yaw, lift, trace in WRECKAGE:
        o.append('        (id: "%s", kind: "%s", at: %s, yaw_deg: %s, lift_m: %s, trace: "%s"),' % (
            k, kind, pt(c), f(float(yaw)), f(float(lift)), trace))
    o.append("    ],")
    o.append("    fin_gouges: %s," % pts(FIN_GOUGES))
    o.append("    pod_trace: %s," % pts(POD_TRACE))
    o.append("    deadman: %s," % pt(DEADMAN))
    o.append("    unlinked: %s," % pts(UNLINKED))
    o.append("    close_pairs: [%s]," % ", ".join('("%s", "%s")' % pr for pr in CLOSE_PAIRS))
    for k, v in RULES.items():
        o.append("    %s: %s," % (k, f(float(v)) if isinstance(v, float) else v))
    o.append(")")
    with open(os.path.join(HERE, "story.ron"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(o) + "\n")


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    claim()
    camp()
    forest()
    roads()
    district()
    ropeways()
    cuts()
    scar()
    n = ring_doc()
    small()
    write_story(SMALL_CLEAR)
    print("blowdown trunks:", n, "claim line", round(plen(CLAIM)), "m")
    print("moved off roads:", MOVED, MOVED_CLUSTERS)
