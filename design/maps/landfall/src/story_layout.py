"""LANDFALL VALLEY's story layout (STORY_LAYOUT.md): Old Haven, the colony's first town, in the valley of the
Landfall. The single source of truth for the story plan: every street, lot, place and line. make_story_plan.py draws it.

Design frame: metres, x east, y north, origin the south-west corner. Bounds 0..800 both ways.
"""
import math
import random

SIZE = 800.0
SQUARE_C = (380.0, 438.0)
# Landfall Square (v0.4): not a rectangle but the ring the founders cleared round the lander. The first eight modules
# stand in a crescent on its south side (Founders' Row), the hall closes its north side; the High Street crosses it.
# An oval, flattened at the hall, its edge a little irregular, as a place paved over a century is.
RING_C = (380.0, 444.0)     # the crescent's middle
RING_R = 41.0               # the square's south edge, the modules' fronts
_JIT = [0.0, 1.2, -0.8, 1.6, -1.4, 0.6, -0.4, 1.0]


def _square_poly():
    pts = []
    for k, a in enumerate(range(200, 341, 20)):
        r = RING_R + _JIT[k % len(_JIT)]
        pts.append((round(RING_C[0] + r * math.cos(math.radians(a)), 1),
                    round(RING_C[1] + r * math.sin(math.radians(a)), 1)))
    return pts + [(425.0, 447.0), (411.0, 457.5), (393.0, 461.0), (367.0, 461.0), (349.0, 457.0), (335.5, 446.0)]


SQUARE_POLY = _square_poly()
SQUARE = (min(p[0] for p in SQUARE_POLY), min(p[1] for p in SQUARE_POLY),
          max(p[0] for p in SQUARE_POLY), max(p[1] for p in SQUARE_POLY))   # its bounding box
ROW_ANGLES = [215.0, 229.0, 243.0, 257.0, 283.0, 297.0, 311.0, 325.0]     # Founders' Row's modules, round RING_C
OAK = (409.0, 437.0, 4.5)
# the buildings that close the square's corners between the streets: (id, middle, yaw, along, deep, storeys, use,
# door side, what it is). With the hall, the Row, the First Light and the Charter Office they wall the square in;
# only the streets come out of it.
SQUARE_FRONTS = [
    ("post_office", (338.0, 468.0), 0.0, 9.0, 13.0, 2, "shop", "s", "the post office and the baker's, by Mill Lane"),
    ("hall_row", (407.0, 467.5), 0.0, 18.0, 10.0, 2, "terrace", "s", "Hall Row: three shops facing the hall's square"),
    ("valley_stores", (432.0, 420.0), 250.0, 14.0, 11.0, 2, "shop", "s", "Valley Stores on the corner of School Lane"),
    ("surgery", (329.0, 416.0), 114.0, 12.0, 10.0, 2, "office", "s", "the doctor's surgery and chemist, by Bell Lane"),
]   # the Founders' Oak on its grass island (x, y, island radius)


def _arc_band(c, a0, a1, r0, r1, step=6):
    """A band of a ring between two angles (deg) and two radii, as a polygon."""
    ang = list(range(int(a0), int(a1), step)) + [a1]
    outer = [(c[0] + r1 * math.cos(math.radians(a)), c[1] + r1 * math.sin(math.radians(a))) for a in ang]
    inner = [(c[0] + r0 * math.cos(math.radians(a)), c[1] + r0 * math.sin(math.radians(a))) for a in reversed(ang)]
    return [(round(x, 1), round(y, 1)) for x, y in outer + inner]


def row_modules():
    """Founders' Row: each module's middle, its yaw (its door faces the lander) and its size (along, deep)."""
    out = []
    for a in ROW_ANGLES:
        r = RING_R + 1.0 + 4.0
        c = (RING_C[0] + r * math.cos(math.radians(a)), RING_C[1] + r * math.sin(math.radians(a)))
        out.append(((round(c[0], 2), round(c[1], 2)), round(a + 90.0, 2), 5.6, 8.0))
    return out


def in_square(p):
    """Inside the square's outline (even-odd)."""
    x, y, inside = p[0], p[1], False
    n = len(SQUARE_POLY)
    for i in range(n):
        (ax, ay), (bx, by) = SQUARE_POLY[i], SQUARE_POLY[(i + 1) % n]
        if (ay > y) != (by > y) and x < ax + (y - ay) * (bx - ax) / (by - ay):
            inside = not inside
    return inside

# ---------------------------------------------------------------------------------------------------- the river
RIVER = [(90, 800), (150, 742), (230, 682), (300, 628), (370, 603), (440, 594), (510, 572), (562, 528), (588, 462),
         (594, 392), (604, 322), (628, 252), (658, 182), (688, 112), (704, 42), (708, 0)]
RIVER_W = 22.0
MILL_POND = []
LEAT = []

# ------------------------------------------------------------------------------------------- relief (as a sketch)
HILLS = [  # (x, y, radius, height above the river, name)
    ("Silo Rise", 150, 270, 170, 26),
    ("Pylon Hill", 690, 700, 150, 34),
    ("North Ridge", 260, 770, 220, 22),
    ("Orchard Bank", 560, 150, 140, 14),
    ("Town Terrace", 400, 420, 190, 9),
]

# ----------------------------------------------------------------------------------------------------- streets
# (name, kind, width, points). kind: high (asphalt, kerbs, pavements), street (asphalt), lane (gravel), track (ruts)
STREETS = [
    ("High Street West", "high", 9.0, [(0, 412), (90, 414), (150, 418), (230, 422), (300, 428), (338, 437)]),
    ("High Street East", "high", 9.0, [(423, 438), (450, 440), (500, 446), (545, 452), (575, 456), (605, 460),
                                        (640, 463), (700, 468), (770, 472), (800, 472)]),
    ("Mill Lane", "street", 7.0, [(350, 458), (348, 480), (356, 520), (370, 550), (377, 582), (380, 610), (385, 640)]),
    ("Charter Street", "street", 7.0, [(380, 404), (382, 370), (388, 320), (394, 250), (400, 160), (402, 60),
                                        (405, 18)]),
    ("School Lane", "street", 6.5, [(440, 440), (458, 414), (490, 386), (532, 378), (575, 364)]),
    ("Bell Lane", "street", 6.0, [(322, 431), (308, 404), (292, 376), (262, 346), (226, 336), (190, 330)]),
    ("Back Lane North", "street", 5.5, [(300, 426), (304, 478), (326, 520), (366, 534)]),
    ("Back Lane East", "street", 5.5, [(452, 440), (466, 488), (474, 520), (512, 534)]),
    ("Weir Path", "path", 2.5, [(575, 364), (622, 352)]),
    ("Works Road", "lane", 5.0, [(650, 462), (690, 447), (738, 437)]),
    ("The New Close", "street", 6.0, [(388, 258), (350, 256), (318, 250)]),
    ("North Track", "track", 4.5, [(385, 640), (372, 700), (344, 760), (332, 800)]),
    ("Silo Farm Lane", "lane", 4.5, [(190, 330), (176, 300), (150, 278)]),
    ("Dike Lane", "lane", 4.5, [(150, 418), (148, 330), (150, 250), (152, 150), (156, 70)]),
    ("Line Farm Lane", "lane", 4.5, [(676, 466), (684, 545), (670, 620), (626, 662), (592, 684), (574, 691)]),
    ("Orchard Lane", "lane", 4.5, [(400, 160), (470, 156), (528, 150), (566, 140)]),
    ("Pylon Track", "track", 4.0, [(626, 662), (656, 660), (684, 684), (692, 700)]),
    ("Hut Track", "track", 3.5, [(332, 760), (250, 742), (170, 722), (104, 694)]),
    ("West Track", "track", 4.0, [(90, 414), (60, 470), (30, 520), (0, 548)]),
]
HIGHWAY = [(783, y) for y in range(0, 801, 40)]   # on its embankment, the map's east edge
DIKE_Y = 16.0

BRIDGES = [  # (id, name, kind, a, b)
    ("C1", "Mill Bridge", "stone arches", (376, 582), (382, 616)),
    ("C2", "Road Bridge", "girder", (572, 456), (608, 460)),
    ("C3", "The Weir", "weir and catwalk", (580, 362), (616, 354)),
    ("C4", "Plank Bridge", "timber trestle", (218, 676), (246, 700)),
]

# ----------------------------------------------------------------------------------------------- major places
# (id, name, district, rect or poly, label at, short story)
DISTRICTS = {
    "square": "#e8735a",   # Landfall Square, the founders' core
    "old": "#c9584a",      # the old town (brick and tile)
    "river": "#5b8fb0",    # the river works (stone, concrete, steel)
    "new": "#e0a23a",      # New Haven, the building site
    "farm": "#a7884f",     # farms (timber, sheet)
    "edge": "#6f7b86",     # edge sites (highway, power, dike)
}

PLACES = [
    ("P1", "Founders' Hall", "square", [(367, 457), (393, 457), (393, 483), (367, 483)], (380, 490),
     "the lander, on its belly where it set down in year 0; legs cut away, roofed, its hold the town's meeting hall; "
     "its beacon mast the clock tower"),
    ("P2", "Landfall Square", "square", SQUARE_POLY, (380, 436),
     "set for the Landfall Day supper: long tables, stalls, a stage before the hall's ramp, bunting"),
    ("P3", "Founders' Row", "square", _arc_band(RING_C, 209, 263, RING_R + 1, RING_R + 9), (380, 392),
     "the first eight habitat modules, curved roofs, now the market hall's shops"),
    ("P3", "Founders' Row", "square", _arc_band(RING_C, 277, 331, RING_R + 1, RING_R + 9), None, ""),
    ("P4", "The First Light", "old", [(318, 446), (334, 446), (334, 460), (318, 460)], (316, 466),
     "the pub on the square's west side; its function room laid for the festival"),
    ("P5", "Charter Office", "old", [(421, 454), (437, 454), (437, 470), (421, 470)], (444, 476),
     "the town's offices and the bank, three storeys; the colony's records in its vault"),
    ("P6", "Landfall School", "old", [(462, 340), (518, 340), (518, 376), (462, 376)], (490, 334),
     "school and yard; the children's Landfall pageant costumes on the pegs"),
    ("P7", "Festival Field", "old", [(486, 262), (556, 262), (556, 326), (486, 326)], (521, 256),
     "the football pitch, the festival's car park: cars in rows, a fairground ride, the generator"),
    ("P8", "Valley Motors", "old", [(490, 457), (538, 457), (538, 490), (490, 490)], (514, 496),
     "the garage on the High Street: a car on the lift, the tow truck, the pumps out front"),
    ("P9", "The Mill", "river", [(337, 657), (351, 657), (351, 669), (337, 669)], (330, 677),
     "the oldest building after the hall: three floors and a loft, the wheel in its race, the mill pond"),
    ("P10", "Allotments", "river", [(420, 512), (470, 512), (470, 542), (420, 542)], (445, 527),
     "sheds, water butts, a greenhouse, beans on canes, on the river meadow below the town"),
    ("P11", "Water Works", "river", [(638, 300), (740, 300), (740, 432), (638, 432)], (689, 366),
     "downstream of the town at the Weir: eggs, clarifiers, aeration, the stair tower"),
    ("P12", "Container Park", "river", [(612, 478), (664, 478), (664, 538), (612, 538)], (638, 544),
     "the recycling park on the road out, by the Road Bridge"),
    ("P13", "The New Close", "new", [(264, 202), (382, 202), (382, 330), (264, 330)], (323, 196),
     "the town's newest street: the finished half a cul-de-sac round its turning head, houses fanned round it with "
     "their gardens filling the plots behind; Sage and Clay, the show homes; beyond the site gate the Shells, the "
     "cranes, the foundations of the next houses, the site office"),
    ("P14", "Self-Storage", "new", [(416, 218), (478, 218), (478, 276), (416, 276)], (447, 212),
     "units on Charter Street, roller doors, a removal van half loaded"),
    ("P15", "Silo Farm", "farm", [(100, 236), (205, 236), (205, 331), (100, 331)], (152, 228),
     "the big farm on Silo Rise: yard, barn with hayloft, stables, machine shed, silo"),
    ("P16", "Glasshouses", "farm", [(215, 520), (310, 520), (310, 600), (215, 600)], (262, 512),
     "the market garden between the town and the river: three glasshouses, the packing shed"),
    ("P17", "Line Farm", "farm", [(544, 668), (590, 668), (590, 712), (544, 712)], (567, 662),
     "under the pylon line: house, barn, horse box"),
    ("P18", "Dike Farm", "farm", [(130, 60), (176, 60), (176, 96), (130, 96)], (153, 52),
     "behind the flood dike: low house, cattle shed"),
    ("P19", "The Orchard", "farm", [(520, 120), (610, 120), (610, 190), (520, 190)], (565, 112),
     "apple rows on the bank, hives, a picking shed"),
    ("P20", "Chapel Crossroads", "old", [(136, 428), (164, 428), (164, 452), (136, 452)], (150, 458),
     "the chapel at the crossroads on the High Street west, its graveyard, the founders' graves"),
    ("P21", "Gas Station", "edge", [(692, 476), (748, 476), (748, 536), (692, 536)], (720, 542),
     "on the road out by the highway underpass U1"),
    ("P22", "Substation", "edge", [(650, 704), (692, 704), (692, 748), (650, 748)], (671, 756),
     "on Pylon Hill; the line comes in from the highway and runs down to the works"),
    ("P23", "Sluice House", "edge", [(680, 18), (700, 18), (700, 32), (680, 32)], (690, 40),
     "on the dike where the river leaves; the culvert beside it (X2)"),
    ("P24", "Logging Camp", "edge", [(300, 740), (350, 740), (350, 770), (300, 770)], (325, 776),
     "in the North Woods on the track out: stacks, a skidder, the crew's cabins"),
    ("P25", "Forester's Hut", "edge", [(92, 700), (108, 700), (108, 712), (92, 712)], (100, 690),
     "in the West Woods, its high seat over the clearing"),
]

# ---------------------------------------------------------------------------------------------- small stories
SMALL = [  # (x, y, one-line story)
    (470, 441, "the Landfall float on the High Street: a paper lander on a farm trailer, the tractor still hitched"),
    (432, 427, "the fairground van and its generator, cables to the stalls"),
    (366, 592, "a car nose-down in the river by the Mill Bridge: it missed the bridge in the dark"),
    (505, 545, "a camper van at the river bend, fishing rods out, two chairs"),
    (228, 384, "a tractor stopped mid-field with a trailer of hay bales, one bale fallen"),
    (590, 470, "under the Road Bridge: a squatter's camp from after the Hush, tarp, dead fire, a stash"),
    (300, 470, "a delivery van on Back Lane North, doors open, parcels on the step"),
    (60, 560, "a scout camp in the West Woods: tents, a flag pole, a cold fire pit"),
    (200, 150, "a crashed survey drone in the maize, its trail of flattened stalks"),
    (410, 252, "a removal van half loaded at the storage units"),
    (372, 284, "the site office's portable toilets and a skip of offcuts"),
    (678, 582, "a horse box on Line Farm Lane, its ramp down, no horse"),
    (560, 160, "a treehouse in the oldest apple tree"),
    (745, 471, "a broken-down Roadcrew line-painter on the High Street by the highway, half a white line"),
    (200, 420, "THE ROADCREW's resurfacing on the High Street west: cones, a roller, fresh tarmac on a dead road"),
    (402, 120, "a bus at the stop on Charter Street, its sign still showing LANDFALL DAY SPECIAL"),
    (236, 650, "the Plank Bridge's anglers' hut"),
    (720, 430, "a lay-by on the road out with a burger van"),
    (110, 380, "a sheep fold of hurdles on Silo Rise's flank"),
    (600, 240, "a pumping station kiosk on the river path, its door kicked in"),
    (480, 600, "the boat club's slipway and racks of canoes"),
    (274, 318, "the building site's spoil heap and a dumper truck stuck in it"),
]

# --------------------------------------------------------------------------------------- nests, views, weather
NESTS = [  # (name, at, facing deg, half-angle deg, reach m, the way up, the counter)
    ("Hall Mast", (380, 481), 270, 55, 170, "the ladder inside the mast, from the hall's gallery",
     "the mast is lit and exposed; the crane cab and the Charter Office roof see it"),
    ("Crane Cab", (330, 300), 60, 40, 220, "the mast ladder: 30 m, 25 s on the rungs",
     "the climb is in plain view; the Shells' top floor is level with the jib"),
    ("Silo Top", (197, 281), 30, 50, 230, "the caged ladder",
     "the farm's barn loft and the hedgerows give a flank; one way down"),
    ("Mill Loft", (344, 667), 120, 45, 160, "the mill's stairs to the loft's hoist door",
     "the Allotments' sheds and the river bank below; the door is the only window"),
    ("Egg Deck", (728, 408), 220, 50, 200, "the stair tower and the egg bridges",
     "the clarifiers and the aeration block hide a flank; the tower is loud steel"),
]
LONG_LANES = [  # (name, a, b, why)
    ("High Street West", (0, 412), (300, 426), "the old road in from the west: straight past the Chapel; the float "
     "and the Roadcrew's roller are the cover"),
    ("The highway", (783, 0), (783, 800), "on its embankment: seen from Pylon Hill and the Gas Station"),
    ("The river south", (604, 322), (704, 42), "open water down to the dike; the Water Works watches it"),
]

# ----------------------------------------------------------------------------------------- gameplay: modes
DROPS = [("D1", "Dike West", (90, 40)), ("D2", "Sluice Meadow", (600, 70)), ("D3", "Gas Forecourt", (730, 584)),
         ("D4", "Pylon Field", (720, 650)), ("D5", "Logging Track", (300, 790)), ("D6", "Hut Clearing", (110, 740)),
         ("D7", "West Track", (30, 470)), ("D8", "Silo Rise", (70, 250))]
EXTRACTS = [
    ("X1", "Logging Track", (332, 796), "always; walk out past the barrier"),
    ("X2", "Sluice Culvert", (708, 12), "always; no backpack"),
    ("X3", "Lay-by Pickup", (780, 620), "always; call it at the post, 30 s"),
    ("X4", "West Track", (4, 546), "always; walk out"),
    ("X5", "Pylon Lift", (700, 760), "from 05:00; throw the Substation breaker"),
    ("X6", "Founders' Beacon", (380, 466), "from 15:00; light the hall's beacon: 60 s, loud, seen across the valley"),
]
BR_PHASES = [(0, "whole map"), (1, 330), (2, 215), (3, 135), (4, 78), (5, 36), (6, 0)]
NO_DROP_R = 250.0   # royale picks land outside this distance from the square

# ----------------------------------------------------------------------------------------------- the town's lots
# The old town is built along its streets, as a village grows: terraces near the square, semis and detached houses
# with gardens farther out, alleys between terrace runs, nothing within a junction's mouth. Lots are drawn here and
# become building_shell pieces when built.
TOWN_STREETS = ["High Street West", "High Street East", "Mill Lane", "Charter Street", "School Lane", "Bell Lane",
                "Back Lane North", "Back Lane East"]
NO_BUILD = [  # rects lots keep out of: the square, the hall, named places, bridges' approaches
    (348, 606, 378, 640), (186, 300, 260, 362), (560, 440, 620, 476), (426, 540, 504, 580), (206, 516, 294, 594),
]


def _dist(p, q):
    return math.hypot(p[0] - q[0], p[1] - q[1])


def street(name):
    return next(s for s in STREETS if s[0] == name)


def lot_rect(c, yaw, w, d):
    ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    nx, ny = -uy, ux
    return [(c[0] + ux * sx * w / 2 + nx * sy * d / 2, c[1] + uy * sx * w / 2 + ny * sy * d / 2)
            for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def _rect_samples(r, step=2.0):
    out = []
    for i in range(4):
        a, b = r[i], r[(i + 1) % 4]
        n = max(1, int(_dist(a, b) / step))
        out += [(a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n) for k in range(n)]
    out.append((sum(q[0] for q in r) / 4, sum(q[1] for q in r) / 4))
    return out


def _rects_overlap(r1, r2, pad=1.0):
    # separating axis on the two rectangles' edge normals
    for r in (r1, r2):
        for i in range(2):
            ax_, ay_ = r[i + 1][0] - r[i][0], r[i + 1][1] - r[i][1]
            n = math.hypot(ax_, ay_) or 1.0
            ax_, ay_ = ax_ / n, ay_ / n
            p1 = [q[0] * ax_ + q[1] * ay_ for q in r1]
            p2 = [q[0] * ax_ + q[1] * ay_ for q in r2]
            if max(p1) + pad < min(p2) or max(p2) + pad < min(p1):
                return False
    return True


PLACE_CLEAR = 8.0  # houses keep this far from a place's outline: every place has room round it
CORE_R = 120.0     # terraces: a continuous street front, broken by an alley now and then
TOWN_R = 230.0     # semis and detached houses with front gardens, out to here


def lots(seed=7):
    """The town's buildings along its streets: (centre, yaw deg, length along the street, depth, storeys, kind,
    homes, side: 1 when the street is on the building's -t side (its door side s), -1 when on +t (n)). Near the square: terraces, wall to wall, set at the pavement, an alley every few houses. Farther out:
    semis and detached houses behind front gardens, with a drive between."""
    rnd = random.Random(seed)
    out = []
    keep_out = list(NO_BUILD) + [f[0] for f in FIELDS]
    for pl in PLACES:
        xs, ys = [q[0] for q in pl[3]], [q[1] for q in pl[3]]
        keep_out.append((min(xs) - PLACE_CLEAR, min(ys) - PLACE_CLEAR, max(xs) + PLACE_CLEAR, max(ys) + PLACE_CLEAR))
    nb = [[(q[0], q[1]), (q[2], q[1]), (q[2], q[3]), (q[0], q[3])] for q in keep_out]
    for name, kind, w, pts in STREETS:
        if name not in TOWN_STREETS:
            continue
        for side in (-1, 1):
            for i in range(len(pts) - 1):
                a, b = pts[i], pts[i + 1]
                seg = _dist(a, b)
                ux, uy = (b[0] - a[0]) / seg, (b[1] - a[1]) / seg
                nx, ny = -uy * side, ux * side
                t = 2.0
                while t < seg - 2.0:
                    p = (a[0] + ux * t, a[1] + uy * t)
                    r = _dist(p, SQUARE_C)
                    if r > TOWN_R:
                        break
                    if r < CORE_R:
                        n, lw, dep, back, st, lk = rnd.randint(3, 6), 6.0, 10.0, 0.6, rnd.choice((2, 2, 3)), "terrace"
                        gap = rnd.choice((0.0, 0.0, 2.5))          # wall to wall, or an alley
                    else:
                        n = rnd.choice((1, 2, 2))
                        lw, dep, back, st = (9.0 if n == 1 else 7.0), 9.5, rnd.uniform(5, 8), 2
                        lk = "detached" if n == 1 else "semi"
                        gap = rnd.uniform(4.0, 7.0)
                    placed = False
                    while n >= 1 and not placed:
                        run = n * lw
                        if t + run > seg - 2.0:
                            n -= 1
                            continue
                        off = w / 2 + 2.0 + back + dep / 2
                        c = (a[0] + ux * (t + run / 2) + nx * off, a[1] + uy * (t + run / 2) + ny * off)
                        yaw = math.degrees(math.atan2(uy, ux))
                        rect = lot_rect(c, yaw, run, dep)
                        ok = not any(_rects_overlap(rect, q, 0.5) for q in nb)
                        ok = ok and not any(_rects_overlap(rect, lot_rect(o[0], o[1], o[2], o[3]), 0.3) for o in out)
                        ok = ok and not any(_rects_overlap(rect, lot_rect(mc, my, mw + 2.0, md), 0.5)
                                            for mc, my, mw, md in row_modules())
                        ok = ok and not any(_rects_overlap(rect, lot_rect(fc, fy, fw, fd), 1.0)
                                            for _, fc, fy, fw, fd, *_ in SQUARE_FRONTS)
                        if ok:
                            for sp in _rect_samples(rect):
                                if in_square(sp) or _poly_dist(sp, SQUARE_POLY + SQUARE_POLY[:1]) < 1.0:
                                    ok = False
                                    break
                                if _river_dist(sp) < RIVER_W / 2 + 30:   # (clear of the bank: it eases down to the water over ~30 m)
                                    ok = False
                                    break
                                for o in STREETS:
                                    if o[1] != "path" and _poly_dist(sp, o[3]) < o[2] / 2 + 1.5:
                                        ok = False
                                        break
                                if not ok:
                                    break
                        if ok:
                            out.append((c, yaw, run, dep, st, lk, n, side))
                            placed = True
                        else:
                            n -= 1 if lk == "terrace" else n
                    t += (n * lw + gap) if placed else 3.0
    return out


def _seg_dist(p, a, b):
    ax, ay = b[0] - a[0], b[1] - a[1]
    l2 = ax * ax + ay * ay or 1.0
    t = max(0.0, min(1.0, ((p[0] - a[0]) * ax + (p[1] - a[1]) * ay) / l2))
    return math.hypot(p[0] - a[0] - ax * t, p[1] - a[1] - ay * t)


def _poly_dist(p, pts):
    return min(_seg_dist(p, pts[i], pts[i + 1]) for i in range(len(pts) - 1))


def _river_dist(p):
    return _poly_dist(p, RIVER)


# ------------------------------------------------------------------------------------------------- the land
FIELDS = [  # (rect, crop)  crop: maize (tall, hides), wheat, hay (bales), pasture, ploughed
    ((40, 120, 130, 230), "pasture"), ((200, 60, 300, 200), "maize"), ((310, 60, 390, 200), "wheat"),
    ((420, 40, 500, 140), "hay"), ((196, 354, 264, 412), "hay"), ((40, 280, 100, 390), "ploughed"),
    ((600, 520, 700, 640), "pasture"), ((420, 640, 540, 720), "wheat"), ((560, 590, 620, 660), "maize"),
    ((20, 600, 90, 680), "pasture"),
]
WOODS = [
    [(0, 560), (60, 580), (110, 640), (150, 700), (200, 760), (240, 800), (0, 800)],
    [(250, 800), (300, 730), (380, 720), (440, 740), (520, 760), (560, 800)],
    [(0, 0), (60, 0), (40, 60), (20, 110), (0, 130)],
    [(720, 760), (760, 720), (772, 800), (700, 800)],
]


# ------------------------------------------------------------------------------------------ the New Close (v0.4)
# The finished half of the town's newest street: a cul-de-sac off Charter Street, two houses along it and five fanned
# round its turning head, each facing the head. Their gardens are as big as the land allows: every bit of the plot
# behind the houses goes to the nearest house (the cells of a Voronoi split), out to the site fence and the field.
# Beyond the head's north side the site gate: the half still being built (the Shells, the cranes, the foundations).
CLOSE_HEAD = (310.0, 248.0, 9.0)          # the turning head (x, y, radius)
CLOSE_GARDEN_RECT = (264.5, 202.5, 381.5, 275.0)   # the plots' land: the field to the south, the site fence north
CLOSE_SITE = (264.0, 278.0, 382.0, 330.0)          # behind the site fence
CLOSE_SHOW = [("show_sage", (352.0, 268.5)), ("show_clay", (371.0, 268.5))]   # the show homes, 14 x 11, facing south
CLOSE_GARDEN_MAX = 34.0


def _close_lots():
    out = []
    bx, by, br = CLOSE_HEAD
    for k, a in enumerate((150.0, 190.0, 230.0, 270.0, 305.0)):
        r = br + 6.5 + 4.5
        c = (round(bx + r * math.cos(math.radians(a)), 2), round(by + r * math.sin(math.radians(a)), 2))
        out.append((c, round(a + 90.0, 2), 8.5, 9.0, 2, "detached", 1, -1.0))
    for x in (351.0, 370.0):
        out.append(((x, 241.0), 0.0, 9.0, 9.5, 2, "detached", 1, -1.0))
    return out


def _clip(poly, a, b, c):
    """Keep the part of a convex polygon where a*x + b*y <= c (Sutherland-Hodgman, one edge)."""
    out = []
    for i in range(len(poly)):
        p, q = poly[i], poly[(i + 1) % len(poly)]
        fp, fq = a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c
        if fp <= 0:
            out.append(p)
        if (fp < 0) != (fq < 0) and fp != fq:
            t = fp / (fp - fq)
            out.append((p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t))
    return out


def _close_gardens(lots_):
    x0, y0, x1, y1 = CLOSE_GARDEN_RECT
    sites = [lt[0] for lt in lots_] + [c for _, c in CLOSE_SHOW]
    out = []
    for i, (c, yaw, run, dep, st, kind, n, side) in enumerate(lots_):
        poly = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        for j, o in enumerate(sites):
            if j == i:
                continue
            # nearer c than o: (o - c) . p <= (|o|^2 - |c|^2) / 2
            poly = _clip(poly, o[0] - c[0], o[1] - c[1], (o[0] ** 2 + o[1] ** 2 - c[0] ** 2 - c[1] ** 2) / 2.0)
        ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        gx, gy = uy * side, -ux * side       # the garden's way: away from the street (side * the lot's normal)
        gx, gy = -gx, -gy
        # behind the house's back wall, and no deeper than CLOSE_GARDEN_MAX
        back = gx * c[0] + gy * c[1] + dep / 2.0
        poly = _clip(poly, -gx, -gy, -back)
        poly = _clip(poly, gx, gy, back + CLOSE_GARDEN_MAX)
        out.append([(round(p[0], 2), round(p[1], 2)) for p in poly])
    return out


CLOSE_LOTS = _close_lots()
CLOSE_GARDENS = _close_gardens(CLOSE_LOTS)
