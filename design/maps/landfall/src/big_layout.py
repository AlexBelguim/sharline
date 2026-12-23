"""LANDFALL's big plan (BIG_PLAN.md): the village of v0.4 with 200 m of new land on every side, four hot places and
filled outskirts. The single source of its numbers; make_big_plan.py draws and measures it.

Design frame: metres, x east, y north, origin the south-west corner, bounds 0..1200. The village keeps its own file
(story_layout.py); everything in it stands at +200, +200 here.
"""
import math

import numpy as np

import story_layout as S

SIZE = 1200.0
OFF = 200.0


def o(p):
    return (p[0] + OFF, p[1] + OFF)


SQUARE = o(S.SQUARE_C)
RIVER = [(150, 1200), (205, 1110), (245, 1050)] + [o(p) for p in S.RIVER[:-1]] + [(908, 170), (930, 90), (925, 0)]
HIGHWAY = [(1015, 1200), (1000, 1080), (983, 940), (983, 380), (992, 200), (1015, 90), (1040, 0)]
RAIL = [(0, 178), (120, 200), (300, 214), (600, 216), (900, 216), (992, 214), (1100, 200), (1200, 178)]
RAIL_TUNNEL = ((60, 189), (212, 207))

# (name, middle, height m, half-height radius m)
HILLS = [("Silo Rise", (350, 470), 20, 105), ("Pylon Hill", (890, 915), 42, 95), ("North Ridge", (450, 1010), 26, 115),
         ("Orchard Bank", (765, 350), 12, 85), ("Keel Down", (120, 850), 36, 125), ("Quarry Hill", (120, 330), 46, 115),
         ("East Moor", (1130, 610), 30, 120), ("South Down", (520, 60), 24, 105), ("Reservoir Hill", (640, 1140), 34, 95),
         ("Gorse Hill", (1130, 60), 18, 90)]
PIT = [((185, 345), 62, 6.0), ((178, 338), 42, -2.0)]       # the quarry's benches: middle, radius, floor height


def seg(p, a, b):
    d = (b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2 or 1.0
    t = np.clip(((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / d, 0, 1)
    return np.hypot(p[0] - a[0] - (b[0] - a[0]) * t, p[1] - a[1] - (b[1] - a[1]) * t)


def line_dist(p, pts):
    out = seg(p, pts[0], pts[1])
    for a, b in zip(pts[1:], pts[2:]):
        out = np.minimum(out, seg(p, a, b))
    return out


def smooth(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def height(x, y):
    """The ground's height over the river (numpy arrays or numbers)."""
    p = (x, y)
    rd = line_dist(p, RIVER)
    z = 3.5 + 6.0 * smooth(20, 250, rd)
    for _, (hx, hy), h, r in HILLS:
        z = z + h * np.exp(-0.693 * ((x - hx) ** 2 + (y - hy) ** 2) / (r * r))
    z = z + 1.6 * np.sin(x / 61 + .7) * np.cos(y / 47 - .3) + .8 * np.sin(x / 23 + y / 31)
    town = np.hypot(x - SQUARE[0], y - SQUARE[1])
    k = 1 - smooth(130, 215, town)
    z = z * (1 - k) + np.maximum(z, 9.5) * 0 * k + 9.5 * k          # the town's terrace
    for (cx, cy), r, floor in PIT:
        k = 1 - smooth(r - 5, r + 3, np.hypot(x - cx, y - cy))
        z = z * (1 - k) + np.minimum(z, floor) * k
    z = -1.5 + (z + 1.5) * smooth(9, 38, rd)
    for pts, half, top, slope in ((RAIL, 7, 9.0, 24), (HIGHWAY, 14, 12.0, 26)):
        d = line_dist(p, pts)
        k = 1 - smooth(half, half + slope, d)
        if pts is RAIL:                                                    # level at 9 m: a cutting, a bank, then the tunnel
            k = k * smooth(206, 216, x)
        hole = rd < 16                                                     # both cross the river on bridges
        z = np.where(hole, z, z * (1 - k) + top * k)
    return z


HOT = [   # (key, name, middle, radius, why people fight there)
    ("A", "Landfall Square", SQUARE, 78, "Founders' Hall, the Charter Office vault"),
    ("B", "The Water Works", (889, 566), 78, "eggs, filter halls, the Main under the river"),
    ("C", "The Keel", (240, 812), 88, "the ark's ribs, its museum, a buried deck"),
    ("D", "Landfall Halt", (590, 216), 80, "the festival train, the station, the goods shed"),
]
MID = [
    ("Founders' Quarry", (180, 340), 62), ("The New Close", (523, 466), 66), ("Silo Farm", (352, 484), 56),
    ("The Mill", (544, 863), 34), ("Container Park", (838, 708), 34), ("Self-Storage", (647, 447), 36),
    ("School and Festival Field", (708, 520), 62), ("Pylon Hill Substation", (871, 926), 34),
    ("Valley Services", (1000, 712), 50),
]
# the village's own smaller places, already designed (v0.4)
KEPT = [("The First Light", (526, 653)), ("Charter Office", (629, 662)), ("Founders' Row", (580, 592)), ("Valley Motors", (714, 674)),
        ("Allotments", (645, 727)), ("Glasshouses", (462, 760)), ("Line Farm", (767, 890)), ("Dike Farm", (353, 278)),
        ("The Orchard", (765, 355)), ("Chapel Crossroads", (350, 640)), ("Sluice House", (890, 236)),
        ("Logging Camp", (525, 955)), ("Forester's Hut", (300, 906))]
KEPT_SMALL = [(o((x, y)), what) for x, y, what in S.SMALL]
# new small places, each with a reason to be there
NEW = [
    ("Quarry Cottages", (292, 352), "the quarrymen's row, six doors, one kitchen still laid"),
    ("Powder House", (70, 420), "the quarry's explosives in a horseshoe bank, well away from everything"),
    ("Crusher and Conveyor", (232, 296), "stone went down the belt to the siding"),
    ("Tunnel Mouth", (218, 208), "the line goes under Quarry Hill; a track trolley stands in it"),
    ("Signal Box", (470, 226), "its levers set for a train that never left"),
    ("Goods Yard", (690, 232), "wagons of tables and beer kegs for the festival"),
    ("Level Crossing", (404, 206), "gates down, two cars waiting"),
    ("Valley Caravans", (410, 100), "the holiday park, full for Landfall Day: twenty caravans, a wash block"),
    ("South Down Mast", (520, 62), "a radio mast and its hut on the bare hill"),
    ("Drovers' Barn", (660, 105), "a stone barn where the sheep road meets the line"),
    ("Sheep Wash", (770, 130), "a stone pool on the brook"),
    ("Boat Graveyard", (870, 110), "old river barges hauled out on the mud"),
    ("River Gauge", (955, 60), "a gauge hut and its footbridge"),
    ("Gorse Hill Camp", (1130, 70), "someone lived here after the Hush: a lean-to, a watch post over the road"),
    ("The Pile-up", (1000, 150), "a coach and five cars across the highway"),
    ("Roadcrew Depot", (1080, 285), "the Roadcrew's yard: grit barn, rollers, a mountain of cones"),
    ("Moor Farm", (1105, 430), "a sheep farm behind a wind belt"),
    ("Wind Row", (1140, 560), "three turbines on the moor, one down with its blades in the heather"),
    ("The Overlook Inn", (1070, 650), "a roadside motel, twelve rooms, all taken"),
    ("Survey Pit", (1160, 700), "a dig for the new bypass, trenches and a drill rig"),
    ("Moor Bunker", (1090, 810), "a civil shelter from the first decades, half buried"),
    ("Lorry Park", (1040, 870), "nine lorries, curtains drawn"),
    ("Fallen Pylon", (1095, 960), "the line came down over the road"),
    ("Noise Wall Camp", (1060, 1080), "tarps behind the highway's wall"),
    ("Toll Gantry", (1005, 1130), "the highway's last gantry, a view down the whole road"),
    ("East Wood Hide", (870, 1060), "a deer hide, a flask still on its shelf"),
    ("The Overflow", (760, 1010), "the festival's camp site: forty tents, a wash trailer, a bonfire never lit"),
    ("Reservoir", (640, 1140), "the village's covered reservoir, a hatch in the grass and a valve house"),
    ("Ropeway Top", (560, 1080), "the loggers' cable down to the river"),
    ("Charcoal Burners", (420, 1110), "three kilns in a clearing"),
    ("Split Rock", (330, 1090), "a cleft boulder with a cave under it"),
    ("Upper Ford", (232, 1010), "stepping stones and a drowned tractor"),
    ("Lost Lifter", (90, 1080), "a cargo drone hung up in the pines"),
    ("Ark Plate", (60, 960), "a piece of the ark's skin, grown into the hill"),
    ("Pilgrims' Path", (120, 720), "the walk to the Keel: way stones, a rest hut"),
    ("Keel Car Park", (330, 740), "coaches for the memorial, a ticket kiosk"),
    ("Rib Quay", (372, 838), "where the salvage barges tied up"),
    ("Founders' First Camp", (175, 930), "stone hearths where the sleepers woke"),
    ("West Toll House", (40, 610), "the old road's toll house, its barrier down"),
    ("Hop Kilns", (150, 560), "two round kilns, sacks still full"),
    ("Windmill Stump", (240, 520), "a mill without its cap, a view over the west fields"),
    ("Gallows Oak", (60, 520), "a lone tree on the parish edge, a swing in it"),
    ("Weather Station", (120, 238), "white boxes in a fence on Quarry Hill's shoulder"),
    ("Brick Pit Pond", (255, 130), "a flooded clay pit, a punt, a pump"),
    ("Hermit's Bus", (110, 90), "a bus with a stove pipe"),
    ("Old Rail Bridge", (905, 216), "the line over the river, a walkway under its deck"),
    ("Beekeeper's", (690, 330), "forty hives and a honey shed"),
    ("Culvert Den", (560, 330), "a den in the storm drain under Charter Street"),
    ("Broken Aqueduct", (770, 790), "four arches of the Mill's old water lead"),
    ("Stalled Combine", (700, 860), "stopped mid-row, its lamps still on"),
    ("Hay Loft Barn", (830, 800), "a field barn, a ladder, a good view of the bend"),
    ("Drystone Fold", (470, 380), "a round fold on the lane"),
    ("Sinkhole", (420, 560), "the Main collapsed here: a way down"),
    ("Parish Dump", (880, 420), "fridges, skips, gulls"),
]
UNDER = [   # what runs underground: (name, points, what)
    ("The Main", [(872, 566), (800, 575), (700, 610), (600, 652), (560, 650), (420, 560)],
     "the old water main, 2.4 m across, walkable: from the Works' filter hall under the river to the Founders' Hall's well and the Sinkhole"),
    ("The Buried Deck", [(196, 850), (240, 812), (286, 772)], "a deck of the ark still in the ground under the Keel"),
    ("The Tunnel", list(RAIL_TUNNEL), "the railway under Quarry Hill, with an adit up into the quarry"),
]
STREETS = [(n, k, w, [o(p) for p in pts]) for n, k, w, pts in S.STREETS]
ROADS = [
    ("Old Road West", "high", 8, [(0, 600), (100, 606), (200, 612)]), ("Old Road East", "high", 8, [(1000, 672), (1090, 640), (1200, 625)]),
    ("Charter Street South", "street", 7, [(605, 218), (606, 160), (600, 100), (560, 0)]),
    ("Keel Road", "lane", 6, [(290, 614), (300, 690), (330, 740), (300, 790)]),
    ("Quarry Lane", "lane", 5, [(350, 440), (300, 380), (240, 350)]), ("Quarry West", "track", 4, [(240, 350), (130, 430), (60, 520), (40, 610)]),
    ("South Lane", "lane", 5, [(356, 270), (404, 206), (410, 110), (520, 80), (600, 100)]),
    ("Barge Lane", "track", 4, [(600, 100), (700, 110), (800, 140), (880, 120)]), ("Bus Track", "track", 4, [(410, 110), (255, 150), (110, 95), (0, 80)]),
    ("Moor Road", "lane", 5, [(1090, 640), (1105, 520), (1100, 420), (1080, 290), (1130, 170), (1150, 0)]),
    ("Moor Track North", "track", 4, [(1080, 645), (1095, 760), (1085, 900), (1090, 1010), (1060, 1200)]),
    ("Reservoir Track", "track", 4, [(572, 900), (600, 990), (640, 1120), (660, 1200)]), ("Overflow Track", "track", 4, [(792, 884), (770, 960), (755, 1010), (640, 1100)]),
    ("Kiln Track", "track", 4, [(532, 990), (430, 1100), (330, 1090)]), ("Lifter Track", "track", 4, [(304, 894), (200, 950), (110, 1050), (0, 1120)]),
]
WOODS = [
    [(0, 1200), (0, 700), (90, 690), (170, 730), (330, 860), (390, 950), (330, 1010), (250, 1040), (150, 1200)],
    [(230, 1200), (300, 1040), (440, 960), (560, 930), (650, 980), (740, 1080), (760, 1200)],
    [(830, 1200), (820, 1060), (900, 1000), (960, 1020), (985, 1200)], [(0, 0), (200, 0), (190, 90), (90, 150), (0, 150)],
    [(700, 0), (690, 80), (800, 100), (860, 40), (850, 0)], [(1090, 1200), (1080, 1060), (1200, 960), (1200, 1200)],
    [(0, 250), (50, 270), (60, 380), (20, 480), (0, 480)], [(1060, 150), (1110, 230), (1200, 260), (1200, 130), (1140, 120)],
]
FIELDS = [(tuple(v + OFF for v in r), crop) for r, crop in S.FIELDS] + [
    ((60, 625, 200, 690), "wheat"), ((240, 640, 300, 720), "hay"), ((1020, 330, 1080, 410), "pasture"), ((1115, 300, 1190, 400), "hay"),
    ((640, 125, 740, 200), "pasture"), ((300, 60, 370, 180), "ploughed"), ((780, 230, 880, 300), "maize"), ((1100, 830, 1190, 940), "pasture"),
]
SPAWNS = [(40, 60), (270, 35), (490, 25), (710, 40), (900, 30), (1180, 185), (1175, 345), (1175, 520), (1175, 800), (1130, 1150), (900, 1165),
          (690, 1175), (400, 1172), (232, 1165), (30, 1010), (25, 750), (25, 440), (25, 270)]
EXTRACTS = [
    ("X1", "Logging Track", (532, 1110), True, "walk out past the barrier"), ("X2", "Sluice Culvert", (908, 192), False, "no backpack"),
    ("X3", "Lay-by Pickup", (1010, 830), True, "call it at the post, 30 s"), ("X4", "Old Road West", (8, 600), True, "walk out"),
    ("X5", "Pylon Lift", (905, 965), False, "throw the Substation's breaker"), ("X6", "Founders' Beacon", (580, 668), False, "light it: 60 s, loud, seen everywhere"),
    ("X7", "The Festival Special", (640, 217), False, "start the engine: it leaves after 60 s, whistle blowing"), ("X8", "Moor Road", (1150, 8), True, "walk out"),
]
NESTS = [("Hall Mast", (580, 681)), ("Crane Cab", (530, 500)), ("Silo Top", (397, 481)), ("Egg Deck", (928, 608)), ("The Last Rib", (285, 775)),
         ("Quarry Lip", (120, 385)), ("Reservoir Hill", (640, 1140)), ("Wind Row", (1140, 560))]


def spots():
    """Every named place: (name, middle)."""
    return [(h[1], h[2]) for h in HOT] + [(m[0], m[1]) for m in MID] + KEPT + [(w, p) for p, w in KEPT_SMALL] + [(n[0], n[1]) for n in NEW]


def wayside():
    """The small finds between the places (a cart, a milk stand, a drop crate): one wherever a 50 m square is over 45 m
    from anything named. The kind is picked by the ground when the area is modelled."""
    c = [p for _, p in spots()] + [o(l[0]) for l in S.lots() + S.CLOSE_LOTS]
    g = np.arange(25, SIZE, 25.0)
    x, y = (a.ravel() for a in np.meshgrid(g, g))
    ok = line_dist((x, y), RIVER) > 24
    ok &= line_dist((x, y), HIGHWAY) > 14
    d = np.min([np.hypot(x - a, y - b) for a, b in c], axis=0)
    for _, m, r in [(h[1], h[2], h[3]) for h in HOT] + MID:
        d = np.minimum(d, np.maximum(0, np.hypot(x - m[0], y - m[1]) - r))
    out = []
    while True:
        k = int(np.argmax(np.where(ok, d, -1)))
        if d[k] < 45:
            return out
        q = (float(x[k] + 7 * math.sin(k)), float(y[k] + 7 * math.cos(3 * k)))
        out.append(q)
        d = np.minimum(d, np.hypot(x - q[0], y - q[1]))
