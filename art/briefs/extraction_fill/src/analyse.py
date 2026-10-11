"""Where the extraction map is empty: cover distance, content distance and a route-traffic model.

    python analyse.py            (system Python: numpy, scipy, scikit-image, matplotlib)

Reads the built layout (`assets/maps/extraction/data/layout_build.json`) and the tree instances
(`game/assets/maps/extraction/vegetation.json`). Writes `../_work/analysis.npz` (the grids, for the mark-up
script) and `../data/analysis.json` (the numbers quoted in PLAN.md), and prints a summary.

Grid: 2 m cells over the playable rect x 0..1300, y 0..1100 (design metres, x east, y north).

- **Cover** is anything a player can duck behind: woods, POI footprints and their buildings, Showhome v3, field
  structures, hedgerows (3 m), ditches (crouch), hay stacks, pylons, every colliding tree trunk outside the woods,
  the tree nursery's rows, the highway slopes and the dike foot. `cover_d` is the distance (m) to the nearest cover.
- **Open ground** is what is left once the woods, POIs, Showhome v3, the river channel, the highway corridor, the
  nursery and the dike are taken out: the fields and verges a player crosses.
- **Content** is a reason to be somewhere: POIs, field structures, crossings, the chapel and bus shelter (no
  hedges, hay or trees). `content_d` is the distance to the nearest content.
- **Traffic**: shortest sprint paths (scikit-image MCP over a cost grid: forest x1.15, roads x0.92, the highway
  corridor x2.2 except at U1 and O1, the river impassable except on C1-C3) for the rotations a 16-player raid
  runs: spawn to first POI, POI to POI, POI to the extracts. Each route adds its weight to every cell it crosses.
  Per route the script reports the exposed metres (cover_d > 20 m) and the longest exposed run.
"""
import json
import os

import numpy as np
from matplotlib.path import Path
from scipy import ndimage
from skimage.graph import MCP_Geometric

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
L = json.load(open(os.path.join(ROOT, "assets", "maps", "extraction", "data", "layout_build.json"), encoding="utf-8"))
VEG = json.load(open(os.path.join(ROOT, "game", "assets", "maps", "extraction", "vegetation.json"), encoding="utf-8"))
WORK = os.path.join(HERE, "..", "_work")
DATA = os.path.join(HERE, "..", "data")

CELL = 2.0
X0, Y0, X1, Y1 = 0.0, 0.0, 1300.0, 1100.0
NX, NY = int((X1 - X0) / CELL), int((Y1 - Y0) / CELL)
XS = X0 + CELL * (np.arange(NX) + 0.5)
YS = Y0 + CELL * (np.arange(NY) + 0.5)
GX, GY = np.meshgrid(XS, YS)                      # [row j = y, col i = x]
PTS = np.column_stack([GX.ravel(), GY.ravel()])

# Showhome v3's own ground (build_map_data.V3_RECTS): core, public street, extension campus
V3_RECTS = [(330.0, 620.0, 410.0, 671.0), (290.0, 671.0, 450.0, 685.0), (310.0, 685.0, 483.0, 908.0)]
SPRINT = L["speeds"]["sprint"]


def to_ij(x, y):
    return int(np.clip((y - Y0) / CELL, 0, NY - 1)), int(np.clip((x - X0) / CELL, 0, NX - 1))


def poly_mask(poly):
    return Path(np.asarray(poly, float)).contains_points(PTS).reshape(NY, NX)


def rect_mask(r, grow=0.0):
    x0, y0, x1, y1 = r
    return (GX >= x0 - grow) & (GX <= x1 + grow) & (GY >= y0 - grow) & (GY <= y1 + grow)


def circle_mask(cx, cy, r):
    return np.hypot(GX - cx, GY - cy) <= r


def line_dist(P):
    """Distance from every cell to polyline P (dense resample + EDT of the rasterised line)."""
    P = np.asarray(P, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    t = np.arange(0.0, s[-1] + 0.5, 0.5)
    Q = np.column_stack([np.interp(t, s, P[:, 0]), np.interp(t, s, P[:, 1])])
    m = np.zeros((NY, NX), bool)
    j = np.clip(((Q[:, 1] - Y0) / CELL).astype(int), 0, NY - 1)
    i = np.clip(((Q[:, 0] - X0) / CELL).astype(int), 0, NX - 1)
    m[j, i] = True
    return ndimage.distance_transform_edt(~m) * CELL


def signed_offset(P, step=1.0):
    """Unsigned distance to a long polyline (the river, the highway), on the grid."""
    return line_dist(P)


def build_masks():
    forest = np.zeros((NY, NX), bool)
    for f in L["forests"]:
        forest |= poly_mask(f["poly"])
    poi = np.zeros((NY, NX), bool)
    for p in L["pois"]:
        if p["id"] == "HUT":
            poi |= circle_mask(*p["node"], 22.0)
        elif p.get("poly"):
            poi |= poly_mask(p["poly"])
    v3 = np.zeros((NY, NX), bool)
    for r in V3_RECTS:
        v3 |= rect_mask(r)
    d_river = signed_offset(L["river"]["line"])
    d_hw = signed_offset(L["highway"]["line"])
    hw_half = L["highway"]["deck_half"] + L["highway"]["slope"]
    n = L["nursery"]
    nursery = rect_mask((n["x0"], n["y0"], n["x1"], n["y1"]))
    dike = GY < 6.0

    cover = forest | poi | v3 | nursery | dike
    cover |= (d_hw > L["highway"]["deck_half"]) & (d_hw <= hw_half)        # the slopes
    for s in L["structures"] + L["field_structures"]:
        if "rect" in s:
            cover |= rect_mask(s["rect"], 0.5)
        elif "circle" in s:
            cover |= circle_mask(*s["circle"])
    for h in L["hedgerows"]:
        cover |= line_dist(h) <= 1.6
    ditches = np.zeros((NY, NX), bool)
    for d in L["ditches"]:
        ditches |= line_dist(d) <= 1.0
    cover |= ditches
    for x, y in L["hay"]:
        cover |= circle_mask(x, y, 2.2)
    for x, y in L["powerline"]:
        cover |= circle_mask(x, y, 3.0)
    trees = 0
    for vi, x, y, z, yaw, s, c in VEG["instances"]:
        if not c or not (X0 <= x < X1 and Y0 <= y < Y1):
            continue
        j, i = to_ij(x, y)
        if not forest[j, i]:
            cover[j, i] = True
            trees += 1
    water = d_river <= L["river"]["half_width"]
    open_ground = ~(forest | poi | v3 | nursery | dike | (d_river <= 27.5) | (d_hw <= hw_half))
    return dict(forest=forest, poi=poi, v3=v3, nursery=nursery, dike=dike, cover=cover, water=water,
                d_river=d_river, d_hw=d_hw, open=open_ground, ditches=ditches), trees


def content_mask():
    m = np.zeros((NY, NX), bool)
    for p in L["pois"]:
        if p["id"] == "HUT":
            m |= circle_mask(*p["node"], 22.0)
        elif p.get("poly"):
            m |= poly_mask(p["poly"])
    for r in V3_RECTS:
        m |= rect_mask(r)
    for s in L["field_structures"]:
        m |= rect_mask(s["rect"], 1.0)
    for c in L["crossings"].values():
        m |= circle_mask(*c["at"], 12.0)
    m |= circle_mask(279.0, 525.0, 4.0)            # the chapel
    return m


def cost_grid(M):
    c = np.ones((NY, NX))
    c[M["forest"]] = 1.15
    for r in L["roads"]:
        if r["kind"] in ("main", "street", "gravel"):
            c[line_dist(r["line"]) <= r["width"] / 2.0] = 0.92
    hw = M["d_hw"] <= L["highway"]["deck_half"] + L["highway"]["slope"]
    c[hw] = 2.2
    for k in ("U1", "O1"):
        cr = L["crossings"][k]
        c[line_dist([cr["a"], cr["b"]]) <= 4.0] = 0.95
    c[M["water"]] = np.inf
    for k in ("C1", "C2", "C3"):
        cr = L["crossings"][k]
        a, b = np.array(cr["a"]), np.array(cr["b"])
        d = (b - a) / np.linalg.norm(b - a)
        c[line_dist([a - d * 6, b + d * 6]) <= max(2.0, cr["deck_w"] / 2.0)] = 1.0
    return c


# where routes start and end (design metres); POI entries are their gates or centres
NODES = dict(
    S1=(10.0, 720.0), S2=(375.0, 10.0), S3=(405.0, 1090.0), S4=(1145.0, 1090.0), S5=(1290.0, 740.0),
    S6=(1080.0, 10.0), S7=(10.0, 300.0), S8=(700.0, 1090.0),
    SHOW=(370.0, 676.0), WORK=(380.0, 760.0), FARM=(230.0, 355.0), HUT=(260.0, 975.0), CONT=(857.0, 600.0),
    PLANT=(857.0, 401.0), SUB=(1157.0, 193.0), STOR=(1145.5, 764.0), GAS=(1235.0, 611.0), SLUICE=(756.0, 32.0),
    X1=(8.0, 1005.0), X2=(264.0, 628.0), X3=(732.0, 22.0), X4=(1290.0, 185.0), X5=(825.5, 1078.8),
    X6=(125.0, 10.0),
)
# (from, to, weight): weight ~ how many players run it in a typical 16-player raid
ROUTES = [
    # spawn to first loot (two squads/solos per zone at most)
    ("S1", "WORK", 2), ("S1", "HUT", 1), ("S2", "FARM", 2), ("S2", "PLANT", 1), ("S3", "WORK", 2), ("S3", "HUT", 1),
    ("S4", "STOR", 2), ("S4", "CONT", 1), ("S5", "GAS", 2), ("S5", "STOR", 1), ("S6", "SUB", 2), ("S6", "PLANT", 1),
    ("S7", "FARM", 2), ("S7", "SHOW", 1), ("S8", "CONT", 2), ("S8", "SHOW", 1),
    # rotations between POIs
    ("SHOW", "FARM", 2), ("SHOW", "CONT", 3), ("SHOW", "PLANT", 2), ("FARM", "PLANT", 2), ("CONT", "PLANT", 2),
    ("CONT", "STOR", 2), ("CONT", "GAS", 2), ("STOR", "GAS", 2), ("PLANT", "SUB", 2), ("SUB", "SLUICE", 1),
    ("PLANT", "SLUICE", 1), ("HUT", "SHOW", 1), ("GAS", "SUB", 1), ("FARM", "SLUICE", 1),
    # to the extracts (west spawns: X5, X4; east spawns: X1, X6; shared X2, X3)
    ("SHOW", "X5", 3), ("CONT", "X4", 1), ("PLANT", "X4", 2), ("SUB", "X4", 1), ("FARM", "X3", 2), ("PLANT", "X3", 2),
    ("CONT", "X1", 2), ("STOR", "X1", 1), ("SHOW", "X1", 1), ("PLANT", "X6", 2), ("FARM", "X6", 2), ("CONT", "X6", 1),
    ("SHOW", "X2", 2), ("FARM", "X2", 1),
]


def proposal_masks(option=None):
    """The fill plan's pieces (proposals.py): what they add to cover and to content (a reason to stop: loot)."""
    import proposals as Pr
    cover = np.zeros((NY, NX), bool)
    loot = np.zeros((NY, NX), bool)
    for z in Pr.ZONES:
        if z["kind"] == "coord":
            continue
        for typ, g, lab in z["pieces"]:
            if typ == "tree":
                cover |= circle_mask(g[0], g[1], 1.2)
                continue
            if typ == "fence":
                continue                                   # palisades are see-through
            pts = np.asarray(g, float)
            if typ in ("bldg", "vehicle", "soft") or (typ == "low" and len(pts) >= 4):
                m = poly_mask(pts)
                if not m.any():
                    j, i = to_ij(*pts.mean(0))
                    m[j, i] = True
                cover |= m
                if z["kind"] == "poi" and typ == "bldg":
                    loot |= ndimage.binary_dilation(m, iterations=2)
            else:
                width = dict(low=0.8, hedge=1.6, ditch=1.0, sandbags=0.8).get(typ, 1.0)
                cover |= line_dist(pts) <= width
    for mid, typ, g, lab, why in Pr.MIDFIELD:
        pts = np.asarray(g, float)
        if typ in ("vehicle",) or (typ == "low" and len(pts) >= 4):
            cover |= poly_mask(pts) | ndimage.binary_dilation(poly_mask(pts), iterations=1)
        else:
            cover |= line_dist(pts) <= dict(hedge=1.6, ditch=1.0).get(typ, 0.8)
    o = Pr.VARIANTS[option or Pr.RECOMMENDED]
    for x, y in o.get("trees", []):
        cover |= circle_mask(x, y, 1.2)
    for hid, g, facing, state in o["houses"]:
        m = poly_mask(g)
        cover |= m
        if state != "closed":                         # closed homes (DIRECTION_LOG 25) hold no loot
            loot |= ndimage.binary_dilation(m, iterations=2)
    for kind, g, lab in o["extras"]:
        if kind == "sales":
            cover |= poly_mask(g)
    for h in o["hedges"]:
        cover |= line_dist(h) <= 1.0
    for c in o["cars"]:
        cover |= poly_mask(c)
    return cover, loot


def loot_mask():
    """Where loot is today: the POIs (not the crossings or field structures) and Showhome v3."""
    m = np.zeros((NY, NX), bool)
    for p in L["pois"]:
        if p["id"] == "HUT":
            m |= circle_mask(*p["node"], 22.0)
        elif p.get("poly"):
            m |= poly_mask(p["poly"])
    for r in V3_RECTS:
        m |= rect_mask(r)
    return m


def spawn_first_loot(mcp_cost, loot):
    """Sprint seconds from each spawn zone's centre to the nearest loot cell (cost-distance, river and highway as in
    the routes)."""
    out = {}
    passable = np.isfinite(np.where(mcp_cost < 0, np.inf, mcp_cost))
    for s in L["spawns"]:
        x0, y0, x1, y1 = s["rect"]
        start = snap(to_ij((x0 + x1) / 2, (y0 + y1) / 2), passable)
        mcp = MCP_Geometric(mcp_cost, fully_connected=True)
        cum, _ = mcp.find_costs([start])
        d = float(np.min(np.where(loot, cum, np.inf))) * CELL
        out[s["id"]] = round(d / SPRINT)
    return out


def snap(ij, passable):
    """The nearest passable cell (X3's call post stands on the jetty, over the water)."""
    if passable[ij]:
        return ij
    _, (jj, ii) = ndimage.distance_transform_edt(~passable, return_indices=True)
    return int(jj[ij]), int(ii[ij])


def path_cells(mcp, a, b, passable):
    ia, ib = snap(to_ij(*a), passable), snap(to_ij(*b), passable)
    mcp.find_costs([ia], [ib])
    return np.array(mcp.traceback(ib))


def exposure(P, seg, cover_d, op):
    """Exposed metres (cover > 20 m away, on open ground) along a path and the longest exposed run."""
    exposed = (cover_d[P[:, 0], P[:, 1]] > 20.0) & op[P[:, 0], P[:, 1]]
    run, best = 0.0, 0.0
    for k in range(1, len(P)):
        run = run + seg[k - 1] if exposed[k] else 0.0
        best = max(best, run)
    return float(seg[exposed[1:]].sum()), best


def cover_stats(cover_d, op, content_d, trees=None):
    s = dict(
        open_ground_ha=round(float(op.sum() * CELL * CELL / 1e4), 1),
        open_share_of_map=round(float(op.mean()), 3),
        within_20m=round(float((cover_d[op] <= 20).mean()), 3),
        within_30m=round(float((cover_d[op] <= 30).mean()), 3),
        within_40m=round(float((cover_d[op] <= 40).mean()), 3),
        farthest_from_cover_m=round(float(cover_d[op].max()), 1),
        farthest_at=[float(GX[op][cover_d[op].argmax()]), float(GY[op][cover_d[op].argmax()])],
        over_150m_from_content_ha=round(float((op & (content_d > 150)).sum() * CELL * CELL / 1e4), 1),
    )
    if trees is not None:
        s["trees_outside_woods"] = trees
    return s


def main():
    M, trees = build_masks()
    cover_d = ndimage.distance_transform_edt(~M["cover"]) * CELL
    content = content_mask()
    content_d = ndimage.distance_transform_edt(~content) * CELL
    # after: the recommended pick of every zone (1-8), M1-M13 and the recommended estate variant
    p_cover, p_loot = proposal_masks()
    cover_after = M["cover"] | p_cover
    cover_d_after = ndimage.distance_transform_edt(~cover_after) * CELL
    content_d_after = ndimage.distance_transform_edt(~(content | p_loot)) * CELL
    op = M["open"]
    op_after = op & ~p_cover

    cost = cost_grid(M)
    mcp_cost = np.where(np.isinf(cost), -1.0, cost)          # negative = impassable for MCP
    traffic = np.zeros((NY, NX))
    routes = []
    for a, b, w in ROUTES:
        mcp = MCP_Geometric(mcp_cost, fully_connected=True)
        P = path_cells(mcp, NODES[a], NODES[b], np.isfinite(cost))
        xy = np.column_stack([XS[P[:, 1]], YS[P[:, 0]]])
        seg = np.linalg.norm(np.diff(xy, axis=0), axis=1)
        length = float(seg.sum())
        exp_len, best = exposure(P, seg, cover_d, op)
        exp_after, best_after = exposure(P, seg, cover_d_after, op_after)
        mask = np.zeros((NY, NX), bool)
        mask[P[:, 0], P[:, 1]] = True
        mask = ndimage.binary_dilation(mask, iterations=4)        # an 18 m wide corridor
        traffic += mask * w
        routes.append(dict(route=f"{a}-{b}", weight=w, length_m=round(length), time_s=round(length / SPRINT),
                           exposed_m=round(exp_len), longest_exposed_run_m=round(best),
                           exposed_after_m=round(exp_after), longest_after_m=round(best_after),
                           path=[[round(float(x)), round(float(y))] for x, y in xy[::6]]))

    stats = cover_stats(cover_d, op, content_d, trees)
    stats_after = cover_stats(cover_d_after, op_after, content_d_after)
    loot = loot_mask()
    first = spawn_first_loot(mcp_cost, loot)
    first_after = spawn_first_loot(mcp_cost, loot | p_loot)
    # the empty regions: open, with traffic, and either far from cover or far from any content
    score = op & ((cover_d > 18.0) | (content_d > 160.0))
    lab, n = ndimage.label(ndimage.binary_closing(score, iterations=3))
    regions = []
    for k in range(1, n + 1):
        m = lab == k
        a = m.sum() * 4 / 1e4
        if a < 0.6:
            continue
        regions.append(dict(id=k, area_ha=round(float(a), 2), cx=round(float(GX[m].mean())), cy=round(float(GY[m].mean())),
                            bbox=[round(float(GX[m].min())), round(float(GY[m].min())), round(float(GX[m].max())),
                                  round(float(GY[m].max()))],
                            max_cover_d=round(float(cover_d[m].max())), mean_content_d=round(float(content_d[m].mean())),
                            traffic=round(float(traffic[m].mean()), 2)))
    regions.sort(key=lambda r: -r["area_ha"] * (0.5 + r["traffic"]))
    os.makedirs(WORK, exist_ok=True)
    os.makedirs(DATA, exist_ok=True)
    np.savez_compressed(os.path.join(WORK, "analysis.npz"), cover_d=cover_d.astype(np.float32),
                        content_d=content_d.astype(np.float32), traffic=traffic.astype(np.float32), open=op,
                        cover=M["cover"], forest=M["forest"], water=M["water"], xs=XS, ys=YS,
                        cover_d_after=cover_d_after.astype(np.float32))
    weighted = lambda key: sum(r[key] * r["weight"] for r in routes)  # noqa: E731
    summary = dict(weighted_exposed_m_before=weighted("exposed_m"), weighted_exposed_m_after=weighted("exposed_after_m"),
                   longest_run_before=max(r["longest_exposed_run_m"] for r in routes),
                   longest_run_after=max(r["longest_after_m"] for r in routes))
    json.dump(dict(stats=stats, stats_after=stats_after, summary=summary, spawn_first_loot_s=first,
                   spawn_first_loot_after_s=first_after, regions=regions, routes=routes),
              open(os.path.join(DATA, "analysis.json"), "w"), indent=1)
    print("before", json.dumps(stats))
    print("after ", json.dumps(stats_after))
    print("summary", summary)
    print("spawn -> first loot (s) before", first)
    print("spawn -> first loot (s) after ", first_after)
    print("regions:")
    for r in regions[:30]:
        print(" ", {k: v for k, v in r.items()})
    print("routes (most exposed first):")
    for r in sorted(routes, key=lambda r: -r["exposed_m"])[:46]:
        print("  {route:12s} w{weight} {length_m:5d} m {time_s:4d} s exposed {exposed_m:4d} -> {exposed_after_m:4d} m, "
              "longest run {longest_exposed_run_m:4d} -> {longest_after_m:4d} m".format(**r))


if __name__ == "__main__":
    main()
