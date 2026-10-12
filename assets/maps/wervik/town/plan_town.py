"""WERVIK TOWN, phase B round 1: plan the centre slice from the real town's open data.

  python -I assets/maps/wervik/town/plan_town.py

Reads art/briefs/wervik_full/data (GRB footprints with DSM heights, OSM streets with widths, water, the bridge,
the DTM) and writes assets/maps/wervik/town/out/plan.json for build_town.py (Blender), plus a plan image
(_preview/plan.png). Frame: the brief's local frame (metres, x east, y north, origin the town hall), which is the
game's design frame (Bevy = (x, z, -y)); real north, 1:1, no cuts (DIRECTION_LOG 26). Design z = TAW - Z0.

The slice (PLAN.md, round 1): the three squares (Town Hall Square, Church Square, Market Square) with their blocks,
Leiestraat, Ooievaarsstraat and Vlamingenstraat between them, the church, the town hall, the north quay and the
road bridge with the Border Post pocket on the French bank. A temporary bounds wall closes it (site fences where it
crosses a street).

What it decides, on a 0.5 m raster of the slice:
  - public space: the street corridors (OSM centrelines buffered by the measured facade-to-facade width), the
    squares, the quay, the bridge deck and the pocket, minus every building;
  - water: the river's north half inside the slice (wade-able, never crossable: the bounds wall runs mid-river);
  - interior: yards and everything behind the facades; closed for players (rectangle player clips), sealed from the
    street by garden walls where no building stands;
  - buildings: every footprint the slice touches is built (simplified real outline, storeys and roof from the DSM
    heights, edges classed street / party / yard), a few per block open as shops (the ground-floor room behind an
    open shop front); footprints up to BACKDROP m outside are backdrop (far LODs only, no collision);
  - the terrain: the DTM, smoothed, with the quay level along the river and the water floor in it;
  - props, spawns (TDM: Market Square vs Church Square; FFA: both plus the middle) and the Border Post extract.
"""
import json
import math
import os
import sys
import zlib
from pathlib import Path

import numpy as np
from matplotlib.path import Path as MPath
from PIL import Image

HERE = Path(os.path.abspath(__file__)).parent
ROOT = HERE.parents[3]
BRIEF = ROOT / 'art/briefs/wervik_full'
DATA = BRIEF / 'data'
OUT = HERE / 'out'
PREVIEW = HERE / '_preview'

MAP_ID = 'wervik_town'
Z0 = 17.5                 # TAW of design z = 0 (Town Hall Square)
WATER_TAW = 11.9          # the Leie
QUAY_TAW = 15.5           # the north quay top (3.6 m over the water)
WATER_Z = WATER_TAW - Z0  # -5.6
WATER_FLOOR = WATER_Z - .6
CELL = .5                 # planning raster (m)
TCELL = 1.0               # terrain heightfield (m)
CEIL = 45.0               # player ceiling: nothing walkable above the belfry (~30 m)
BACKDROP = 110.0          # backdrop buildings up to this far outside the slice
RNG_SALT = 'wervik_town'

# ------------------------------------------------------------------------------------------------ helpers


def h32(*a):
    return zlib.crc32(('|'.join(str(x) for x in (RNG_SALT,) + a)).encode())


def area(poly):
    a = 0.0
    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
        a += x0 * y1 - x1 * y0
    return a / 2


def centroid(poly):
    a = area(poly)
    if abs(a) < 1e-9:
        return (sum(p[0] for p in poly) / len(poly), sum(p[1] for p in poly) / len(poly))
    cx = cy = 0.0
    for (x0, y0), (x1, y1) in zip(poly, poly[1:] + poly[:1]):
        c = x0 * y1 - x1 * y0
        cx += (x0 + x1) * c
        cy += (y0 + y1) * c
    return (cx / (6 * a), cy / (6 * a))


def dp(points, tol):
    """Douglas-Peucker on an open polyline."""
    if len(points) < 3:
        return list(points)
    a, b = np.array(points[0]), np.array(points[-1])
    ab = b - a
    L = np.hypot(*ab)
    best, idx = -1.0, 0
    for i in range(1, len(points) - 1):
        p = np.array(points[i])
        if L < 1e-9:
            d = np.hypot(*(p - a))
        else:
            d = abs(ab[0] * (p - a)[1] - ab[1] * (p - a)[0]) / L
        if d > best:
            best, idx = d, i
    if best <= tol:
        return [points[0], points[-1]]
    return dp(points[:idx + 1], tol)[:-1] + dp(points[idx:], tol)


def simplify_ring(ring, tol=.3, min_edge=.6):
    """A closed ring: no repeated last point, simplified, short edges merged, counter-clockwise."""
    pts = [tuple(p) for p in ring]
    if pts[0] == pts[-1]:
        pts = pts[:-1]
    if len(pts) < 3:
        return None
    # split at the vertex farthest from the first so DP works on a closed ring
    far = max(range(len(pts)), key=lambda i: (pts[i][0] - pts[0][0]) ** 2 + (pts[i][1] - pts[0][1]) ** 2)
    a = dp(pts[:far + 1], tol)
    b = dp(pts[far:] + [pts[0]], tol)
    pts = a[:-1] + b[:-1]
    changed = True
    while changed and len(pts) > 3:
        changed = False
        for i in range(len(pts)):
            p, q = pts[i], pts[(i + 1) % len(pts)]
            if math.hypot(q[0] - p[0], q[1] - p[1]) < min_edge:
                m = ((p[0] + q[0]) / 2, (p[1] + q[1]) / 2)
                pts[i] = m
                del pts[(i + 1) % len(pts)]
                changed = True
                break
    if len(pts) < 3 or abs(area(pts)) < 4.0:
        return None
    if area(pts) < 0:
        pts = pts[::-1]
    return [(round(x, 3), round(y, 3)) for x, y in pts]


def seg_dist(px, py, a, b):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    L2 = dx * dx + dy * dy
    if L2 < 1e-12:
        return np.hypot(px - ax, py - ay)
    t = np.clip(((px - ax) * dx + (py - ay) * dy) / L2, 0, 1)
    return np.hypot(px - (ax + t * dx), py - (ay + t * dy))


def clip_rect(poly, x0, y0, x1, y1):
    """Sutherland-Hodgman: a polygon clipped to an axis-aligned rectangle (it may keep degenerate edges on the
    rectangle's sides, which is fine for filling)."""
    def clip(pts, inside, cut):
        out = []
        for i in range(len(pts)):
            a, b = pts[i - 1], pts[i]
            ia, ib = inside(a), inside(b)
            if ib:
                if not ia:
                    out.append(cut(a, b))
                out.append(b)
            elif ia:
                out.append(cut(a, b))
        return out

    def cx(x):
        return lambda a, b: (x, a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]))

    def cy(y):
        return lambda a, b: (a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]), y)
    pts = [tuple(p) for p in poly]
    if pts[0] == pts[-1]:
        pts = pts[:-1]
    for inside, cut in ((lambda p: p[0] >= x0, cx(x0)), (lambda p: p[0] <= x1, cx(x1)),
                        (lambda p: p[1] >= y0, cy(y0)), (lambda p: p[1] <= y1, cy(y1))):
        pts = clip(pts, inside, cut)
        if not pts:
            break
    return pts


def interp_y(poly, x):
    """y of a bank polyline at x (vertices any order; nearest segment spanning x)."""
    pts = sorted(poly)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= x <= x1 and x1 > x0:
            return y0 + (y1 - y0) * (x - x0) / (x1 - x0)
    return pts[0][1] if x < pts[0][0] else pts[-1][1]


# ------------------------------------------------------------------------------------------------ data
def load(name):
    return json.loads((DATA / f'{name}.geojson').read_text(encoding='utf-8'))['features']


RIVER = None
for f in load('water'):
    if f['properties'].get('kind') == 'river' and f['geometry']['type'] == 'Polygon':
        ring = [tuple(p) for p in f['geometry']['coordinates'][0]]
        if MPath(ring).contains_point((-17.0, -154.0)):   # the Leie at the road bridge (OSM has a second piece)
            RIVER = ring
assert RIVER
# the banks near the centre (the river polygon's vertices in x -300..200, split by side)
NORTH_BANK = [(-258.4, -217.8), (-247.9, -216.8), (-235.8, -212.1), (-227.7, -208.7), (-205.7, -200.8),
              (-57.0, -141.3), (-18.7, -127.1), (8.4, -115.7), (46.9, -90.5), (64.9, -80.1), (116.1, -59.0),
              (156.2, -43.7), (171.7, -36.8)]
SOUTH_BANK = [(-245.2, -288.3), (-230.2, -269.7), (-188.8, -243.7), (-173.4, -236.1), (-111.1, -205.2),
              (-95.6, -199.3), (-24.0, -170.4), (-15.4, -177.9), (69.5, -144.1), (145.5, -113.0), (176.1, -101.2)]
BRIDGE = None
for f in load('bridges'):
    if f['properties'].get('name') == 'Brug van Wervik' and f['geometry']['type'] == 'Polygon':
        BRIDGE = [tuple(p) for p in f['geometry']['coordinates'][0][:-1]]
assert BRIDGE


def mid_river(x):
    return (interp_y(NORTH_BANK, x) + interp_y(SOUTH_BANK, x)) / 2


# the bridge: north end, south end, axis, width (from the OSM outline: 73.5 x 18 m)
BR_N = ((-40.9 + -27.7) / 2, (-127.6 + -119.8) / 2)
BR_S = ((9.9 + -3.4) / 2, (-182.4 + -190.4) / 2)
BR_AX = (BR_S[0] - BR_N[0], BR_S[1] - BR_N[1])
BR_LEN = math.hypot(*BR_AX)
BR_U = (BR_AX[0] / BR_LEN, BR_AX[1] / BR_LEN)          # north -> south
BR_W = 18.0
BR_E = (-BR_U[1], BR_U[0])                              # to the east side of the deck... (u rotated +90)
if BR_E[0] < 0:
    BR_E = (-BR_E[0], -BR_E[1])


def br_pt(s, e):
    """A point on the bridge frame: s metres from the north end along the axis, e metres east of it."""
    return (BR_N[0] + BR_U[0] * s + BR_E[0] * e, BR_N[1] + BR_U[1] * s + BR_E[1] * e)


def br_edge_at_y(side, y):
    """Where the bridge's east (+1) or west (-1) edge crosses latitude y."""
    a = br_pt(0, side * BR_W / 2)
    b = br_pt(BR_LEN, side * BR_W / 2)
    t = (y - a[1]) / (b[1] - a[1])
    return (a[0] + (b[0] - a[0]) * t, y)


def br_edge_at_bank(side, bank):
    """Where the bridge's edge meets a bank polyline (bisection on the signed distance)."""
    a = br_pt(0, side * BR_W / 2)
    b = br_pt(BR_LEN, side * BR_W / 2)
    lo, hi = 0.0, 1.0
    f = (lambda t: (a[1] + (b[1] - a[1]) * t) - interp_y(bank, a[0] + (b[0] - a[0]) * t))
    flo = f(lo)
    for _ in range(60):
        m = (lo + hi) / 2
        if (f(m) > 0) == (flo > 0):
            lo = m
        else:
            hi = m
    t = (lo + hi) / 2
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


E_MID = br_edge_at_y(1, (interp_y(NORTH_BANK, -10) + interp_y(SOUTH_BANK, -10)) / 2)
W_MID = br_edge_at_y(-1, E_MID[1])
E_SOUTH = br_edge_at_bank(1, SOUTH_BANK)
W_SOUTH = br_edge_at_bank(-1, SOUTH_BANK)

# The slice: the hand-drawn land outline (it cuts through blocks, so its edges run behind facades, and across the
# streets it closes), then mid-river, round the bridge and the Border Post pocket on the French bank.
SLICE = [
    (-238.0, mid_river(-238)), (-238.0, -42.0), (-128.0, -24.0), (-62.0, 10.0), (-25.0, 40.0), (-22.0, 100.0),
    (30.0, 100.0), (30.0, 148.0), (-62.0, 150.0), (-62.0, 258.0), (-42.0, 300.0), (128.0, 300.0), (136.0, 150.0),
    (80.0, 148.0), (80.0, 92.0), (112.0, 86.0), (98.0, -48.0), (98.0, mid_river(98)), (60.0, mid_river(60)),
    (20.0, mid_river(20)), E_MID, E_SOUTH, (35.0, interp_y(SOUTH_BANK, 35)), (35.0, -252.0), (-90.0, -252.0),
    (-62.0, interp_y(SOUTH_BANK, -62)), W_SOUTH, W_MID, (-100.0, mid_river(-100)), (-170.0, mid_river(-170)),
]
SLICE = [(round(x, 2), round(y, 2)) for x, y in SLICE]
if area(SLICE) < 0:
    SLICE = SLICE[::-1]
# the Border Post pocket (south bank, inside the slice) and its extract (PLAN.md X3)
POCKET = [(35.0, interp_y(SOUTH_BANK, 35)), (35.0, -252.0), (-90.0, -252.0), (-62.0, interp_y(SOUTH_BANK, -62)),
          W_SOUTH, E_SOUTH]
BORDER_POST = (-30.0, -222.0)
# bespoke builds by GRB id: the town hall (Sint-Maartensplein 16, the L-shaped 973 m2 footprint) and the slim
# red-brick turret by the quay (Leiestraat 24, 10.7 m2, 17.7 m in the DSM); the church is found by its points
LANDMARK_OIDS = {7650506: 'town_hall', 7472545: 'turret'}

# lawns (walkable grass): OSM grass and park areas in the slice (the greens west of the church tower, the
# Vrijdagmarkt and bridgehead lawns, the quay lawns)
def _lawns():
    out = []
    sp = MPath(SLICE)
    for f in load('landuse'):
        g = f['geometry']
        if f['properties'].get('kind') not in ('grass', 'park') or g['type'] != 'Polygon':
            continue
        ring = [tuple(p) for p in g['coordinates'][0][:-1]]
        if len(ring) < 3 or abs(area(ring)) > 3000:
            continue
        c = centroid(ring)
        if sp.contains_point(c) and not MPath(RIVER).contains_point(c):
            out.append([(round(x, 2), round(y, 2)) for x, y in ring])
    return out


LAWNS = _lawns()
FOUNTAIN = (30.4, 28.2, 2.45)       # the dry fountain basin on Town Hall Square (OSM water, 18 m2)
# Steenakker's sand-coloured gravel beds with young trees (LANDMARKS.md 3)
BEDS = [[(-4.0, 196.0), (8.0, 196.0), (8.0, 202.0), (-4.0, 202.0)],
        [(16.0, 193.0), (28.0, 193.0), (28.0, 199.0), (16.0, 199.0)],
        [(36.0, 206.0), (48.0, 206.0), (48.0, 212.0), (36.0, 212.0)],
        [(56.0, 214.0), (68.0, 214.0), (68.0, 220.0), (56.0, 220.0)]]
# open ground the street buffers miss: Steenakker between its streets (the OSM area is only its middle), the lawns
EXTRA_PUBLIC = [[(-30.0, 183.0), (64.0, 182.0), (88.0, 218.0), (92.0, 258.0), (-36.0, 258.0)]] + LAWNS

# Callouts (English only, DIRECTION_LOG 26)
CALLOUTS = [
    ('town_hall_square', 'Town Hall Square', (35.0, 42.0)),
    ('church_square', 'Church Square', (-95.0, -95.0)),
    ('market_square', 'Market Square', (26.0, 224.0)),
    ('old_town', 'Old Town', (-60.0, -30.0)),
    ('border_bridge', 'Border Bridge', (-17.0, -154.0)),
    ('border_post', 'Border Post', BORDER_POST),
    ('north_quay', 'North Quay', (-140.0, -168.0)),
]

# ------------------------------------------------------------------------------------------------ raster
XS0, YS0 = -260.0, -270.0
XS1, YS1 = 160.0, 320.0
NX = int(round((XS1 - XS0) / CELL))
NY = int(round((YS1 - YS0) / CELL))
GX = XS0 + (np.arange(NX) + .5) * CELL
GY = YS0 + (np.arange(NY) + .5) * CELL
PX, PY = np.meshgrid(GX, GY)       # [row = y, col = x]


def raster_poly(poly, mask=None, value=True, out=None):
    """Cells whose centre is inside poly (on the window of its bbox)."""
    xs = [p[0] for p in poly]
    ys = [p[1] for p in poly]
    c0 = max(0, int((min(xs) - XS0) / CELL) - 1)
    c1 = min(NX, int((max(xs) - XS0) / CELL) + 2)
    r0 = max(0, int((min(ys) - YS0) / CELL) - 1)
    r1 = min(NY, int((max(ys) - YS0) / CELL) + 2)
    if c1 <= c0 or r1 <= r0:
        return out if out is not None else np.zeros((NY, NX), bool)
    sub = np.stack([PX[r0:r1, c0:c1].ravel(), PY[r0:r1, c0:c1].ravel()], 1)
    inside = MPath(poly).contains_points(sub).reshape(r1 - r0, c1 - c0)
    if out is None:
        out = np.zeros((NY, NX), bool)
    if out.dtype == bool:
        out[r0:r1, c0:c1] |= inside
    else:
        out[r0:r1, c0:c1][inside] = value
    return out


def raster_buffer(line, h, out):
    for a, b in zip(line, line[1:]):
        x0, x1 = min(a[0], b[0]) - h, max(a[0], b[0]) + h
        y0, y1 = min(a[1], b[1]) - h, max(a[1], b[1]) + h
        c0 = max(0, int((x0 - XS0) / CELL))
        c1 = min(NX, int((x1 - XS0) / CELL) + 1)
        r0 = max(0, int((y0 - YS0) / CELL))
        r1 = min(NY, int((y1 - YS0) / CELL) + 1)
        if c1 <= c0 or r1 <= r0:
            continue
        d = seg_dist(PX[r0:r1, c0:c1], PY[r0:r1, c0:c1], a, b)
        out[r0:r1, c0:c1] |= d <= h
    return out


def shift(m, dr, dc, fill=False):
    o = np.full_like(m, fill)
    rs = slice(max(dr, 0), m.shape[0] + min(dr, 0))
    rd = slice(max(-dr, 0), m.shape[0] + min(-dr, 0))
    cs = slice(max(dc, 0), m.shape[1] + min(dc, 0))
    cd = slice(max(-dc, 0), m.shape[1] + min(-dc, 0))
    o[rs, cs] = m[rd, cd]
    return o


def dilate(m, r):
    """Disc dilation by r cells."""
    out = m.copy()
    for dr in range(-r, r + 1):
        for dc in range(-r, r + 1):
            if dr * dr + dc * dc <= r * r + .5 and (dr or dc):
                out |= shift(m, dr, dc)
    return out


def cell_of(x, y):
    return int((y - YS0) / CELL), int((x - XS0) / CELL)


def at(m, x, y, default=False):
    r, c = cell_of(x, y)
    if 0 <= r < NY and 0 <= c < NX:
        return m[r, c]
    return default


# ------------------------------------------------------------------------------------------------ terrain
DTM = json.loads((DATA / 'dtm_4m.json').read_text())
_dtm = np.array(Image.open(DATA / 'dtm_4m.png')).astype(float)
_dtm = DTM['z_min_taw'] + _dtm / 65535 * (DTM['z_max_taw'] - DTM['z_min_taw'])


def _gauss(a, sigma):
    r = int(3 * sigma)
    k = np.exp(-(np.arange(-r, r + 1) ** 2) / (2 * sigma * sigma))
    k /= k.sum()
    p = np.pad(a, r, mode='edge')
    p = np.apply_along_axis(lambda v: np.convolve(v, k, 'valid'), 0, p)
    return np.apply_along_axis(lambda v: np.convolve(v, k, 'valid'), 1, p)


# the works-era river cuts are below the quay: lift the town to at least the quay before smoothing
_dtm_s = _gauss(np.maximum(_dtm, QUAY_TAW), 2.0)


def dtm_taw(x, y):
    """Smoothed DTM (bilinear), TAW."""
    c = (np.asarray(x) - DTM['x0']) / DTM['m_per_px']
    r = (DTM['y1'] - np.asarray(y)) / DTM['m_per_px']
    c0 = np.clip(np.floor(c).astype(int), 0, _dtm_s.shape[1] - 2)
    r0 = np.clip(np.floor(r).astype(int), 0, _dtm_s.shape[0] - 2)
    fc, fr = c - c0, r - r0
    z = (_dtm_s[r0, c0] * (1 - fc) * (1 - fr) + _dtm_s[r0, c0 + 1] * fc * (1 - fr)
         + _dtm_s[r0 + 1, c0] * (1 - fc) * fr + _dtm_s[r0 + 1, c0 + 1] * fc * fr)
    return z


RIVER_PATH = MPath(RIVER)


def bank_distance(x, y):
    """Distance to the north bank polyline (m)."""
    d = np.full(np.shape(x), 1e9)
    for a, b in zip(NORTH_BANK, NORTH_BANK[1:]):
        d = np.minimum(d, seg_dist(np.asarray(x), np.asarray(y), a, b))
    return d


def land_z(x, y):
    """Design z of the ground on land: the smoothed town, easing to the quay level along the north bank."""
    z = dtm_taw(x, y) - Z0
    d = bank_distance(x, y)
    t = np.clip(d / 22.0, 0, 1)
    t = t * t * (3 - 2 * t)
    q = QUAY_TAW - Z0
    return q + (np.maximum(z, q) - q) * t


# ------------------------------------------------------------------------------------------------ build the plan
def main():
    OUT.mkdir(parents=True, exist_ok=True)
    PREVIEW.mkdir(parents=True, exist_ok=True)
    slice_m = raster_poly(SLICE)
    river_m = raster_poly(RIVER)
    water = river_m & slice_m
    # ---------------- buildings
    feats = load('buildings')
    bid = np.full((NY, NX), -1, np.int32)
    blds = []
    for f in feats:
        p = f['properties']
        g = f['geometry']
        ring = g['coordinates'][0] if g['type'] == 'Polygon' else max(
            (poly[0] for poly in g['coordinates']), key=lambda r: abs(area([tuple(q) for q in r])))
        cx, cy = p['centroid']
        if not (XS0 - BACKDROP < cx < XS1 + BACKDROP and YS0 - BACKDROP < cy < YS1 + BACKDROP):
            continue
        poly = simplify_ring(ring)
        if poly is None:
            continue
        main = p.get('grb_type') in ('hoofdgebouw', None)
        blds.append(dict(src=p, poly=poly, main=main, oid=p.get('grb_oidn') or p.get('osm_id') or len(blds)))
    for i, b in enumerate(blds):
        raster_poly(b['poly'], value=i, out=bid)
    building = bid >= 0
    # ---------------- landmarks (bespoke in build_town.py): the town hall, the church
    def owner(x, y):
        r, c = cell_of(x, y)
        return int(bid[r, c])
    landmark_of = {}
    for key, (x, y) in (('church', (-141.0, -89.0)), ('church', (-176.0, -98.0))):
        i = owner(x, y)
        assert i >= 0, key
        landmark_of[i] = key
    for i, b in enumerate(blds):
        if b['oid'] in LANDMARK_OIDS:
            landmark_of[i] = LANDMARK_OIDS[b['oid']]
    assert sorted(set(landmark_of.values())) == ['church', 'town_hall', 'turret'], landmark_of
    # ---------------- public space
    streets = load('streets')
    public = np.zeros((NY, NX), bool)
    sq_lines = []
    for f in streets:
        p = f['properties']
        g = f['geometry']
        hw = p.get('highway')
        if g['type'] == 'Polygon':
            if hw == 'pedestrian' or p.get('name') == 'Steenakker':
                raster_poly([tuple(q) for q in g['coordinates'][0]], out=public)
            continue
        if g['type'] != 'LineString' or p.get('bridge') == 'yes' or hw in ('steps',):
            continue
        line = [tuple(q) for q in g['coordinates']]
        if not any(XS0 - 20 < x < XS1 + 20 and YS0 - 20 < y < YS1 + 20 for x, y in line):
            continue
        ff = p.get('facade_to_facade_m')
        cw = p.get('carriageway_m')
        name = p.get('name') or ''
        if name in ('Sint Maartensplein', 'Vrijdagmarkt', 'Steenakker') and (cw or 0) > 20:
            h = min(cw / 2, 30.0)
            sq_lines.append((name, line, h))
        elif ff and ff < 22:
            h = ff / 2 + .8
        elif cw and cw < 16:
            h = cw / 2 + 2.2
        else:
            h = {'secondary': 7.0, 'tertiary': 6.5, 'residential': 5.5, 'living_street': 3.8, 'service': 3.0,
                 'pedestrian': 4.0, 'footway': 1.6, 'path': 1.6, 'cycleway': 1.8}.get(hw, 3.0)
        raster_buffer(line, h, public)
    for name, line, h in sq_lines:
        raster_buffer(line, h, public)
    # the quay: land between the north bank and the town, 18 m deep
    # round the church (pavements, lawns, the west front) and the whole of Steenakker are open
    for poly in EXTRA_PUBLIC:
        raster_poly(poly, out=public)
    church_cells = np.isin(bid, [i for i, k in landmark_of.items() if k == 'church'])
    public |= dilate(church_cells, 22) & ~building
    quay = ~river_m & (bank_distance(PX, PY) < 18.0) & (PY > np.array([interp_y(SOUTH_BANK, x) for x in GX])[None, :])
    public |= quay
    public |= raster_poly(POCKET)
    public &= ~building & slice_m & ~river_m
    deck = raster_poly(BRIDGE) & slice_m       # over the water
    public |= deck
    # keep what is reachable from Town Hall Square (iterative geodesic dilation on a 1 m sub-grid is enough)
    seed = np.zeros_like(public)
    r, c = cell_of(35.0, 42.0)
    seed[r, c] = True
    reach = seed & public
    for it in range(4000):
        grown = (reach | shift(reach, 1, 0) | shift(reach, -1, 0) | shift(reach, 0, 1) | shift(reach, 0, -1)) & public
        if it % 8 == 0 and grown.sum() == reach.sum():
            break
        reach = grown
    print('public cells', int(public.sum()), 'reachable', int(reach.sum()), 'iterations', it)
    public = reach
    water &= ~deck
    interior = slice_m & ~public & ~water & ~building
    # ---------------- buildings: built / backdrop, edges, heights, styles
    slice_near = dilate(slice_m, 4)
    built, backdrop = [], []
    in_slice = {}
    vals, counts = np.unique(bid[slice_near & building], return_counts=True)
    for v, n in zip(vals, counts):
        in_slice[int(v)] = int(n)
    sp = MPath(SLICE)
    for i, b in enumerate(blds):
        if i in landmark_of:
            if landmark_of[i] in ('town_hall', 'turret'):   # their own facades, on the building generator
                built.append(i)
            continue
        if in_slice.get(i, 0) >= 4:
            built.append(i)
        else:
            cx, cy = centroid(b['poly'])
            d = min(seg_dist(cx, cy, a, q) for a, q in zip(SLICE, SLICE[1:] + SLICE[:1]))
            if d < BACKDROP and not sp.contains_point((cx, cy)) and not RIVER_PATH.contains_point((cx, cy)):
                backdrop.append(i)
    print('buildings built', len(built), 'backdrop', len(backdrop), 'landmarks', len(landmark_of))

    def classify_edge(i, a, q):
        ex, ey = q[0] - a[0], q[1] - a[1]
        L = math.hypot(ex, ey)
        nx, ny = ey / L, -ex / L          # outward for a counter-clockwise ring
        votes = {'street': 0, 'party': 0, 'yard': 0, 'water': 0, 'out': 0}
        for t in (.15, .35, .5, .65, .85):
            px, py = a[0] + ex * t, a[1] + ey * t
            for d in (.75, 1.5):
                sx, sy = px + nx * d, py + ny * d
                r, c = cell_of(sx, sy)
                if not (0 <= r < NY and 0 <= c < NX):
                    votes['out'] += 1
                elif public[r, c]:
                    votes['street'] += 1
                elif bid[r, c] >= 0 and bid[r, c] != i:
                    votes['party'] += 1
                elif water[r, c] or river_m[r, c]:
                    votes['water'] += 1
                elif slice_m[r, c]:
                    votes['yard'] += 1
                else:
                    votes['out'] += 1
        k = max(votes, key=lambda k: (votes[k], k == 'street'))
        if votes['street'] >= 4:
            k = 'street'
        return k, L, (nx, ny)

    SKIN_W = [('red_flemish', 7), ('red_stretcher', 4), ('painted_white', 1), ('painted_bone', 4), ('yellow_flemish', 3),
              ('red_soot', 3), ('render', 6), ('yellow_stained', 2), ('painted_bone_peeling', 2),
              ('render_spalled', 1), ('painted_sage', 1), ('yellow_stretcher', 2)]
    skins = [s for s, w in SKIN_W for _ in range(w)]

    def roof_kind(rgb, k):
        r, g, b = rgb or (90, 90, 110)
        red = r > b + 18 and r > 110
        base = 'pantile' if red else 'slate'
        return base + ('_moss' if k % 3 == 0 else '')

    out_b = []
    shops_wanted = {}
    for i in built:
        b = blds[i]
        p = b['src']
        poly = b['poly']
        edges = []
        for a, q in zip(poly, poly[1:] + poly[:1]):
            kind, L, n = classify_edge(i, a, q)
            edges.append(dict(a=a, b=q, kind=kind, len=round(L, 3)))
        hr = p.get('h_ridge') or 0.0
        hp = p.get('h_p50') or 0.0
        hm = p.get('h_max') or hr
        new = bool(p.get('height_note'))
        if new or hr < 2.5:
            hr, hp = 10.5, 9.0
        if not b['main']:
            storeys = 1
        elif hr < 6.8:
            storeys = 1
        elif hr < 11.9:
            storeys = 2
        elif hr < 15.2:
            storeys = 3
        else:
            storeys = 4
        wall_top = 3.3 + 3.0 * (storeys - 1)
        flat = (hr - hp < .9 and hm - hr < 1.2) or new or not b['main']
        rise = 0.0 if flat else max(1.6, min(hr - wall_top - .6, 7.0))
        k = h32(b['oid'])
        zs = [float(land_z(x, y)) for x, y in poly]
        street_len = sum(e['len'] for e in edges if e['kind'] == 'street')
        out_b.append(dict(
            id=f"b{b['oid']}", poly=poly, edges=edges, main=b['main'], storeys=storeys, wall_top=round(wall_top, 3),
            flat=flat, rise=round(rise, 2), ridge_data=round(hr, 2), base=round(min(zs), 3), top_ground=round(max(zs), 3),
            skin=skins[k % len(skins)], roof=roof_kind(p.get('roof_rgb'), k), k=k % 100000,
            street_len=round(street_len, 2), new=new, centroid=[round(v, 3) for v in centroid(poly)],
            landmark=landmark_of.get(i)))
    # ---------------- blocks (2 m grid labels of building or interior) and enterable shops
    cells = (building | interior) & slice_m
    lab = block_labels(cells)
    per_block = {}
    for B in out_b:
        cx, cy = B['centroid']
        r, c = cell_of(cx, cy)
        blk = int(lab[r // 4, c // 4]) if 0 <= r < NY and 0 <= c < NX else -1
        B['block'] = blk
        per_block.setdefault(blk, []).append(B)
    hot = [(35, 42, 70), (-95, -95, 80), (26, 224, 80), (-10, -40, 60)]
    for blk, bs in per_block.items():
        cands = []
        for B in bs:
            if not B['main'] or B['new'] or B['landmark']:
                continue
            st = [e for e in B['edges'] if e['kind'] == 'street' and 4.3 <= e['len'] <= 9.5]
            if not st:
                continue
            e = max(st, key=lambda e: e['len'])
            room = shop_room(B, e)
            if room is None:
                continue
            cx, cy = B['centroid']
            heat = max(0.0, max(1 - math.hypot(cx - hx, cy - hy) / R for hx, hy, R in hot))
            cands.append((heat * 2 + (h32('shop', B['id']) % 100) / 100, B, e, room))
        cands.sort(key=lambda t: -t[0])
        want = 3 if any(c[0] > 1.0 for c in cands) else 2
        for score, B, e, room in cands[:want]:
            B['shop'] = dict(edge=B['edges'].index(e), room=room)
    nshop = sum(1 for B in out_b if 'shop' in B)
    print('blocks', len(per_block), 'shops', nshop)
    # rooms are public for players: carve them out of the clip
    rooms = np.zeros_like(public)
    for B in out_b:
        if 'shop' in B:
            raster_poly(B['shop']['room']['poly'], out=rooms)
    # the church is walk-in (nave, tower stair, belfry): its own walls, ceilings and clips close it, not the plan's
    for i, k in landmark_of.items():
        if k == 'church':
            rooms |= dilate(raster_poly(blds[i]['poly']), 4)
    # ---------------- garden walls (public | interior boundary where no building stands)
    walls = garden_walls(public, interior)
    # ---------------- player clips: everything in the slice that is neither public, water nor a shop room, a cell
    # back from the public edge (the facades' own walls are the visible boundary)
    clip = slice_m & ~dilate(public | rooms, 1) & ~water & ~dilate(water & ~river_m, 0)
    clip &= ~(river_m)
    rects = rect_cover(clip)
    print('clip rectangles', len(rects))
    # ---------------- terrain heightfield (1 m) over the slice bbox
    xs = [p[0] for p in SLICE]
    ys = [p[1] for p in SLICE]
    tx0, ty0 = math.floor(min(xs)) - 6.0, math.floor(min(ys)) - 6.0
    tnx = int(math.ceil(max(xs) - tx0 + 6)) + 1
    tny = int(math.ceil(max(ys) - ty0 + 6)) + 1
    TX, TY = np.meshgrid(tx0 + np.arange(tnx) * TCELL, ty0 + np.arange(tny) * TCELL)
    tz = land_z(TX, TY)
    inriver = RIVER_PATH.contains_points(np.stack([TX.ravel(), TY.ravel()], 1)).reshape(TX.shape)
    tz = np.where(inriver, WATER_FLOOR, tz)
    # every building stands on its own flat floor (its base): shop rooms and the landmarks' floors are level
    flat_polys = [(B['poly'], B['base']) for B in out_b]
    for i, kind in landmark_of.items():
        poly = blds[i]['poly']
        flat_polys.append((poly, float(min(land_z(x, y) for x, y in poly))))
    tpts = np.stack([TX.ravel(), TY.ravel()], 1)
    for poly, base in flat_polys:
        xs_, ys_ = [q[0] for q in poly], [q[1] for q in poly]
        sel = (TX >= min(xs_) - 1) & (TX <= max(xs_) + 1) & (TY >= min(ys_) - 1) & (TY <= max(ys_) + 1)
        if not sel.any():
            continue
        idx = np.flatnonzero(sel.ravel())
        inside = MPath(poly).contains_points(tpts[idx], radius=.6)
        tz.ravel()[idx[inside]] = base
    # the quay wall is a brush on the bank line: the ground's own step stays behind it (land samples within 1.2 m of
    # the north bank drop to the water floor, under the wall's top)
    near_bank = (~inriver) & (bank_distance(TX, TY) < 1.2)
    tz = np.where(near_bank, WATER_FLOOR, tz)
    terrain = dict(origin=[tx0, ty0], cell=TCELL, nx=tnx, ny=tny, min=float(tz.min()), max=float(tz.max()))
    (OUT / 'terrain.bin').write_bytes(tz.astype('<f4').tobytes())
    # the far ground (visual only): 4 m grid round the slice, the town level, the river floor in the river; class 0
    # water, 1 town, 2 green (the French bank and De Balokken side south of the river)
    fx0, fy0, fx1, fy1 = -420.0, -420.0, 300.0, 440.0
    FXs, FYs = np.meshgrid(np.arange(fx0, fx1 + .1, 4.0), np.arange(fy0, fy1 + .1, 4.0))
    fz = land_z(FXs, FYs)
    finriver = RIVER_PATH.contains_points(np.stack([FXs.ravel(), FYs.ravel()], 1)).reshape(FXs.shape)
    fz = np.where(finriver, WATER_FLOOR, fz)
    south = FYs < np.array([interp_y(SOUTH_BANK, x) for x in FXs[0]])[None, :]
    fcls = np.where(finriver, 0, np.where(south, 2, 1)).astype(np.uint8)
    (OUT / 'far.f32').write_bytes(fz.astype('<f4').tobytes())
    (OUT / 'far_class.u8').write_bytes(fcls.tobytes())
    far = dict(origin=[fx0, fy0], cell=4.0, nx=FXs.shape[1], ny=FXs.shape[0], file='far.f32', classes='far_class.u8')
    # ---------------- hoardings: where the slice outline crosses public space
    hoard = hoardings(public)
    # ---------------- ladders on the north quay (about every 120 m), quay steps by the bridge
    ladders = []
    for x in (-205.0, -110.0, 30.0, 85.0):
        y = interp_y(NORTH_BANK, x)
        a, b = min(NORTH_BANK, key=lambda q: abs(q[0] - x)), None
        # direction of the bank at x
        x0, x1 = x - 2, x + 2
        d = (x1 - x0, interp_y(NORTH_BANK, x1) - interp_y(NORTH_BANK, x0))
        L = math.hypot(*d)
        ladders.append(dict(x=x, y=y, dir=[d[0] / L, d[1] / L]))
    # ---------------- props, then the spawns clear of them (and of the fountain), the extract
    props = make_props(public, water, out_b, street_lines(streets), hoard)
    free = public.copy()
    for p in props + [dict(x=FOUNTAIN[0], y=FOUNTAIN[1])]:
        r, c = cell_of(p['x'], p['y'])
        rr = 8 if p.get('prop', '').startswith(('moving_truck', 'skip', 'rolloff')) else 6
        free[max(0, r - rr):r + rr + 1, max(0, c - rr):c + rr + 1] = False
    spawns = make_spawns(free)
    plan = dict(
        map_id=MAP_ID, title='WERVIK TOWN (WIP)', frame='design metres east X north Y up Z; Bevy = (x, z, -y)',
        note='the real Wervik centre at 1:1 (GRB, OSM, DHMV II; DIRECTION_LOG 26), phase B round 1',
        z0_taw=Z0, water_z=WATER_Z, water_floor=WATER_FLOOR, quay_z=QUAY_TAW - Z0, ceiling=CEIL, kill_z=-14.0,
        slice=[list(p) for p in SLICE], pocket=[list(p) for p in POCKET], bridge=[list(p) for p in BRIDGE],
        bridge_frame=dict(north=list(BR_N), south=list(BR_S), u=list(BR_U), e=list(BR_E), length=BR_LEN, width=BR_W),
        north_bank=[list(p) for p in NORTH_BANK], south_bank=[list(p) for p in SOUTH_BANK],
        river=[[round(x, 2), round(y, 2)] for x, y in clip_rect(RIVER, -420.0, -420.0, 300.0, 440.0)],
        border_post=list(BORDER_POST), callouts=[dict(id=a, name=b, at=list(c)) for a, b, c in CALLOUTS],
        landmarks={k: [dict(poly=blds[i]['poly'], base=round(float(min(land_z(x, y) for x, y in blds[i]['poly'])), 3),
                            ridge=blds[i]['src'].get('h_ridge'), top=blds[i]['src'].get('h_max'))
                       for i, kk in landmark_of.items() if kk == k] for k in set(landmark_of.values())},
        fountain=list(FOUNTAIN), lawns=[[list(p) for p in poly] for poly in LAWNS], beds=[[list(p) for p in poly] for poly in BEDS],
        buildings=out_b,
        backdrop=[dict(id=f"d{blds[i]['oid']}", poly=blds[i]['poly'],
                       h=round(max(3.5, blds[i]['src'].get('h_ridge') or 9.0), 2),
                       base=round(float(land_z(*centroid(blds[i]['poly']))), 3),
                       roof=roof_kind(blds[i]['src'].get('roof_rgb'), h32(blds[i]['oid'])),
                       skin=skins[h32(blds[i]['oid']) % len(skins)]) for i in backdrop if blds[i]['main']],
        walls=walls, hoardings=hoard, ladders=ladders, clip_rects=rects,
        terrain=dict(terrain, file='terrain.bin'), far=far,
        streets=street_lines(streets), squares=square_polys(public),
        spawns=spawns, props=props,
        raster=dict(x0=XS0, y0=YS0, cell=CELL, nx=NX, ny=NY))
    (OUT / 'plan.json').write_text(json.dumps(plan, separators=(',', ':')), encoding='utf-8')
    np.save(OUT / 'public.npy', public)
    draw(plan, public, water, interior, building, clip, rooms)
    print('PLAN written', OUT / 'plan.json')


def block_labels(cells):
    """Connected components of a 2 m downsampling (union-find), -1 outside."""
    h, w = cells.shape[0] // 4, cells.shape[1] // 4
    m = cells[:h * 4, :w * 4].reshape(h, 4, w, 4).any(axis=(1, 3))
    parent = {}

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    idx = np.argwhere(m)
    for r, c in idx:
        parent[(r, c)] = (r, c)
    for r, c in idx:
        for dr, dc in ((1, 0), (0, 1)):
            q = (r + dr, c + dc)
            if q in parent:
                a, b = find((r, c)), find(q)
                if a != b:
                    parent[b] = a
    lab = np.full((h, w), -1, np.int32)
    roots = {}
    for r, c in idx:
        lab[r, c] = roots.setdefault(find((r, c)), len(roots))
    return lab


def shop_room(B, e):
    """The ground-floor room behind a street edge: a rectangle on the edge, inset 0.3 m (walls), as deep as fits in
    the footprint (4.5-8 m)."""
    a, q = e['a'], e['b']
    ex, ey = q[0] - a[0], q[1] - a[1]
    L = math.hypot(ex, ey)
    ux, uy = ex / L, ey / L
    nx, ny = -uy, ux                      # inward for a counter-clockwise ring
    path = MPath(B['poly'])
    best = None
    for depth in (8.0, 7.0, 6.0, 5.0, 4.5):
        pts = []
        ok = True
        for s in np.linspace(.3, L - .3, 7):
            for d in np.linspace(.3, depth, 6):
                p = (a[0] + ux * s + nx * d, a[1] + uy * s + ny * d)
                if not path.contains_point(p, radius=-.05):
                    ok = False
                    break
            if not ok:
                break
        if ok:
            best = depth
            break
    if best is None:
        return None
    corners = [(a[0] + ux * .3 + nx * .3, a[1] + uy * .3 + ny * .3), (a[0] + ux * (L - .3) + nx * .3, a[1] + uy * (L - .3) + ny * .3),
               (a[0] + ux * (L - .3) + nx * best, a[1] + uy * (L - .3) + ny * best),
               (a[0] + ux * .3 + nx * best, a[1] + uy * .3 + ny * best)]
    return dict(poly=[[round(x, 3), round(y, 3)] for x, y in corners], depth=best, width=round(L - .6, 3))


def garden_walls(public, interior):
    """Polylines along the public | interior boundary (contourpy on the mask with buildings masked out), simplified;
    only runs of 1 m or more."""
    import contourpy
    f = np.where(public, 1.0, 0.0)
    mask = ~(public | interior)
    gen = contourpy.contour_generator(GX, GY, np.ma.array(f, mask=mask), line_type='Separate')
    out = []
    for line in gen.lines(.5):
        pts = [tuple(p) for p in line]
        if len(pts) < 2:
            continue
        s = dp(pts, .35)
        Ltot = sum(math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(s, s[1:]))
        if Ltot < 1.0:
            continue
        out.append([[round(x, 3), round(y, 3)] for x, y in s])
    print('garden walls', len(out), 'total m', round(sum(sum(math.hypot(b[0] - a[0], b[1] - a[1]) for a, b in zip(w, w[1:])) for w in out)))
    return out


def rect_cover(m):
    """Axis-aligned rectangles covering the mask: row runs merged downward while identical."""
    rects = []
    open_runs = {}
    for r in range(m.shape[0]):
        row = m[r]
        runs = []
        c = 0
        n = row.shape[0]
        d = np.diff(np.concatenate([[0], row.astype(np.int8), [0]]))
        starts = np.flatnonzero(d == 1)
        ends = np.flatnonzero(d == -1)
        cur = {}
        for s, e in zip(starts, ends):
            key = (int(s), int(e))
            if key in open_runs:
                cur[key] = open_runs.pop(key)
            else:
                cur[key] = r
        for (s, e), r0 in open_runs.items():
            rects.append((s, r0, e, r))
        open_runs = cur
    for (s, e), r0 in open_runs.items():
        rects.append((s, r0, e, m.shape[0]))
    out = []
    for c0, r0, c1, r1 in rects:
        out.append([round(XS0 + c0 * CELL, 3), round(YS0 + r0 * CELL, 3), round(XS0 + c1 * CELL, 3),
                    round(YS0 + r1 * CELL, 3)])
    return out


def hoardings(open_m):
    """Where the slice outline runs over public space or water: (a, b) segments a few cm inside the slice."""
    out = []
    for a, b in zip(SLICE, SLICE[1:] + SLICE[:1]):
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        n = max(2, int(L / .5))
        run = None
        for k in range(n + 1):
            t = k / n
            x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            # probe just inside (the slice is counter-clockwise: inside is to the left)
            ix, iy = x - (b[1] - a[1]) / L * .6, y + (b[0] - a[0]) / L * .6
            on = bool(at(open_m, ix, iy))
            if on and run is None:
                run = (x, y)
            if (not on or k == n) and run is not None:
                if math.hypot(x - run[0], y - run[1]) > 1.5:
                    out.append([[round(run[0], 3), round(run[1], 3)], [round(x, 3), round(y, 3)]])
                run = None
    return out


def street_lines(streets):
    """The centrelines inside the raster with their carriageway width and surface (for the ground build)."""
    out = []
    for f in streets:
        p = f['properties']
        g = f['geometry']
        if g['type'] != 'LineString' or p.get('highway') in ('steps', 'footway', 'path', 'cycleway'):
            continue
        line = [tuple(q) for q in g['coordinates']]
        if not any(XS0 < x < XS1 and YS0 < y < YS1 for x, y in line):
            continue
        cw = p.get('carriageway_m')
        if p.get('bridge') == 'yes':
            continue
        if cw is None or cw > 14:
            cw = {'secondary': 7.0, 'tertiary': 6.5, 'residential': 5.5, 'living_street': 4.0, 'service': 3.5}.get(
                p.get('highway'), 4.0)
        out.append(dict(name=p.get('name'), highway=p.get('highway'), surface=p.get('surface'), width=round(cw, 2),
                        line=[[round(x, 2), round(y, 2)] for x, y in line]))
    return out


def square_polys(public):
    """The squares' paving areas: the public cells inside a hand box per square (raster cells, for the ground)."""
    boxes = {
        'town_hall_square': [(14, 12), (62, 20), (66, 62), (20, 58), (6, 34)],
        'market_square': [(-24, 189), (79, 220), (84, 252), (-23, 253)],
        'church_square': [(-104, -110), (-62, -102), (-56, -80), (-98, -68)],
    }
    out = {}
    for k, poly in boxes.items():
        out[k] = poly
    return out


def make_spawns(public):
    """TDM: team A on Market Square (north), team B on Church Square and the quay (south-west); FFA: both pools plus
    the middle. Each is checked for 2 m of public space round it."""
    clear = public.copy()
    for dr in (-3, 0, 3):
        for dc in (-3, 0, 3):
            clear &= shift(public, dr, dc)
    A = [(10, 230, 200), (30, 240, 190), (55, 228, 200), (0, 205, 180), (40, 205, 200), (60, 214, 210),
         (-12, 225, 180), (20, 215, 190)]
    B = [(-98, -84, 20), (-110, -100, 20), (-84, -96, 30), (-60, -100, 40), (-150, -150, 30), (-120, -158, 20),
         (-180, -170, 20), (-200, -75, 10)]
    M = [(30, 30, 90), (40, 75, 270), (-76, -76, 30), (-30, -110, 0), (-90, -30, 60)]
    out = []
    for team, pts in (('A', A), ('B', B), (None, M)):
        for k, (x, y, yaw) in enumerate(pts):
            best = None
            for rad in np.arange(0, 12, .5):
                for ang in range(0, 360, 30):
                    px, py = x + rad * math.cos(math.radians(ang)), y + rad * math.sin(math.radians(ang))
                    if at(clear, px, py):
                        best = (px, py)
                        break
                if best:
                    break
            if best is None:
                print('SPAWN: no room near', team, x, y)
                continue
            out.append(dict(team=team, x=round(best[0], 2), y=round(best[1], 2), yaw=yaw,
                            z=round(float(land_z(*best)), 3)))
    return out


def clearance(public, r):
    """Public cells with a disc of r metres of public space round them."""
    n = int(math.ceil(r / CELL))
    out = public.copy()
    step = max(1, n // 3)
    for dr in range(-n, n + 1, step):
        for dc in range(-n, n + 1, step):
            if dr * dr + dc * dc <= n * n:
                out &= shift(public, dr, dc)
    return out


def snap(mask, x, y, reach=15.0):
    if at(mask, x, y):
        return x, y
    for rad in np.arange(.5, reach, .5):
        for ang in range(0, 360, 15):
            px, py = x + rad * math.cos(math.radians(ang)), y + rad * math.sin(math.radians(ang))
            if at(mask, px, py):
                return px, py
    return None


def make_props(public, water, blds, streets, hoard):
    """Catalog props: the Border Post, stalled traffic on the bridge, wrecks, bins and trees by hand (each snapped
    to public ground with room for it), cars parked along the streets, and site fences on every hoarding run."""
    clear = {r: clearance(public, r) for r in (.8, 1.6, 2.6, 3.4)}
    size = {'car': 2.6, 'van': 3.4, 'tree': 1.6, 'small': .8}
    rows = [
        # the Border Post pocket (X3): the barrier across the road, the guard hut, blocks, a sign
        ('boom_barrier', 2.0, -210.0, 80, 'small'), ('guard_hut', -14.0, -214.0, 170, 'van'),
        ('concrete_barrier', -4.0, -226.0, 75, 'small'), ('concrete_barrier', 8.0, -228.0, 70, 'small'),
        ('water_barrier', -22.0, -230.0, 330, 'small'), ('road_sign_round', 14.0, -204.0, 160, 'small'),
        ('panel_van_sage', 10.0, -240.0, 170, 'van'),
        # the bridge: stalled traffic and a toppled barrier
        ('panel_van', *br_pt(18, -3.5), 149, 'car'), ('sedan_car_slate', *br_pt(30, 3.2), 329, 'car'),
        ('burnt_car', *br_pt(44, -2.0), 120, 'car'), ('suv_car_cream', *br_pt(56, 3.0), 340, 'car'),
        ('concrete_barrier', *br_pt(64, -4.0), 70, 'small'), ('concrete_barrier', *br_pt(64.5, .5), 50, 'small'),
        ('barricade_furniture', *br_pt(8, 4.5), 20, 'small'),
        # Church Square, the bridgehead and the quay
        ('city_car_open', -76.0, -112.0, 200, 'car'), ('kit_tree_birch_b', -50.0, -112.0, 0, 'tree'),
        ('kit_tree_hazel', -40.0, -104.0, 0, 'tree'), ('kit_tree_birch_b', -205.0, -100.0, 0, 'tree'),
        ('kit_tree_birch_b', -198.0, -88.0, 0, 'tree'), ('bin_bag_heap', -62.0, -88.0, 0, 'small'),
        ('litter_bin', -90.0, -86.0, 0, 'small'), ('rolloff_skip_rubble', -160.0, -165.0, 20, 'car'),
        ('debris_pile', -130.0, -160.0, 0, 'small'), ('skip', -190.0, -180.0, 20, 'car'),
        ('burnt_car', -100.0, -150.0, 30, 'car'), ('tyre_stack', -60.0, -140.0, 0, 'small'),
        ('concrete_barrier', 40.0, -95.0, 30, 'small'), ('debris_pile', 70.0, -78.0, 0, 'small'),
        # Leiestraat, Ooievaarsstraat, Nieuwstraat
        ('barricade_furniture', -40.0, -40.0, 30, 'small'), ('bin_bag_heap', -20.0, -36.0, 0, 'small'),
        ('wheelie_bin_lidded', -95.0, -12.0, 0, 'small'), ('barricade_furniture', -122.0, -45.0, 80, 'small'),
        ('wheelie_bin', -60.0, 4.0, 0, 'small'),
        # Town Hall Square
        ('burnt_car', 46.0, 30.0, 80, 'car'), ('concrete_barrier', 24.0, 44.0, 10, 'small'),
        ('litter_bin', 50.0, 52.0, 0, 'small'), ('kit_tree_hazel', 56.0, 58.0, 0, 'tree'),
        ('kit_tree_birch_b', 64.0, 40.0, 0, 'tree'), ('bin_bag_heap', 30.0, 56.0, 0, 'small'),
        # Vlamingenstraat
        ('skip', 62.0, 132.0, 80, 'car'), ('barricade_furniture', 56.0, 172.0, 10, 'small'),
        # Market Square: young trees in the beds, wrecks, a removal truck, bins
        ('kit_tree_birch_b', 2.0, 199.0, 0, 'tree'), ('kit_tree_birch_b', 22.0, 196.0, 0, 'tree'),
        ('kit_tree_birch_b', 42.0, 209.0, 0, 'tree'), ('kit_tree_birch_b', 62.0, 217.0, 0, 'tree'),
        ('kit_tree_hazel', -10.0, 240.0, 0, 'tree'), ('burnt_car', 24.0, 232.0, 15, 'car'),
        ('moving_truck', 70.0, 200.0, 60, 'van'), ('city_car_open_b', -12.0, 215.0, 300, 'car'),
        ('litter_bin', 10.0, 238.0, 0, 'small'), ('bin_bag_heap', 48.0, 238.0, 0, 'small'),
        ('concrete_barrier', 84.0, 226.0, 120, 'small'), ('rolloff_skip_green', 100.0, 250.0, 60, 'car'),
    ]
    out = []
    for k, (pid, x, y, yaw, kind) in enumerate(rows):
        hit = snap(clear[size[kind]], x, y)
        if hit is None:
            print('PROP: no room for', pid, x, y)
            continue
        x, y = hit
        out.append(dict(prop=pid, id=f'{pid}_{k}', x=round(x, 3), y=round(y, 3), yaw=yaw,
                        z=round(float(land_z(x, y)), 3)))
    # cars parked along the streets, on the right-hand side, where there is room for them (a dozen: a car is 12k
    # triangles and the kit maps draw props at full detail)
    cars = ['sedan_car', 'suv_car', 'city_car', 'sedan_car_sage', 'suv_car_red', 'sedan_car_graphite', 'suv_car_clay',
            'city_car_open', 'sedan_car_slate', 'suv_car_slate', 'pickup_truck_slate', 'panel_van_cream']
    parked = 0
    for st in streets:
        if st['name'] not in ('Leiestraat', 'Vlamingenstraat', 'Pastorijstraat', 'Sint-Medardusstraat', 'Brugstraat',
                              'Steenakker', 'Molenstraat', 'Akademiestraat', None):
            continue
        line = st['line']
        for a, b in zip(line, line[1:]):
            L = math.hypot(b[0] - a[0], b[1] - a[1])
            if L < 1e-6:
                continue
            ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
            t = 5.0
            while t < L - 3:
                side = st['width'] / 2 - 1.1
                px, py = a[0] + ux * t + uy * side, a[1] + uy * t - ux * side
                if parked < 14 and at(clear[1.6], px, py) and not any(math.hypot(px - o['x'], py - o['y']) < 7 for o in out):
                    pid = cars[h32('car', round(px), round(py)) % len(cars)]
                    yaw = (math.degrees(math.atan2(uy, ux)) + 90) % 360
                    out.append(dict(prop=pid, id=f'{pid}_p{parked}', x=round(px, 3), y=round(py, 3),
                                    yaw=round(yaw, 1), z=round(float(land_z(px, py)), 3)))
                    parked += 1
                    t += 34.0 + h32('gap', parked) % 16
                else:
                    t += 2.0
    # the temporary bounds wall: site fences (3.85 m bays) on every hoarding run
    nf = 0
    for (ax, ay), (bx, by) in hoard:
        L = math.hypot(bx - ax, by - ay)
        n = max(1, math.ceil(L / 3.8))
        yaw = math.degrees(math.atan2(by - ay, bx - ax))
        for k in range(n):
            t = (k + .5) / n
            px, py = ax + (bx - ax) * t, ay + (by - ay) * t
            pid = 'site_fence_bay_tarp' if (k + nf) % 3 else 'site_fence_bay'
            out.append(dict(prop=pid, id=f'fence_{nf}', x=round(px, 3), y=round(py, 3), yaw=round(yaw % 360, 1),
                            z=round(float(land_z(px, py)), 3)))
            nf += 1
    print('props', len(out), 'parked cars', parked, 'fence bays', nf)
    return out


def draw(plan, public, water, interior, building, clip, rooms):
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    from matplotlib.patches import Polygon
    img = np.zeros((NY, NX, 3))
    img[...] = (.93, .93, .9)
    img[interior] = (.75, .8, .7)
    img[clip] = (.65, .72, .62)
    img[public] = (1, .95, .85)
    img[water] = (.6, .78, .95)
    img[building] = (.55, .55, .6)
    img[rooms] = (1, .6, .2)
    fig, ax = plt.subplots(figsize=(16, 16 * NY / NX))
    ax.imshow(img, origin='lower', extent=(XS0, XS1, YS0, YS1))
    for B in plan['buildings']:
        for e in B['edges']:
            col = {'street': 'r', 'party': '#888', 'yard': 'g', 'water': 'b', 'out': 'k'}[e['kind']]
            ax.plot([e['a'][0], e['b'][0]], [e['a'][1], e['b'][1]], color=col, lw=.6)
        if 'shop' in B:
            ax.add_patch(Polygon(B['shop']['room']['poly'], fc='orange', ec='k', lw=.5))
    for k, polys in plan['landmarks'].items():
        for poly in polys:
            ax.add_patch(Polygon(poly['poly'], fc='purple', ec='k', alpha=.6))
    for w in plan['walls']:
        xs, ys = zip(*w)
        ax.plot(xs, ys, color='#a03010', lw=1.2)
    for a, b in plan['hoardings']:
        ax.plot([a[0], b[0]], [a[1], b[1]], color='yellow', lw=3)
    ax.add_patch(Polygon(plan['slice'], fc='none', ec='blue', lw=1.5))
    for s in plan['spawns']:
        ax.plot(s['x'], s['y'], 'o', color={'A': 'red', 'B': 'blue', None: 'green'}[s['team']], ms=5)
    for p in plan['props']:
        ax.plot(p['x'], p['y'], 'k+', ms=4)
    for l in plan['ladders']:
        ax.plot(l['x'], l['y'], 'ms', ms=5)
    ax.set_xlim(XS0, XS1)
    ax.set_ylim(YS0, YS1)
    ax.set_aspect('equal')
    fig.tight_layout()
    fig.savefig(PREVIEW / 'plan.png', dpi=120)


if __name__ == '__main__':
    main()
