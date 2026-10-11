"""The fill plan's geometry: zones, the recommended pieces per zone and the two estate variants round the Showhome.

Design metres (x east, y north), the extraction map's frame. Read by `analyse.py --after` (what the pieces do to
cover and route exposure) and `markup.py` (the images). Nothing here is built: phase B turns the chosen pieces into
builder code. `python proposals.py` checks every footprint against the sites other agents own, the river, the
highway corridor, Showhome v3 and the existing hedgerows, and prints the conflicts.
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def circle_poly(cx, cy, r, n=28):
    return [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n)) for k in range(n)]


def obox(cx, cy, lx, ly, yaw_deg):
    a = math.radians(yaw_deg)
    c, s = math.cos(a), math.sin(a)
    return [(cx + c * dx - s * dy, cy + s * dx + c * dy)
            for dx, dy in ((-lx / 2, -ly / 2), (lx / 2, -ly / 2), (lx / 2, ly / 2), (-lx / 2, ly / 2))]


# Sites owned by other agents (their footprints stay untouched). Rects from the layout and the site plans.
OWNED = [
    dict(name="Water treatment plant (done)", poly=None, poi="PLANT"),
    dict(name="Container park (phase B built)", poly=rect(797, 586, 920, 680)),
    dict(name="Self-storage (phase B starting)", poly=rect(1077, 762, 1217, 890)),
    dict(name="Showhome v3 core", poly=rect(330, 620, 410, 671)),
    dict(name="Showhome v3 public street", poly=rect(290, 671, 450, 685)),
    dict(name="Showhome v3 extension (worksite)", poly=rect(310, 685, 483, 908)),
]

# ------------------------------------------------------------------ the fill zones
# kind: "poi" (a small new place with loot), "cover" (mid-field cover only), "coord" (owned by another agent)
# Each piece: (type, geometry, label). Types: bldg (solid, cover + content), low (crouch cover), vehicle, tree
# (points), hedge / ditch / sandbags (lines), soft (sight-only cover: polytunnels, orchard canopy), fence (lines).
ZONES = [
    dict(
        n=1, key="bridgehead", name="Bridgehead East", colour="#e4572e",
        poly=[(690, 548), (796, 548), (796, 700), (742, 712), (700, 690)],
        pick="Bridge checkpoint + apiary orchard", kind="poi", loot="L1-L2",
        why="The busiest crossing (C2) and the map's worst cover gap (46 m from cover at 692, 596). Every "
            "Showhome <-> container park / plant rotation runs here.",
        pieces=[
            ("low", [(707, 557), (707, 562)], "barrier chicane"), ("low", [(716, 567), (716, 572)], ""),
            ("low", [(744, 557), (744, 562)], ""),
            ("vehicle", obox(727, 560.5, 5.3, 2.4, 0), "pickup"), ("vehicle", obox(736, 569, 4.8, 3.7, 0), "panel van"),
            ("vehicle", obox(752, 560, 4.4, 2.3, 8), "burnt SUV"), ("vehicle", obox(764, 570.5, 4.4, 2.3, -6), "sedan"),
            ("bldg", obox(700, 576, 3.4, 2.4, 0), "checkpoint hut"),
            ("bldg", obox(758, 578.5, 3.0, 2.2, 0), "triage tent"),
            ("sandbags", [(696, 580), (696, 572)], "sandbags"), ("sandbags", [(770, 554), (782, 554)], ""),
        ],                                                                # the orchard is added below
        alt="Crashed evacuation convoy across the bridge mouth (heavier, blocks C2 more).",
    ),
    dict(
        n=2, key="linefarm", name="Pylon Field", colour="#f2a541",
        poly=[(905, 398), (1075, 398), (1100, 452), (1085, 560), (905, 552)],
        pick="Line Farm: ruined barn, silage clamp, feed silos", kind="poi", loot="L1-L2",
        why="Plant <-> substation, plant <-> X4 and gas <-> substation all cross it: 3.7 ha far from cover or "
            "content, 113-193 m exposed per run.",
        pieces=[
            ("bldg", rect(1008, 406, 1034, 424), "ruined barn (the field barn: steel frame, half roof)"),
            ("low", [(1042, 404), (1042, 430)], "silage clamp walls 2.4 m"), ("low", [(1051, 404), (1051, 430)], ""),
            ("low", [(1060, 404), (1060, 430)], ""), ("low", [(1069, 404), (1069, 430)], ""),
            ("bldg", circle_poly(1000, 432, 2.4, 12), "feed silos"), ("bldg", circle_poly(1006, 434, 2.4, 12), ""),
            ("low", rect(1040, 436, 1052, 443), "muck heap"),
            ("vehicle", obox(1022, 432, 5.3, 2.4, 0), "pickup"),
            ("low", rect(1014, 440, 1030, 452), "yard: machinery, tyres, drums"),
            ("ditch", [(905, 472), (960, 466), (1000, 470)], "ditch"),
            ("hedge", [(1030, 460), (1056, 496)], "hedge-bank"),
            ("ditch", [(920, 520), (975, 505), (1030, 512)], "ditch"),
        ],
        alt="Cable depot of the power company (pole stacks, cable drums, a transformer kiosk).",
    ),
    dict(
        n=3, key="dikefarm", name="South Fields", colour="#e9c46a",
        poly=[(300, 30), (500, 30), (500, 160), (300, 160)],
        pick="Dike Farm: farmhouse, barn, yard, small orchard, pond", kind="poi", loot="L1-L2",
        why="The emptiest part of the map (4.9 ha, 47 m from cover at 347, 89). S2 Dike West is 60 s from its "
            "first loot; S2 -> farm runs 117 m exposed.",
        pieces=[
            ("bldg", rect(352, 70, 380, 80), "farmhouse (brick, closed upstairs)"),
            ("bldg", rect(386, 86, 412, 102), "timber barn"),
            ("low", [(350, 84), (350, 108), (384, 108)], "yard wall"),
            ("low", rect(362, 88, 372, 96), "muck pad"),
            ("bldg", circle_poly(395, 78, 3.0, 12), "feed silo"),
            ("vehicle", obox(368, 101, 5.3, 2.4, 90), "old pickup"),
            ("soft", rect(418, 60, 448, 100), "orchard (12 apple trees)"),
            ("low", circle_poly(336, 100, 6, 16), "pond + willows"),
            ("ditch", [(330, 125), (380, 140), (440, 150), (500, 140)], "pollard-willow ditch"),
            ("hedge", [(452, 50), (452, 110)], "hedge-bank"),
        ],
        alt="A hamlet of three farm cottages on the dike track (needs the farm's brick kit first).",
    ),
    dict(
        n=4, key="camp", name="Embankment Field", colour="#9b5de5",
        poly=[(930, 600), (1030, 600), (1000, 700), (950, 700)],
        pick="Embankment camp: squatters in the lee of the highway", kind="poi", loot="L1-L2 (+1 tarped stash L2)",
        why="Between the container park, U1 and the storage road: S4 -> container park and container park -> gas "
            "cross it; the cattle shelter is its only structure.",
        pieces=[
            ("bldg", rect(968, 640, 984, 648), "longhouse (cattle shelter + tarps)"),
            ("bldg", obox(998, 650, 3.0, 2.2, 20), "tents"), ("bldg", obox(1002, 638, 3.0, 2.2, -10), ""),
            ("bldg", obox(992, 626, 3.2, 2.8, 0), "lean-to"),
            ("bldg", obox(982, 662, 2.4, 2.4, 0), "scrap watchtower 5.6 m"),
            ("low", [(970, 622), (986, 618)], "car-door barricade"), ("low", [(992, 670), (1002, 662)], "pallet wall"),
            ("vehicle", obox(1008, 626, 4.4, 2.3, 30), "car on blocks"),
        ],
        alt="Ruined cattle barn (the shelter grows into a roofless barn with pens).",
    ),
    dict(
        n=5, key="market", name="West Fields", colour="#43aa8b",
        poly=[(132, 625), (228, 625), (228, 712), (132, 712)],
        pick="Market garden: polytunnels, glasshouse, packing shed", kind="poi", loot="L1",
        why="S1 West Fields is 57 s from its first loot and S1 -> worksite runs 79 m exposed; the fallow field "
            "has only hay and a field barn.",
        pieces=[
            ("soft", rect(165, 636, 172, 670), "polytunnels (torn film: sight cover only)"),
            ("soft", rect(176, 636, 183, 670), ""), ("soft", rect(187, 636, 194, 670), ""),
            ("soft", rect(198, 636, 205, 670), ""),
            ("bldg", rect(140, 690, 160, 700), "packing shed (the field barn)"),
            ("bldg", rect(212, 650, 218, 656), "glasshouse"),
            ("low", rect(140, 640, 158, 676), "raised beds, water tanks"),
            ("vehicle", obox(170, 683, 6.5, 2.4, 8), "caravan"),
            ("vehicle", obox(186, 684, 5.3, 2.4, -6), "pickup"),
        ],
        alt="A hunter's stand line along the West Woods edge (three high seats, feeders, a stash).",
    ),
    dict(
        n=6, key="junction", name="SE Strip", colour="#2a9d8f",
        poly=[(800, 24), (1010, 24), (1010, 140), (800, 140)],
        pick="Line Junction: switching station under the power line + dike sandbag line", kind="poi", loot="L2",
        why="Substation -> sluice runs 81 m in the open along the dike (the longest exposed run); S6 -> plant "
            "68 m. The wheat field has one hedge.",
        pieces=[
            ("fence", rect(890, 96, 928, 126), "palisade compound"),
            ("bldg", rect(896, 102, 900, 106), "transformers"), ("bldg", rect(904, 102, 908, 106), ""),
            ("bldg", rect(912, 102, 916, 106), ""),
            ("low", [(895, 114), (921, 114)], "isolator gantry"),
            ("bldg", rect(918, 116, 922, 120), "control kiosk (L2)"),
            ("sandbags", [(800, 36), (840, 35)], "sandbag line on the dike foot"), ("sandbags", [(860, 34), (900, 33)], ""),
            ("sandbags", [(925, 31), (965, 29)], ""), ("sandbags", [(985, 27), (1010, 26)], ""),
            ("vehicle", obox(948, 38, 10.5, 2.7, -3), "stalled flood lorry"),
        ],
        alt="A crashed convoy on the dike track (four vehicles and barricades).",
    ),
    dict(
        n=7, key="logging", name="Riverside Woods track", colour="#8d6a4f",
        poly=circle_poly(738, 942, 34, 20),
        pick="Logging camp in a new clearing on the Forest Track", kind="poi", loot="L1-L2",
        why="S8 Riverside North is 78 s from its first loot (the container park), the longest of all spawns; "
            "C1 <-> O1 (X1, X5 runs) has nothing on it.",
        pieces=[
            ("bldg", rect(745, 950, 751, 956), "forester's cabin"),
            ("low", rect(712, 932, 724, 935), "log stacks"), ("low", rect(728, 932, 740, 935), ""),
            ("low", rect(756, 932, 768, 935), ""),
            ("bldg", rect(722, 958, 725, 961), "high seat"),
            ("vehicle", obox(736, 946, 5.3, 2.4, 80), "pickup"),
            ("bldg", rect(756, 944, 762, 947), "site cabin"),
        ],
        alt="A hunters' lodge (cabin, kennel, two high seats).",
    ),
    dict(
        n=8, key="chapel", name="Chapel crossroads", colour="#277da1",
        poly=[(170, 482), (330, 506), (330, 548), (170, 528)],
        pick="Lay-by, bus stop and stalled cars at the estate junction", kind="cover", loot="L1 (car boots)",
        why="S7 and the farm cross the Old Road here to reach Showhome; with option B it is the estate's entrance.",
        pieces=[
            ("bldg", obox(232, 498, 4.3, 2.0, 8), "bus stop"), ("low", [(212, 496), (246, 501)], "lay-by kerb"),
            ("vehicle", obox(300, 514, 4.4, 2.3, 10), "stalled car"), ("vehicle", obox(312, 517, 4.8, 3.7, 10), "van"),
            ("low", rect(262, 505, 266, 508), "farm stall"),
        ],
        alt="Only hedges and a ditch along the farm lane.",
    ),
    dict(
        n=9, key="flanks", name="Worksite flanks", colour="#bc6c25",
        poly=[(244, 688), (308, 688), (308, 812), (244, 812)],
        poly2=[(486, 703), (530, 703), (530, 900), (486, 900)],
        pick="Contractor's yard (west) and spoil heaps + haul road (east)", kind="coord", loot="L1-L2",
        why="Two bare dirt pads beside the extension (0.8 ha and 0.9 ha), inside the flat Showhome zone. "
            "They belong with the worksite: a note for its owner, not built by this plan.",
        pieces=[
            ("bldg", rect(256, 700, 262, 703), "site cabins"), ("bldg", rect(256, 706, 262, 709), ""),
            ("vehicle", obox(285, 720, 5.6, 2.5, 90), "excavator"), ("vehicle", obox(285, 735, 5.5, 2.3, 90), "telehandler"),
            ("low", circle_poly(500, 760, 8, 16), "spoil heap"), ("low", circle_poly(512, 820, 7, 16), ""),
        ],
        alt="Leave them as the worksite's open ground.",
    ),
]

# orchard of zone 1: between the L2 line (container deck -> Road Bridge) and the ditch/hedge 26, 9 m grid
def _orchard():
    pts = []
    for i in range(7):
        for j in range(6):
            x, y = 706 + 9 * i, 600 + 9 * j
            l2 = 569 + (x - 675) * (89.0 / 141.0)            # L2 at x
            ditch = 640 + (x - 700) * (100.0 / 180.0)         # the ditch (700, 640) -> (880, 740)
            if l2 + 10 < y < ditch - 5:
                pts.append((x, y))
    return pts


# ------------------------------------------------------------------ the mid-field cover pass
# Small pieces aimed at the exposed runs that remain once the zone picks are in (analyse.py prints them): each
# names the routes it breaks. Catalog props unless noted.
MIDFIELD = [
    ("M1", "hedge", [(498, 621), (517, 612), (557, 598), (588, 578)], "hedge along the new footpath",
     "Showhome <-> container park / plant / X1: 56 m"),
    ("M2", "ditch", [(766, 128), (765, 92), (764, 56)], "pollard-willow ditch on the plant's outfall to the dike",
     "plant -> X3 / sluice: 44 m"),
    ("M3", "low", rect(78, 724, 102, 728), "row of round-bale stacks on the S1 path", "S1 -> worksite: 42 m"),
    ("M4", "vehicle", obox(203, 724, 6.0, 2.5, 30), "tractor and bale trailer", "S1 -> worksite: 36 m"),
    ("M5", "hedge", [(836, 798), (858, 772), (878, 744)], "hedge-bank from the Riverside Woods corner",
     "S8 / S4 -> container park: 40-46 m"),
    ("M6", "ditch", [(990, 358), (1015, 336), (1040, 318)], "ditch along the substation track", "plant -> substation / X4: 32 m"),
    ("M7", "hedge", [(926, 172), (950, 150), (976, 128)], "hedge-bank from the pylon woods to Line Junction",
     "S6 -> plant, substation -> sluice: 42-64 m"),
    ("M8", "vehicle", obox(1270, 206, 4.8, 3.7, 40), "stalled maintenance van + cable drums", "the X4 approach: 36-40 m"),
    ("M9", "vehicle", obox(1041, 557, 10.5, 2.7, 12), "abandoned removal lorry on the Old Road", "container park -> gas: 26 m"),
    ("M10", "low", rect(950, 680, 960, 688), "wrecked car and junk pile", "container park -> storage: 30 m"),
    ("M11", "low", rect(146, 36, 160, 42), "flood debris and sandbags at the dike foot", "the X6 approach: 36-38 m"),
    ("M12", "low", rect(1160, 276, 1172, 282), "bale stack", "gas -> substation: 42 m"),
    ("M13", "ditch", [(1180, 746), (1210, 744), (1240, 742)], "ditch with a field gate", "S5 -> storage: 40 m"),
]

ZONES[0]["pieces"] += [("tree", p, "apple orchard" if k == 0 else "") for k, p in enumerate(_orchard())]
ZONES[0]["pieces"] += [("low", rect(756, 640, 766, 644), "beehives")]
ZONES[2]["pieces"] += [("tree", (x, y), "") for x in (422, 431, 440) for y in (64, 73, 82, 91)]

# ------------------------------------------------------------------ the Showhome surroundings
# Roads: polylines with a width; houses: (id, footprint poly, facing deg, state); facing = the front door's
# direction (0 = east, 90 = north). REMOVE is what goes in every variant.
REMOVE = dict(
    roads=[
        ("SH_LINK_W", [(289.9, 677.0), (266.0, 677.0), (254.0, 668.0), (252.0, 640.0), (252.0, 612.0)]),
        ("SH_LINK_E", [(450.1, 677.0), (476.0, 677.0), (489.0, 664.0), (490.0, 630.0), (482.0, 612.0), (472.0, 610.0)]),
        ("FRONT_ST (west)", [(252.0, 612.0), (340.0, 612.0), (428.0, 612.0), (472.0, 610.0)]),
        ("CENTRAL_ST stub", [(370.0, 612.0), (370.0, 620.0)]),
        ("SITE_TRACK_W", [(252.0, 612.0), (254.0, 642.0), (258.0, 682.0)]),
        ("BACK_RD stubs", [(258.0, 688.0), (310.0, 688.0)]),
        ("BACK_RD stubs", [(483.0, 688.0), (498.0, 688.0)]),
        ("FD_VERGE", [(470.0, 552.0), (484.0, 567.0), (497.0, 582.0), (500.0, 591.0), (494.0, 599.0), (476.0, 608.0)]),
    ],
    pads=[rect(290, 600, 330, 671), rect(410, 600, 450, 671), rect(330, 600, 410, 620)],
)
FRONT_ST_EAST = [(472.0, 610.0), (516.0, 604.0), (557.0, 589.0), (594.0, 565.0)]

# The user rejected cul-de-sac options A, B and C (DIRECTION_LOG 25): the area should continue the estate that is
# already there, with much less road, and every new home is closed for now (facades only). Two variants follow.
#
# The existing pattern (measured from Showhome v3's GLBs): the extension's homes are detached, 12.8 m wide and 12.5 m
# deep, on 26 m plots that front the public street behind 7 m front gardens, with back gardens of about 28 m and
# hedges between the plots; the core is four homes round a private drive that opens onto the same street.
HOME_W, HOME_D, PITCH, FRONT = 12.8, 12.5, 26.0, 7.0


def home(cx, front, facing):
    """A detached v3 home: cx = centre along the street, front = the front facade line, facing = 'N', 'S', 'W'."""
    if facing == "N":
        return rect(cx - HOME_W / 2, front - HOME_D, cx + HOME_W / 2, front)
    if facing == "S":
        return rect(cx - HOME_W / 2, front, cx + HOME_W / 2, front + HOME_D)
    if facing == "W":
        return rect(front, cx - HOME_W / 2, front + HOME_D, cx + HOME_W / 2)
    raise ValueError(facing)


FACING_DEG = dict(N=90, S=270, W=180)
# both variants: one home on each pad beside the core, facing the extension's homes across the street
PAD_W = ("P1", home(310, 664.0, "N"), 90, "closed")
PAD_E = ("P2", home(430, 664.0, "N"), 90, "closed")
PAD_GARDENS = [rect(297, 664, 323, 671), rect(297, 625, 323, 651.5), rect(417, 664, 443, 671), rect(417, 625, 443, 651.5)]
PAD_HEDGES = [[(297, 625), (323, 625)], [(297, 625), (297, 671)], [(323, 625), (323, 671)],
              [(417, 625), (443, 625)], [(417, 625), (417, 671)], [(443, 625), (443, 671)]]
PAD_CARS = [obox(318, 667, 4.4, 2.3, 90), obox(438, 667, 4.4, 2.3, 90)]

# the one link of each variant
LINK_W = [(290, 677), (268, 676), (256, 664), (252, 645), (251, 600), (251, 555), (251, 516)]
LINK_E = [(450, 677), (466, 677), (482, 670), (492, 655), (496, 630), (500, 605), (506, 580), (510, 554)]
PATH_E = [(450, 677), (476, 677), (490, 650), (498, 620), (516, 604), (557, 589), (594, 565)]
PATH_W = [(290, 677), (268, 676), (256, 664), (252, 645), (251, 600), (251, 555), (251, 516)]

ROW_S = [home(318 + PITCH * k, 588.0, "S") for k in range(5)]      # x 311.6..428.4, centred on the core's x 370

VARIANTS = dict(
    V1=dict(
        name="V1  The estate grows west: homes along a link from the street's west end to the chapel crossroads",
        short="V1: grows west along the link",
        remove_extra=[("SITE_RD_W (rebuilt as the link)", [(252.0, 612.0), (251.0, 560.0), (251.0, 516.0)]),
                      ("FRONT_ST east (a footpath now)", FRONT_ST_EAST)],
        roads=[dict(name="the link (the old West Gate road)", w=8.0, kerb=True, pts=LINK_W)],
        bulb=None,
        paths=[dict(name="footpath to Bridgehead West", w=2.5, pts=PATH_E)],
        houses=[PAD_W, PAD_E,
                ("W1", home(637, 265.0, "W"), 180, "closed"), ("W2", home(611, 265.0, "W"), 180, "closed"),
                ("W3", home(585, 265.0, "W"), 180, "closed"),
                ("W4", home(271, 690.0, "S"), 270, "closed")],
        extras=[],
        gardens=PAD_GARDENS + [rect(258, 624, 265, 650), rect(277.5, 624, 296, 650), rect(258, 598, 265, 624),
                               rect(277.5, 598, 329, 624), rect(258, 576, 265, 598), rect(277.5, 576, 329, 598),
                               rect(258, 683, 284, 690), rect(258, 702.5, 284, 728)],
        hedges=PAD_HEDGES + [[(277.5, 624), (296, 624)], [(296, 576), (296, 650)], [(277.5, 598), (329, 598)],
                             [(277.5, 576), (329, 576)], [(258, 728), (284, 728)], [(284, 683), (284, 728)]],
        fences=[[(258, 624), (265, 624)], [(258, 598), (265, 598)]],
        cars=PAD_CARS + [obox(261, 645, 4.4, 2.3, 0), obox(261, 619, 4.4, 2.3, 0), obox(276, 686, 4.4, 2.3, 0),
                         obox(247, 628, 2.5, 5.9, 0)],
        furniture=[(257, 600), (257, 640), (258, 670), (290, 684), (450, 684), (476, 678), (594, 567)],
        trees=[(258, 560), (258, 545), (258, 530)],
        x2=(250, 628), x2_note="X2's truck parks on the link, 14 m west of today's point (a front garden takes the old "
                               "spot). The mixer truck becomes the catalog prop.",
        sight=[((271, 611, 4.8), (10, 720), "W2 rear: the West Fields (S1)"),
               ((303, 658, 4.8), (340, 650), "P1 gable: the Sage hedge (6 m)"),
               ((271, 696, 4.8), (330, 760), "W4 rear: the worksite's west side"),
               ((470, 642, 1.7), (663, 565), "the C2 side stays open (M1 hedge only)")],
        notes=["Homes front the link and the street like the extension's: one estate with one way in.",
               "Screens the Sage side and X2 from the West Fields (S1, S7).",
               "The C2 side stays open: only the footpath and the M1 hedge."],
    ),
    V2=dict(
        name="V2  A compact row across the south: five homes facing a footpath and a green by the Old Road; a "
             "short link from the street's east end to the Old Road (recommended)",
        short="V2: a compact row across the south (recommended)",
        remove_extra=[("SITE_RD_W (a footpath now)", [(252.0, 612.0), (251.0, 560.0), (251.0, 516.0)]),
                      ("FRONT_ST east (removed)", FRONT_ST_EAST)],
        roads=[dict(name="the link (to the Old Road at the bus stop)", w=8.0, kerb=True, pts=LINK_E)],
        bulb=None,
        paths=[dict(name="footpath along the row's fronts", w=2.5, pts=[(252, 580), (300, 580), (440, 580), (502, 590)]),
               dict(name="footpath to the chapel crossroads", w=2.5, pts=PATH_W)],
        houses=[PAD_W, PAD_E] + [(f"S{k + 1}", g, 270, "closed") for k, g in enumerate(ROW_S)],
        extras=[("green", rect(300, 562, 460, 576), "green: young trees, benches")],
        gardens=PAD_GARDENS + [rect(305, 582, 435, 588)] + [rect(305 + PITCH * k, 600.5, 331 + PITCH * k, 620)
                                                            for k in range(5)],
        hedges=PAD_HEDGES + [[(305 + PITCH * k, 600.5), (305 + PITCH * k, 620)] for k in range(6)]
        + [[(305, 620), (435, 620)]],
        fences=[[(305, 582), (435, 582)]],
        cars=PAD_CARS + [obox(338, 584, 4.4, 2.3, 0), obox(400, 584, 4.4, 2.3, 0), obox(493, 640, 4.4, 2.3, 85),
                         obox(286, 676, 2.5, 5.9, 90)],
        furniture=[(310, 578), (370, 578), (430, 578), (488, 668), (498, 610), (506, 575), (290, 684)],
        trees=[(320, 568), (350, 568), (380, 568), (410, 568), (440, 568), (258, 530), (258, 545), (258, 560),
               (258, 575), (258, 590), (258, 605), (258, 620), (258, 635), (258, 650)],
        x2=(286, 677), x2_note="X2 moves about 50 m to the street's west end: the mixer truck waits at the worksite's "
                               "west fence, facing the street (the West Gate road becomes a footpath).",
        sight=[((370, 594, 4.8), (370, 540, ), "row: faces the Old Road avenue"),
               ((420, 594, 4.8), (663, 565), "S5 gable towards C2"),
               ((310, 658, 4.8), (340, 650), "P1 gable: the Sage hedge (6 m)"),
               ((494, 630, 1.7), (663, 565), "the link on the C2 side (M1 hedge)")],
        notes=["Fills the busiest empty patch: the verge south of the core (1.4 ha, high traffic).",
               "Screens the core's lock-ups and south gardens from the Old Road and the verge.",
               "The shortest link (154 m) ends at the existing bus stop; X2 moves 50 m."],
    ),
)
RECOMMENDED = "V2"


# house sizes (the v3 kit's home: 10.3 m deep x 12.15 m from gable to party wall; north homes add a garage)
HOUSE_TRIS = dict(enterable=41000, closed=35000, shell=12000, slab=1500)


def check():
    """Footprints against the owned sites, the river, the highway corridor and Showhome v3."""
    import numpy as np
    from matplotlib.path import Path
    L = json.load(open(os.path.join(ROOT, "assets", "maps", "extraction", "data", "layout_build.json"), encoding="utf-8"))
    plant = next(p for p in L["pois"] if p["id"] == "PLANT")["poly"]
    owned = [(o["name"], Path(np.asarray(o["poly"] or plant, float))) for o in OWNED]
    river = np.asarray(L["river"]["line"], float)
    hw = np.asarray(L["highway"]["line"], float)
    hw_half = L["highway"]["deck_half"] + L["highway"]["slope"]

    def dist_line(P, q):
        a, b = P[:-1], P[1:]
        ab = b - a
        t = np.clip(((q - a) * ab).sum(1) / np.maximum((ab * ab).sum(1), 1e-9), 0, 1)
        return float(np.min(np.linalg.norm(a + ab * t[:, None] - q, axis=1)))

    issues = []

    def test(label, pts):
        pts = np.atleast_2d(np.asarray(pts, float))
        for name, path in owned:
            if path.contains_points(pts).any():
                issues.append(f"{label}: inside {name}")
        for q in pts:
            if dist_line(river, q) < 27.5:
                issues.append(f"{label}: on the river channel at {q.round()}")
                break
            if dist_line(hw, q) < hw_half:
                issues.append(f"{label}: in the highway corridor at {q.round()}")
                break

    for z in ZONES:
        if z["kind"] == "coord":
            continue
        for typ, geom, lab in z["pieces"]:
            test(f"zone {z['n']} {typ} {lab}", [geom] if typ == "tree" else geom)
    for mid, typ, geom, lab, why in MIDFIELD:
        test(f"{mid} {lab}", geom)
    for k, o in VARIANTS.items():
        for hid, poly, facing, state in o["houses"]:
            test(f"{k} house {hid}", poly)
        for kind, poly, lab in o["extras"]:
            test(f"{k} {kind}", poly)
        for g in o["gardens"]:
            test(f"{k} garden", g)
    return issues


if __name__ == "__main__":
    probs = check()
    print("\n".join(probs) if probs else "no conflicts")
