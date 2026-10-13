"""The extraction fill's additions to the layout (art/briefs/extraction_fill/PLAN.md, the user's answers in
art/DIRECTION_LOG.md item 26): the new ditches, hedge-banks, flat yards and the pond, and the layout pieces the fill
rebuilds. Pure data plus extend(L), which terrain.py and build_map_data.py both call on the loaded layout, so the
terrain (ditch cuts, hedge banks, pads), the hedgerow collision and shrubs, the vegetation exclusions and the land
cover all see the same fill.

Design frame: metres, x east, y north, z up. Ids: F1-F8 the fill zones, M1-M13 the mid-field cover pass.
"""
import math

import numpy as np

# The rounds this build includes (round 1: zones 1-3 and M1-M13; round 2: zones 4-8).
ROUND = 2

# New ditches (1 m deep, as the layout's), polylines.
DITCHES = {
    # zone 2, Line Farm: two field ditches tying the yard to the plant woods and the East copse
    "F2_DITCH_N": [(905.0, 472.0), (960.0, 466.0), (1000.0, 470.0)],
    "F2_DITCH_S": [(920.0, 520.0), (975.0, 505.0), (1030.0, 512.0)],
    # zone 3, Dike Farm: the pollard-willow ditch across F_SW_B toward the nursery
    "F3_WILLOWS": [(330.0, 125.0), (380.0, 140.0), (440.0, 150.0), (500.0, 140.0)],
    # the mid-field cover pass
    "M2": [(766.0, 128.0), (765.0, 92.0), (764.0, 56.0)],               # pollard willows from the plant to the dike
    "M6": [(999.0, 357.0), (1024.0, 337.0), (1049.0, 317.0)],          # beside the substation track (6 m off it)
    "M13": [(1180.0, 746.0), (1210.0, 744.0), (1240.0, 742.0)],        # with a field gate, S5 -> storage
}

# New hedge-banks (the hedgerow system: a low bank, shrubs, a tree now and then, gaps every ~45 m), polylines.
HEDGES = {
    "F2_BANK": [(1030.0, 460.0), (1056.0, 496.0)],
    "F3_BANK": [(452.0, 50.0), (452.0, 110.0)],
    # M1 runs along the estate link's east verge (V2, DIRECTION_LOG 26) on the old front street's line
    "M1": [(504.0, 618.0), (517.0, 612.0), (557.0, 598.0), (588.0, 578.0)],
    "M5": [(836.0, 798.0), (858.0, 772.0), (878.0, 744.0)],
    "M7": [(926.0, 172.0), (950.0, 150.0), (976.0, 128.0)],
}

# Flat yards in the terrain (id, rect): the farms' yards.
PADS = {
    "F2_YARD": (998.0, 400.0, 1074.0, 452.0),
    "F3_YARD": (346.0, 62.0, 416.0, 112.0),
    "F4_CAMP": (958.0, 614.0, 1012.0, 672.0),
    "F5_TUNNELS": (166.0, 622.0, 210.0, 660.0),           # south of the West Fields lane
    "F5_SHED": (136.0, 684.0, 212.0, 708.0),              # north of it
    "F6_JUNCTION": (886.0, 92.0, 932.0, 130.0),
    "F7_YARD": (738.0, 940.0, 770.0, 962.0),
}

# The yards' land cover where it is not the pads' gravel: None keeps the field's own cover (grass, a hedge-bank),
# a class name paints it (terrain.py classes). WORN: trodden ground (x, y, radius), dirt with a ragged edge.
PAD_COVER = {"F4_CAMP": None, "F5_TUNNELS": "dirt", "F5_SHED": None, "F7_YARD": None}
WORN = [
    # zone 4, the camp: the longhouse, the fire ring and the tents, the car on blocks, the tower, the caravan
    (976.0, 644.0, 10.0), (991.0, 637.0, 8.0), (999.0, 647.0, 6.0), (1003.0, 637.0, 4.5), (1006.0, 627.0, 5.5),
    (992.0, 626.0, 4.5), (985.5, 661.0, 4.5), (962.0, 640.0, 4.5), (985.0, 652.0, 5.0),
    # zone 5, the packing shed's apron and the beds and tanks by it
    (150.0, 686.0, 9.0), (147.0, 695.0, 9.0), (172.0, 691.5, 6.5), (186.0, 694.5, 4.5), (199.0, 695.0, 4.0),
    # zone 7, the logging yard: the cabin, the site cabin, the generator and pickup, the track mouths, the fuel
    (748.5, 952.0, 7.5), (761.5, 946.5, 6.5), (740.0, 944.0, 6.5), (751.0, 936.0, 6.5), (727.0, 933.0, 5.5),
    (766.0, 954.5, 4.5), (757.0, 945.0, 6.0),
]


def worn_mask(X, Y):
    """Where the WORN ground is (numpy arrays of metres): circles with a ragged, deterministic edge."""
    rag = 0.82 + 0.12 * np.sin(X * 0.83 + Y * 0.21) * np.cos(Y * 0.67 - X * 0.13) + 0.08 * np.sin(X * 0.31 - Y * 0.47)
    m = np.zeros(np.shape(X), bool)
    for x, y, r in WORN:
        m |= np.hypot(X - x, Y - y) < r * rag
    return m


# A new clearing in the Riverside Woods (centres, radii) on the Forest Track: the logging camp (zone 7), its yard
# reaching east to the site cabin and the fuel tank.
CLEARINGS = [(738.0, 942.0, 24.0), (762.0, 950.0, 12.0)]

# Cuts through layout hedgerows (rects): the hedge is gone there and its bank levelled. Zone 4: the cattle shelter
# the camp's longhouse rebuilds stood across the hedgerow from (955, 589) to (1004, 731), so the longhouse is the
# camp's way through that hedge (with a 5 m lane south of it).
HEDGE_CUTS = {"F4_LONGHOUSE": (966.0, 634.0, 986.0, 650.5)}

# Dike Farm's pond: centre, radius, depth below the ground (water 0.25 m below the rim). Clear of the field track.
POND = (321.0, 93.0, 6.5, 1.1)

# Layout greyboxes the fill rebuilds (their rects), and hay stacks it moves (positions).
REPLACED = [
    (722.0, 700.0, 734.0, 704.0),          # the beehives: moved into the apiary orchard (zone 1)
    (1010.0, 410.0, 1032.0, 420.0),        # the field barn under the power line: Line Farm's burnt barn (zone 2)
    (968.0, 640.0, 984.0, 648.0),          # the cattle shelter: the camp's tarped longhouse (zone 4)
    (140.0, 690.0, 160.0, 700.0),          # the West Fields' field barn: the market garden's packing shed (zone 5)
    (470.0, 556.0, 476.0, 558.5),          # the bus shelter by the estate link: a catalog shelter and lay-by (zone 8)
]
HAY_MOVED = [(384.8, 136.89), (760.0, 640.0), (1001.0, 645.33), (1000.0, 30.0)]

# Areas where nothing else grows (vegetation) and no other hay stands: the zones' built footprints.
CLEAR = {
    "F1_CHECKPOINT": (690.0, 548.0, 796.0, 584.0),
    "F1_ORCHARD": (700.0, 596.0, 770.0, 670.0),
    "F2_FARM": (994.0, 396.0, 1078.0, 456.0),
    "F3_FARM": (312.0, 58.0, 460.0, 116.0),
    "F4_CAMP": (945.0, 605.0, 1018.0, 678.0),
    "F5_GARDEN": (134.0, 620.0, 226.0, 710.0),
    "F6_JUNCTION": (884.0, 90.0, 934.0, 132.0),
    "F6_SANDBAGS": (798.0, 14.0, 1012.0, 40.0),
    "F8_LAYBY": (205.0, 492.0, 292.0, 504.0),
    "F8_BUSSTOP": (458.0, 551.0, 490.0, 562.0),
}


def _resample(P, step=2.0):
    """A polyline resampled every `step` metres along each straight piece (corners kept)."""
    out = [P[0]]
    for a, b in zip(P[:-1], P[1:]):
        n = max(1, int(math.ceil(math.hypot(b[0] - a[0], b[1] - a[1]) / step)))
        for k in range(1, n + 1):
            out.append((a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n))
    return [[round(x, 2), round(y, 2)] for x, y in out]


def hedge_segments():
    """The new hedge-banks as straight pieces (the hedgerow builder treats each hedgerow as one straight line)."""
    out = []
    for P in HEDGES.values():
        for a, b in zip(P[:-1], P[1:]):
            out.append(_resample([a, b]))
    return out


def replaced(rect):
    """Whether a layout structure (its rect) is one the fill rebuilds."""
    return any(all(abs(u - v) < 0.6 for u, v in zip(rect, r)) for r in REPLACED)


def hedge_cuts(a, d, length):
    """Gaps (s along the hedgerow from `a`, width) where a straight hedgerow (from `a`, unit direction `d`, `length`
    long) crosses one of HEDGE_CUTS."""
    out = []
    for x0, y0, x1, y1 in HEDGE_CUTS.values():
        inside = [k * 0.25 for k in range(int(length / 0.25) + 1)
                  if x0 < a[0] + d[0] * k * 0.25 < x1 and y0 < a[1] + d[1] * k * 0.25 < y1]
        if inside:
            out.append(((inside[0] + inside[-1]) / 2, inside[-1] - inside[0] + 0.5))
    return out


def hedge_cut_weight(X, Y, blend=2.5):
    """1 inside HEDGE_CUTS, easing to 0 `blend` metres outside them (numpy arrays): where hedge-banks are levelled."""
    w = np.zeros(np.shape(X))
    for x0, y0, x1, y1 in HEDGE_CUTS.values():
        dx = np.maximum(np.maximum(x0 - X, X - x1), 0.0)
        dy = np.maximum(np.maximum(y0 - Y, Y - y1), 0.0)
        t = np.clip(np.hypot(dx, dy) / blend, 0.0, 1.0)
        w = np.maximum(w, 1.0 - t * t * (3.0 - 2.0 * t))
    return w


def cleared(x, y, margin=0.0):
    """Whether (x, y) lies in one of the fill's built footprints."""
    return any(x0 - margin <= x <= x1 + margin and y0 - margin <= y <= y1 + margin for x0, y0, x1, y1 in CLEAR.values())


# The Showhome estate's footpaths (V2: the layout has them as field paths, FP_ESTATE_*): paved, 2.5 m.
ESTATE_PATHS = dict(width=2.5, surface="paving", verge=0.6)
# The street trees along the West Gate footpath (V2), and the X2 mixer truck at the street's west end.
ESTATE_TREES = [(258.0, y) for y in (530.0, 545.0, 560.0, 575.0, 590.0, 605.0, 620.0, 635.0, 650.0)]


def extend(L):
    """Adds the fill's ditches, hedge-banks and yards to the loaded layout `L` and paves the estate's footpaths
    (once; idempotent)."""
    if L.get("_fill_extended"):
        return L
    for r in L["roads"]:
        if r["id"].startswith("FP_ESTATE"):
            r.update(ESTATE_PATHS)
    L["ditches"] = list(L["ditches"]) + [_resample(P) for P in DITCHES.values()]
    L["hedgerows"] = list(L["hedgerows"]) + hedge_segments()
    # the yards replace the pads of the structures the fill rebuilds (two overlapping pads would leave a step)
    L["clearings"] = list(L["clearings"]) + [list(c) for c in CLEARINGS]
    L["field_structures"] = [s for s in L["field_structures"] if not replaced(s["rect"])] + [
        dict(id=k, name="fill yard", rect=list(r), style="pad") for k, r in PADS.items()]
    L["_fill_extended"] = True
    return L
