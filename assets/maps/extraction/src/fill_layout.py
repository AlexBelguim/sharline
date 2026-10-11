"""The extraction fill's additions to the layout (art/briefs/extraction_fill/PLAN.md, the user's answers in
art/DIRECTION_LOG.md item 26): the new ditches, hedge-banks, flat yards and the pond, and the layout pieces the fill
rebuilds. Pure data plus extend(L), which terrain.py and build_map_data.py both call on the loaded layout, so the
terrain (ditch cuts, hedge banks, pads), the hedgerow collision and shrubs, the vegetation exclusions and the land
cover all see the same fill.

Design frame: metres, x east, y north, z up. Ids: F1-F8 the fill zones, M1-M13 the mid-field cover pass.
"""
import math

# Round of the fill this build includes (round 1: zones 1-3 and M1-M13; round 2: zones 4-8).
ROUND = 1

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
}

# Dike Farm's pond: centre, radius, depth below the ground (water 0.25 m below the rim). Clear of the field track.
POND = (321.0, 93.0, 6.5, 1.1)

# Layout greyboxes the fill rebuilds (their rects), and hay stacks it moves (positions).
REPLACED = [
    (722.0, 700.0, 734.0, 704.0),          # the beehives: moved into the apiary orchard (zone 1)
    (1010.0, 410.0, 1032.0, 420.0),        # the field barn under the power line: Line Farm's burnt barn (zone 2)
]
HAY_MOVED = [(384.8, 136.89), (760.0, 640.0)]

# Areas where nothing else grows (vegetation) and no other hay stands: the zones' built footprints.
CLEAR = {
    "F1_CHECKPOINT": (690.0, 548.0, 796.0, 584.0),
    "F1_ORCHARD": (700.0, 596.0, 770.0, 670.0),
    "F2_FARM": (994.0, 396.0, 1078.0, 456.0),
    "F3_FARM": (312.0, 58.0, 460.0, 116.0),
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
    L["field_structures"] = [s for s in L["field_structures"] if not replaced(s["rect"])] + [
        dict(id=k, name="fill yard", rect=list(r), style="pad") for k, r in PADS.items()]
    L["_fill_extended"] = True
    return L
