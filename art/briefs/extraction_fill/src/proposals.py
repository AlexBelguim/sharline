"""The fill plan's geometry: zones, the recommended pieces per zone and the three cul-de-sac options.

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

# ------------------------------------------------------------------ the cul-de-sac options
# Roads: polylines with a width; "bulb": (cx, cy, r) turning circle; houses: (id, footprint poly, facing deg,
# state) with state enterable / closed / shell / slab; facing = the front door's direction (0 = east, 90 = north).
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

def _semi(x0, y0, along="x", n=2, w=12.0, d=11.0):
    """A semi-detached pair (two v3 homes, party wall between): footprints left to right (along x) or bottom to
    top (along y)."""
    if along == "x":
        return [rect(x0 + k * w, y0, x0 + (k + 1) * w, y0 + d) for k in range(n)]
    return [rect(x0, y0 + k * w, x0 + d, y0 + (k + 1) * w) for k in range(n)]


# the two street-front pairs on the pads beside the core: they face the extension's homes across the public street
FLANK_W = _semi(296, 650)          # x 296..320, y 650..661, fronts at y 661, 10 m front gardens to the pavement
FLANK_E = _semi(420, 650)          # x 420..444

OPTIONS = dict(
    A=dict(
        name="A  West Close: the public street ends in a turning circle at the old West Gate; the way in is a "
             "lane from Bridgehead West",
        short="West Close",
        remove_extra=[("FRONT_ST (east, rebuilt as the lane)", FRONT_ST_EAST)],
        roads=[
            dict(name="Showhome Lane (the way in)", w=6.5, kerb=True,
                 pts=[(450, 677), (468, 677), (484, 670), (492, 654), (494, 632), (500, 616), (516, 604), (557, 589),
                      (594, 565)]),
            dict(name="", w=6.5, kerb=True, pts=[(290, 677), (286, 677)]),
        ],
        bulb=(274, 677, 12.0),
        paths=[dict(name="footpath to the chapel crossroads", w=2.0,
                    pts=[(262, 677), (249, 671), (247, 640), (251, 560), (251, 520)])],
        houses=[
            ("A1", FLANK_E[0], 90, "enterable"), ("A2", FLANK_E[1], 90, "closed"),
            ("A3", _semi(262, 694)[0], 270, "enterable"), ("A4", _semi(262, 694)[1], 270, "closed"),
            ("A5", _semi(254, 641)[0], 90, "enterable"), ("A6", _semi(254, 641)[1], 90, "closed"),
            ("A7", rect(244, 690, 255, 701), 315, "shell"),
        ],
        extras=[
            ("sales", obox(310, 640, 12.3, 7.3, 0), "sales suite"),
            ("parking", rect(294, 650, 328, 668), "visitor parking"),
        ],
        gardens=[rect(418, 661, 446, 671), rect(418, 625, 446, 650), rect(260, 705, 288, 726), rect(260, 690, 288, 694),
                 rect(252, 652, 280, 663), rect(252, 618, 280, 641), rect(240, 701, 258, 716)],
        hedges=[[(418, 625), (446, 625)], [(446, 625), (446, 671)], [(260, 726), (288, 726)], [(288, 694), (288, 726)],
                [(252, 618), (280, 618)], [(280, 618), (280, 641)], [(240, 716), (258, 716)]],
        fences=[[(432, 625), (432, 650)], [(274, 705), (274, 726)], [(266, 618), (266, 641)], [(418, 625), (418, 671)],
                [(252, 618), (252, 663)]],
        cars=[obox(266, 684, 4.4, 2.3, 20), obox(282, 668, 4.4, 2.3, 100), obox(424, 666, 4.4, 2.3, 90),
              obox(300, 662, 4.4, 2.3, 90), obox(318, 658, 4.8, 3.7, 90), obox(276, 677, 2.5, 5.9, 75)],
        furniture=[(292, 683), (260, 688), (288, 666), (452, 683), (494, 664), (497, 630), (520, 606), (250, 600)],
        x2=(274, 677), x2_note="X2 moves into the turning circle: the mixer truck (catalog prop) stands at the "
                              "head, waiting for the next plot.",
        sight=[((268, 700, 4.8), (274, 677), "A3 upstairs -> X2 truck"),
               ((426, 655, 4.8), (663, 565), "A1/A2 rear -> C2 (A2 closed)"),
               ((304, 652, 3.0), (340, 650), "parking -> Sage hedge (6 m)"),
               ((250, 646, 4.8), (10, 720), "A5 gable -> S1 field")],
        notes=["The truck in a dead end: the 20:00 fight for X2 happens in a ring of seven homes.",
               "The busy C2 side gets only the lane and the A1/A2 pair.",
               "Needs the flat zone 10 m wider to the west (x 232) for A7 and the path."],
    ),
    B=dict(
        name="B  East Close: the public street ends in a turning circle at the east end; the way in is the West "
             "Gate road from the chapel crossroads (recommended)",
        short="East Close (recommended)",
        remove_extra=[("SITE_RD_W (rebuilt as the way in)", [(252.0, 612.0), (251.0, 560.0), (251.0, 516.0)])],
        roads=[
            dict(name="Showhome Lane (the way in)", w=6.5, kerb=True,
                 pts=[(251, 514), (251, 560), (252, 640), (255, 662), (267, 676), (290, 677)]),
            dict(name="", w=6.5, kerb=True, pts=[(450, 677), (462, 676)]),
        ],
        bulb=(476, 670, 12.0),
        paths=[dict(name="footpath + bollards to Bridgehead West", w=2.5,
                    pts=[(476, 656), (490, 632), (500, 614), (516, 604), (557, 589), (594, 565)])],
        houses=[
            ("B1", FLANK_W[0], 90, "enterable"), ("B2", FLANK_W[1], 90, "closed"),
            ("B3", _semi(497, 657, "y")[1], 180, "closed"), ("B4", _semi(497, 657, "y")[0], 180, "closed"),
            ("B5", _semi(464, 637)[0], 90, "enterable"), ("B6", _semi(464, 637)[1], 90, "enterable"),
            ("B7", rect(487, 689, 499, 700), 270, "shell"),
        ],
        extras=[
            ("sales", obox(432, 640, 12.3, 7.3, 0), "sales suite"),
            ("parking", rect(416, 650, 452, 668), "visitor parking"),
            ("slab", rect(262, 640, 280, 652), "plots: slabs ready to print"),
            ("slab", rect(262, 612, 280, 624), ""), ("slab", rect(292, 606, 310, 618), ""),
        ],
        gardens=[rect(294, 661, 322, 671), rect(294, 625, 322, 650), rect(508, 655, 530, 683), rect(490, 655, 497, 683),
                 rect(462, 648, 490, 655), rect(462, 612, 490, 637), rect(485, 700, 505, 720)],
        hedges=[[(294, 625), (322, 625)], [(294, 625), (294, 671)], [(322, 625), (322, 671)], [(530, 655), (530, 683)],
                [(508, 683), (530, 683)], [(508, 655), (530, 655)], [(462, 612), (490, 612)], [(490, 612), (490, 637)],
                [(462, 612), (462, 637)], [(485, 720), (505, 720)]],
        fences=[[(308, 625), (308, 650)], [(508, 669), (530, 669)], [(476, 612), (476, 637)]],
        cars=[obox(476, 681, 4.4, 2.3, 175), obox(486, 662, 4.4, 2.3, 70), obox(470, 652, 4.4, 2.3, 90),
              obox(302, 666, 4.4, 2.3, 90), obox(424, 660, 4.4, 2.3, 90), obox(444, 659, 4.8, 3.7, 90),
              obox(256, 627, 2.5, 5.9, 0)],
        furniture=[(462, 684), (492, 676), (476, 655), (500, 613), (594, 567), (255, 600), (258, 660), (282, 682),
                   (410, 683)],
        trees=[(259, 532), (259, 547), (259, 562), (259, 577), (259, 592), (243, 547), (243, 577)],
        x2=(264, 628), x2_note="X2 stays at the West Gate: the mixer truck (catalog prop) parked on the way in.",
        sight=[((502, 669, 4.8), (663, 565), "B3/B4 rear -> C2 (both closed)"),
               ((470, 642, 4.8), (400, 650), "B5 upstairs -> Clay hedge (6 m)"),
               ((302, 655, 4.8), (340, 650), "B1 upstairs -> Sage hedge (6 m)"),
               ((298, 656, 4.8), (264, 628), "B1 west window -> X2 truck"),
               ((493, 694, 3.2), (450, 760), "B7 slab -> worksite fence")],
        notes=["The C2 side, the map's busiest exposed run, becomes gardens, hedges and homes; L8 is gone.",
               "The way in passes X2 and the chapel crossroads: the estate reads from the Old Road.",
               "Every new home fits the existing flat zone (x 242..532)."],
    ),
    C=dict(
        name="C  South Close: a new close off the Old Road below the lock-ups; the public street runs through "
             "from the West Gate road to Bridgehead West",
        short="South Close",
        remove_extra=[("hedgerow 16 (middle)", [(330, 562), (410, 569)])],
        roads=[
            dict(name="West road", w=6.5, kerb=True,
                 pts=[(251, 514), (251, 560), (252, 640), (255, 662), (267, 676), (290, 677)]),
            dict(name="East lane", w=6.5, kerb=True,
                 pts=[(450, 677), (468, 677), (484, 670), (492, 654), (494, 632), (500, 616), (516, 604), (557, 589),
                      (594, 565)]),
            dict(name="Showhome Close", w=6.0, kerb=True, pts=[(370, 529), (370, 582)]),
        ],
        bulb=(370, 593, 11.0),
        paths=[dict(name="", w=2.0, pts=[(381, 598), (412, 606), (452, 640)])],
        houses=[
            ("C1", rect(345, 552, 356, 564), 0, "enterable"), ("C2", rect(345, 564, 356, 576), 0, "closed"),
            ("C3", rect(384, 552, 395, 564), 180, "enterable"), ("C4", rect(384, 564, 395, 576), 180, "closed"),
            ("C5", rect(336, 601, 348, 612), 300, "closed"), ("C6", rect(392, 601, 404, 612), 240, "enterable"),
        ],
        extras=[("terrain", rect(330, 540, 410, 576), "flat zone moved south to y 540"),
                ("sales", obox(432, 652, 12.3, 7.3, 0), "sales suite"),
                ("parking", rect(416, 620, 452, 640), "visitor parking"),
                ("slab", rect(296, 640, 320, 662), "green: young trees")],
        gardens=[rect(325, 548, 345, 580), rect(395, 548, 415, 580), rect(326, 604, 348, 619), rect(392, 604, 414, 619)],
        hedges=[[(325, 548), (325, 580)], [(415, 548), (415, 580)], [(326, 619), (348, 619)], [(392, 619), (414, 619)]],
        fences=[[(325, 564), (345, 564)], [(395, 564), (415, 564)]],
        cars=[obox(362, 545, 4.4, 2.3, 90), obox(378, 560, 4.4, 2.3, 270), obox(366, 600, 4.8, 3.7, 20),
              obox(424, 628, 4.4, 2.3, 90), obox(256, 627, 2.5, 5.9, 0)],
        furniture=[(374, 532), (366, 570), (380, 590), (494, 664), (255, 600)],
        x2=(264, 628), x2_note="X2 stays at the West Gate.",
        sight=[((342, 606, 4.8), (350, 640), "C5 upstairs -> Sage hedge / lock-ups"),
               ((390, 558, 4.8), (520, 540), "C3 -> Old Road east"),
               ((398, 606, 4.8), (370, 625), "C6 -> lock-up garages")],
        notes=["The showhome itself stays on a through street: the loop shrinks but does not go away.",
               "Homes back onto the lock-ups and the south gardens at 10-20 m.",
               "The close needs the flat zone moved 36 m south and hedgerow 16 cut: the most terrain work."],
    ),
)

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
    for k, o in OPTIONS.items():
        for hid, poly, facing, state in o["houses"]:
            test(f"option {k} house {hid}", poly)
        for kind, poly, lab in o["extras"]:
            test(f"option {k} {kind}", poly)
        for g in o["gardens"]:
            test(f"option {k} garden", g)
    return issues


if __name__ == "__main__":
    probs = check()
    print("\n".join(probs) if probs else "no conflicts")
