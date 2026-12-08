"""The canyon reactor's layout: the single source of truth for the plan, the section and the tables in MAP.md.

Design frame: metres, x east, y north, z up, origin at the map's south-west corner (as Landfall Valley and the
harbour maps). Bevy = (x, z, -y).

Everything here is a proposal (MAP.md, "Status: a proposal").
"""
import math

import numpy as np

W_M, H_M = 1200.0, 1000.0  # bounds, metres

# ---------------------------------------------------------------------------------------------- the gorge
# The river's centreline below the dam, north to south, with the water's z. The gorge's walls are offsets of it.
RIVER = [
    (546, 752, 0.0), (545, 700, 0.0), (585, 645, -0.2), (640, 590, -0.4), (705, 540, -0.6), (758, 470, -0.8), (775, 400, -1.0),
    (755, 330, -1.2), (700, 278, -1.5), (620, 242, -1.8), (540, 205, -2.0), (478, 150, -2.3), (442, 80, -2.6),
    (425, 0, -3.0),
]
# Rim offsets (m from the centreline) on the west (right-hand when walking downstream) and east sides, per point.
RIM_W = [84, 80, 92, 112, 125, 130, 128, 120, 112, 108, 105, 100, 98, 98]
RIM_E = [86, 84, 96, 112, 120, 122, 118, 112, 108, 108, 106, 102, 100, 100]
# The canyon floor (gravel benches either side of the water, z about 1) and the river's half width.
FLOOR_W = [40, 40, 40, 44, 40, 70, 82, 70, 46, 48, 46, 42, 40, 40]   # wide on the inside of the bend: the Anvil's foot
FLOOR_E = [40, 40, 44, 46, 40, 36, 36, 40, 50, 46, 40, 38, 40, 40]
RIVER_HALF = 14.0

# The mid layer: ledges at z 38-46 cut into the walls (offsets from the centreline, the index range they run over).
LEDGE_W = dict(offset=64, half=13, i0=0.35, i1=3.85, z=42)   # Swallow Row and the Neck
LEDGE_E = dict(offset=70, half=11, i0=0.15, i1=6.4, z=40)    # The Shelf (the old haul road)

# The Anvil: a butte inside the bend, joined to the west ledge by the Neck.
ANVIL = dict(c=(684, 398), rx=46, ry=58, z=56)

# The reservoir (water z 55) north of the dam, and the dam's crest (an arch bowed upstream, z 60).
RESERVOIR = [(462, 728), (500, 744), (545, 750), (590, 746), (632, 730), (660, 760), (684, 810), (696, 880),
             (704, 940), (712, 1000), (410, 1000), (414, 930), (424, 860), (436, 800), (450, 756)]
# The reservoir's walls: the rim of the upper canyon (cliffs from the mesas down to the water, 30-37 m).
RESERVOIR_RIM = [(456, 700), (430, 760), (404, 830), (390, 900), (380, 1000), (744, 1000), (736, 920), (726, 850),
                 (708, 790), (676, 740), (640, 700)]
DAM_CREST = [(462, 724), (500, 740), (545, 747), (590, 743), (632, 726)]
TURBINE_HALL = (505, 673, 598, 697)       # x0, y0, x1, y1 at the dam's toe, floor z 2, roof z 20
SPILLWAY = [(478, 726), (486, 706), (494, 690)]
INTAKES = [(520, 778), (578, 784)]        # intake towers in the reservoir (roofs z 63)
CORE = dict(c=(694, 738), r=28)           # the Core Hall: a cavern in the east abutment, floor z 30, dome z 55

# Slot canyons (narrow: 2-5 m; drawn wider). z of the floor at each end.
SLOTS = {
    "Corkscrew": dict(pts=[(806, 486), (838, 470), (870, 494), (905, 484), (942, 506), (985, 496),
                           (1030, 520), (1082, 524)], z=(1, 72)),
    "Dry Fork": dict(pts=[(518, 244), (484, 262), (444, 250), (404, 276), (362, 268), (322, 300), (282, 302),
                          (240, 322), (192, 330), (150, 336)], z=(1, 66)),
    "Outfall Slot": dict(pts=[(696, 712), (688, 690), (694, 668), (676, 646), (660, 626), (646, 614)], z=(30, 2)),
}


def smooth(pts, n=12):
    """Catmull-Rom through the points (2D or with z), n samples a segment."""
    p = np.asarray(pts, float)
    p = np.vstack([p[0] * 2 - p[1], p, p[-1] * 2 - p[-2]])
    out = []
    for i in range(1, len(p) - 2):
        p0, p1, p2, p3 = p[i - 1], p[i], p[i + 1], p[i + 2]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(p[-2])
    return np.array(out)


def interp(vals, n=12):
    """Per-point values resampled like `smooth` (linear between the points)."""
    out = []
    for a, b in zip(vals[:-1], vals[1:]):
        out += list(np.linspace(a, b, n, endpoint=False))
    out.append(vals[-1])
    return np.array(out)


def normals(c):
    d = np.gradient(c[:, :2], axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    # walking downstream (south), the right-hand normal points west
    return np.stack([-d[:, 1], d[:, 0]], axis=1)  # left-hand (east)


C = smooth([(x, y) for x, y, _ in RIVER])
N_E = normals(C)


def side(offsets, east):
    o = interp(offsets)
    return C + (N_E if east else -N_E) * o[:, None]


def band(offsets_w, offsets_e):
    return np.vstack([side(offsets_w, False), side(offsets_e, True)[::-1]])


def ledge(spec, east):
    n = len(C)
    seg = len(RIVER) - 1
    i0, i1 = int(spec["i0"] / seg * (n - 1)), int(spec["i1"] / seg * (n - 1))
    c = C[i0:i1 + 1]
    nn = (N_E if east else -N_E)[i0:i1 + 1]
    mid = c + nn * spec["offset"]
    return mid, np.vstack([c + nn * (spec["offset"] - spec["half"]), (c + nn * (spec["offset"] + spec["half"]))[::-1]])


def ellipse(c, rx, ry, n=48):
    t = np.linspace(0, 2 * math.pi, n, endpoint=False)
    return np.stack([c[0] + rx * np.cos(t), c[1] + ry * np.sin(t)], axis=1)


GORGE = band(RIM_W, RIM_E)
FLOOR = band(FLOOR_W, FLOOR_E)
WATER = band([RIVER_HALF] * len(RIVER), [RIVER_HALF] * len(RIVER))
LEDGE_W_MID, LEDGE_W_POLY = ledge(LEDGE_W, False)
LEDGE_E_MID, LEDGE_E_POLY = ledge(LEDGE_E, True)
ANVIL_POLY = ellipse(ANVIL["c"], ANVIL["rx"], ANVIL["ry"])

# ---------------------------------------------------------------------------------------------- the Neck
NECK = [(632, 512), (668, 492), (690, 452), (668, 446), (648, 480), (622, 498)]

# ---------------------------------------------------------------------------------------------- places (nodes)
# id: (name, x, y, z). Points used for routes, travel times, labels and sightlines.
NODES = {
    # the hot zone
    "crestW": ("Crest West", 468, 730, 60), "crestM": ("Dam Crest", 545, 748, 60), "crestE": ("Crest East", 628, 730, 60),
    "intake": ("Intake Towers", 578, 784, 63), "core": ("Core Hall", 694, 738, 30), "portal": ("Core Portal", 642, 688, 38),
    "turb": ("Turbine Hall", 552, 686, 2), "strand": ("The Strand (west end of the Ford)", 596, 626, 1),
    "outfall": ("Outfall foot", 650, 622, 2),
    # west
    "overlook": ("Overlook", 446, 706, 60), "uplink": ("Uplink Station", 280, 690, 86),
    "wrim": ("West Rim (Chimney top)", 468, 598, 86), "swallowN": ("Swallow Row N", 500, 652, 42),
    "swallowS": ("Swallow Row S", 572, 566, 42), "tramW": ("Tram West", 606, 540, 44), "neck": ("The Neck", 652, 488, 40),
    "anvil": ("Anvil Lookout", 684, 404, 56), "anvilfoot": ("Anvil foot", 728, 420, 1), "bonebar": ("Bone Bar", 640, 300, 1),
    "mirror": ("Mirror Field", 190, 520, 86), "boathouse": ("Boathouse", 400, 905, 55),
    "drymouth": ("Dry Fork mouth", 518, 244, 1), "dryhead": ("Dry Fork head", 150, 336, 66),
    "gapN": ("Fork Gap (north lip)", 300, 318, 78), "gapS": ("Fork Gap (south lip)", 300, 288, 78),
    "ranch": ("Windmill Ranch", 230, 150, 78), "sadlip": ("Saddleback lip", 452, 232, 78),
    "adit": ("Drain Adit", 536, 272, 2), "mouthW": ("Canyon Mouth (west bank)", 402, 20, 0),
    # east
    "sigedge": ("Signal Edge", 735, 706, 92), "comms": ("Comms Array", 880, 800, 92), "staff": ("Staff Village", 1010, 680, 92),
    "tramE": ("Tram East", 773, 572, 40), "slotbridge": ("Slot Bridge", 822, 492, 40), "haul": ("Haul Camp", 842, 442, 40),
    "liftshelf": ("Cliff Lift (Shelf stop)", 848, 402, 40), "liftfoot": ("Cliff Lift (foot)", 812, 402, 1),
    "terminal": ("Overland Terminal", 836, 346, 40), "corkmouth": ("Corkscrew mouth", 806, 486, 1),
    "corklow": ("Corkscrew under the bridge", 824, 484, 9), "corkmid": ("Corkscrew bowl", 942, 506, 38),
    "corkhead": ("Corkscrew head", 1082, 524, 72), "tower": ("Tram Tower", 930, 330, 82),
    "ranger": ("Ranger Post", 1090, 390, 82), "hoodoo": ("Hoodoo Garden", 1010, 180, 82), "spire": ("The Spire", 1060, 150, 97),
    "swingS": ("Swing Bridge (east end)", 690, 228, 1), "eastfloorS": ("East bank south", 520, 120, 0),
    "quarry": ("South Rim Quarry", 700, 100, 72), "talusfoot": ("Talus foot", 776, 290, 1),
    # spawns
    "S1": ("S1 Reservoir West Shore", 250, 965, 64), "S2": ("S2 West Mesa", 14, 610, 86), "S3": ("S3 Saddleback", 14, 150, 78),
    "S7": ("S7 Canyon Mouth", 404, 12, 0), "S8": ("S8 Reservoir East Shore", 860, 988, 90), "S4": ("S4 Signal Mesa", 1186, 780, 92),
    "S5": ("S5 East Badlands", 1186, 430, 82), "S6": ("S6 South Rim", 900, 12, 74),
}

# ---------------------------------------------------------------------------------------------- routes (edges)
# (a, b, kind, note). kind: walk (roads, paths, stairs; costed by length and climb), zip, tram, jet, slide (scree
# chute: fast down, slow up), vent (open only between vents: the Ford, the Outfall Slot).
EDGES = [
    # the hot zone
    ("crestW", "crestM", "walk", ""), ("crestM", "crestE", "walk", ""), ("crestM", "intake", "walk", "catwalk"),
    ("crestE", "core", "walk", "crest tunnel, ramps down"), ("portal", "core", "walk", "the main gate"),
    ("core", "turb", "walk", "the Riser stair shaft"), ("turb", "strand", "walk", "tailrace yard"),
    ("core", "outfall", "vent", "Outfall Slot"), ("turb", "outfall", "walk", "tailrace bridge"),
    ("intake", "core", "ventdry", "intake tunnel: dry only for 90 s after a vent"),
    # west
    ("crestW", "overlook", "walk", ""), ("overlook", "uplink", "walk", "Mesa Road switchbacks"),
    ("overlook", "swallowN", "walk", "Abutment Stair"), ("swallowN", "swallowS", "walk", "Swallow Row"),
    ("swallowS", "tramW", "walk", ""), ("tramW", "neck", "walk", ""), ("neck", "anvil", "walk", "the Steps"),
    ("wrim", "swallowN", "walk", "the Chimney (stair tower)"), ("wrim", "uplink", "walk", ""),
    ("wrim", "mirror", "walk", ""), ("mirror", "uplink", "walk", ""), ("uplink", "boathouse", "walk", "shore path"),
    ("boathouse", "crestW", "walk", "shore path"), ("tramW", "strand", "walk", "Ferry Steps"),
    ("neck", "anvilfoot", "slide", "Red Chute"), ("anvilfoot", "bonebar", "walk", ""), ("anvilfoot", "strand", "walk", ""),
    ("bonebar", "adit", "walk", ""), ("adit", "drymouth", "walk", ""), ("drymouth", "dryhead", "walk", "Dry Fork slot"),
    ("dryhead", "gapN", "walk", ""), ("dryhead", "mirror", "walk", ""), ("gapN", "mirror", "walk", ""),
    ("dryhead", "gapS", "walk", ""), ("gapS", "ranch", "walk", ""), ("ranch", "sadlip", "walk", ""),
    ("gapN", "gapS", "jet", "J1 Fork Gap"), ("drymouth", "mouthW", "walk", "west bank"),
    ("sadlip", "mouthW", "walk", "Ranch Trail (switchbacks)"),
    ("bonebar", "swingS", "walk", "Swing Bridge"), ("strand", "outfall", "ford", "the Ford (shut while the river is high)"),
    # east
    ("crestE", "sigedge", "walk", "Crest Stair"), ("sigedge", "comms", "walk", ""), ("comms", "staff", "walk", ""),
    ("portal", "tramE", "walk", "the Shelf"), ("tramE", "slotbridge", "walk", "the Shelf"),
    ("slotbridge", "haul", "walk", "the Shelf"), ("haul", "liftshelf", "walk", "the Shelf"),
    ("liftshelf", "terminal", "walk", "the Shelf"), ("slotbridge", "corklow", "walk", "Bridge Ladder"),
    ("corkmouth", "corklow", "walk", "Corkscrew"), ("corklow", "corkmid", "walk", "Corkscrew"),
    ("corkmid", "corkhead", "walk", "Corkscrew"), ("corkhead", "staff", "walk", ""), ("corkhead", "ranger", "walk", ""),
    ("corkhead", "comms", "walk", ""), ("terminal", "tower", "walk", "Tram Stair"), ("tower", "ranger", "walk", ""),
    ("tower", "hoodoo", "walk", ""), ("hoodoo", "spire", "jet", "J3 hoodoo steps"), ("hoodoo", "quarry", "walk", ""),
    ("liftfoot", "corkmouth", "walk", "east bank"), ("liftfoot", "talusfoot", "walk", "east bank"),
    ("terminal", "talusfoot", "slide", "Talus Run"), ("talusfoot", "swingS", "walk", "east bank"),
    ("swingS", "eastfloorS", "walk", "east bank"), ("eastfloorS", "quarry", "walk", "Quarry Ramp"),
    ("corkmouth", "outfall", "walk", "east bank"), ("liftfoot", "liftshelf", "walk", "lift maintenance ladder"),
    ("staff", "ranger", "walk", ""), ("comms", "corkmid", "jet", "J2 Corkscrew Bowl hoodoo"),
    # crossings and fast lines
    ("tramW", "tramE", "tram", "Gorge Tram"), ("wrim", "swallowS", "zip", "Z1"), ("anvil", "haul", "zip", "Z2"),
    ("sigedge", "crestM", "zip", "Z3"), ("overlook", "strand", "zip", "Z4"), ("sadlip", "bonebar", "zip", "Z5"),
    # spawns to the world
    ("S1", "boathouse", "walk", ""), ("S1", "uplink", "walk", ""), ("S2", "mirror", "walk", ""), ("S2", "uplink", "walk", ""),
    ("S3", "ranch", "walk", ""), ("S7", "mouthW", "walk", ""), ("S8", "comms", "walk", ""), ("S8", "sigedge", "walk", ""),
    ("S4", "comms", "walk", ""), ("S4", "staff", "walk", ""), ("S5", "ranger", "walk", ""), ("S5", "corkhead", "walk", ""),
    ("S6", "quarry", "walk", ""), ("S6", "hoodoo", "walk", ""),
]

ZIPLINES = {  # id: (from node, to node, note)
    "Z1": ("wrim", "swallowS", "West Rim to Swallow Row: the fast way down from the Uplink side"),
    "Z2": ("anvil", "haul", "Anvil Lookout to Haul Camp: a gorge crossing at mid height"),
    "Z3": ("sigedge", "crestM", "Signal Edge to the Dam Crest: straight into the hot zone"),
    "Z4": ("overlook", "strand", "Overlook to the Strand: from the abutment to the canyon floor"),
    "Z5": ("sadlip", "bonebar", "Saddleback to Bone Bar: the south's way down"),
}
JETS = {  # id: (where, gap m, rise m, note)
    "J1": ((300, 303), 11.0, 0.0, "Fork Gap: Dry Fork's slot is 11 m wide at its lips (both z 78)"),
    "J2": ((985, 502), 9.0, 0.0, "Corkscrew Bowl: lip, a hoodoo in the bowl, lip; two hops of 9 m at z 84"),
    "J3": ((1035, 165), 7.0, 3.0, "Hoodoo steps: 82 > 85 > 88 > 91 > 94 > 97 (the Spire), gaps 4-7 m"),
    "J4": ((560, 766), 8.0, 3.0, "Crest to the intake towers' roofs (z 63) over the water (a catwalk also)"),
}
SLIDES = {  # id: (top (x, y, z), foot (x, y, z), note)
    "SL1": ((650, 505, 40), (704, 478, 1), "Red Chute: the Neck to the Anvil's foot, 33 deg scree"),
    "SL2": ((836, 330, 40), (776, 290, 1), "Talus Run: the Shelf's south end to the east bank, 28 deg"),
}
TRAMS = {
    "gorge": dict(a=(606, 540, 44), b=(773, 572, 40), speed=6.0, dwell=28.0),
    "overland": dict(a=(836, 346, 40), tower=(930, 330, 90), out=(1200, 300, 110), speed=6.0),
}
LIFT = dict(foot=(812, 402, 1), shelf=(848, 402, 40), head=(888, 402, 82), speed=2.5)
PYLONS = [(470, 718), (430, 712), (385, 704), (335, 696), (300, 692)]

EXTRACTS = {
    "X1": ("Uplink Station", "uplink", "conditional: power restored at the Core Hall; one party per beam, 45 s recharge", "everyone"),
    "X2": ("Cliff Lift", "liftfoot", "always: call the lift, ride up to the Lift Head pad (a slow, exposed ride)", "west spawns"),
    "X3": ("Overland Tram", "terminal", "timed: the cabin calls at 12:00, 22:00 and 32:00, waits 60 s, then leaves", "everyone"),
    "X4": ("Drain Adit", "adit", "always, except while the river is high (each vent, about 2 min)", "east spawns"),
}
SPAWN_SIDE = {"S1": "W", "S2": "W", "S3": "W", "S7": "W", "S8": "E", "S4": "E", "S5": "E", "S6": "E"}
SIDE_EXTRACTS = {"W": ["X1", "X2", "X3"], "E": ["X1", "X3", "X4"]}

# Sightlines to check: (id, from (x, y, z), to (x, y, z), what it is)
SIGHTLINES = [
    ("V1", (735, 706, 93.6), (545, 748, 61.6), "Signal Edge > Dam Crest"),
    ("V2", (468, 640, 87.6), (545, 748, 61.6), "West Rim > Dam Crest"),
    ("V3", (735, 706, 93.6), (280, 690, 87.6), "Signal Edge > Uplink pad (the berm must break it)"),
    ("V4", (540, 600, 43.6), (773, 572, 41.6), "Swallow Row > Tram East (the Sentinels break it)"),
    ("V5", (684, 404, 57.6), (773, 572, 41.6), "Anvil Lookout > Tram East"),
    ("V6", (684, 404, 57.6), (665, 262, 9.6), "Anvil Lookout > Swing Bridge"),
    ("V7", (1060, 150, 98.6), (836, 346, 41.6), "The Spire > Overland Terminal"),
    ("V8", (552, 686, 3.6), (758, 470, 2.6), "Turbine yard > the bend, along the floor (broken by the Sentinels)"),
    ("V9", (684, 404, 57.6), (848, 402, 41.6), "Anvil Lookout > Cliff Lift cage (Shelf stop)"),
    ("V10", (230, 150, 79.6), (300, 690, 87.6), "Windmill Ranch > Uplink"),
]
