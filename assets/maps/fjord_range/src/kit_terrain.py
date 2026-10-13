"""The fjord range's landscape for the art kit (DIRECTION_LOG 37: cliffs and terrain).

- The cliffs: sculpted strata along the art's cliff foot (kit_layout.cliff_foot). Every column climbs a stack of
  rock bands (near-vertical faces of big flat facets, lighter at their top edges) with snowy ledges between them, from
  a snow drift at the foot (it hides the collision's 2 m steps) up to where the face meets the mountainside.
- The outer terrain: one heightfield round the whole site (the mountainside behind the cliffs, the snow slopes south of
  the site, the far shore across the fjord with snow-capped mountains), faceted, its faces snow or rock by slope.
- The site's snow ground: every snow floor slab tessellated, with soft lumps, drifts against the walls, trodden paths
  and a large-scale tint (vertex colours) so no texture repeat shows; flat where lines are painted and people shoot.
- The snow banks (the field's berms, the arena's backstop): wind-shaped mounds on their boxes.
- The water, the shore bank, the shore ice and a few floes.
"""
import math

import numpy as np

import kit_layout as LY
import kitlib as K

# ---------------------------------------------------------------------------------------------- numpy noise


def nhash(i, j, seed):
    i = np.asarray(i, np.int64)
    j = np.asarray(j, np.int64)
    n = (i * 374761393 + j * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0


def nvalue(x, y, seed=0):
    x = np.asarray(x, np.float64)
    y = np.asarray(y, np.float64)
    i, j = np.floor(x), np.floor(y)
    fx, fy = x - i, y - j
    sx, sy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = nhash(i, j, seed), nhash(i + 1, j, seed)
    c, d = nhash(i, j + 1, seed), nhash(i + 1, j + 1, seed)
    top = a + (b - a) * sx
    return top + ((c + (d - c) * sx) - top) * sy


def nfbm(x, y, seed=0, octaves=4):
    tot, amp, norm = 0.0, 1.0, 0.0
    for k in range(octaves):
        tot = tot + nvalue(np.asarray(x) * 2 ** k, np.asarray(y) * 2 ** k, seed + 31 * k) * amp
        norm += amp
        amp *= 0.5
    return tot / norm


def nridged(x, y, seed=0, octaves=5):
    """Ridged noise in 0..1: sharp crests (mountain ridges)."""
    tot, amp, norm, w = 0.0, 1.0, 0.0, 1.0
    for k in range(octaves):
        n = 1.0 - np.abs(2.0 * nvalue(np.asarray(x) * 2 ** k, np.asarray(y) * 2 ** k, seed + 17 * k) - 1.0)
        n = n * n * w
        w = np.clip(n * 1.6, 0.0, 1.0)
        tot = tot + n * amp
        norm += amp
        amp *= 0.5
    return tot / norm


def ramp(v, a, b):
    t = np.clip((np.asarray(v, np.float64) - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def f1(x, seed):
    """Scalar fbm along a line (for per-column numbers)."""
    return float(nfbm(np.array([x]), np.array([0.37 * seed]), seed, 3)[0])


# ---------------------------------------------------------------------------------------------- the cliff foot
FOOT = LY.cliff_foot()
COL_STEP = 2.5


def _foot_columns():
    pts = LY.resample(FOOT, COL_STEP)
    xy = np.array([(p[0], p[1]) for p in pts])
    s = np.array([p[2] for p in pts])
    # left normals (into the rock), smoothed along the foot so the face's insets never cross at the bends
    d = np.gradient(xy, axis=0)
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    n = np.stack([-d[:, 1], d[:, 0]], axis=1)
    sigma = 30.0 / COL_STEP
    k = np.arange(-int(3 * sigma), int(3 * sigma) + 1)
    g = np.exp(-0.5 * (k / sigma) ** 2)
    pad = len(k) // 2
    nn = np.empty_like(n)
    for c in range(2):
        padded = np.concatenate([np.full(pad, n[0, c]), n[:, c], np.full(pad, n[-1, c])])
        nn[:, c] = np.convolve(padded, g / g.sum(), mode="valid")
    nn /= np.linalg.norm(nn, axis=1, keepdims=True)
    return xy, s, nn


COL_XY, COL_S, COL_N = _foot_columns()


def signed_depth(x, y):
    """Signed distance to the cliff foot (positive into the rock), for arrays of points."""
    x = np.asarray(x, np.float64).ravel()
    y = np.asarray(y, np.float64).ravel()
    a = np.array(FOOT[:-1], np.float64)
    b = np.array(FOOT[1:], np.float64)
    ab = b - a
    seg_len2 = (ab ** 2).sum(axis=1)
    seg_n = np.stack([-ab[:, 1], ab[:, 0]], axis=1) / np.sqrt(seg_len2)[:, None]
    # vertex pseudo-normals (the mean of the two segments' normals)
    vn = np.zeros((len(FOOT), 2))
    vn[:-1] += seg_n
    vn[1:] += seg_n
    vn /= np.linalg.norm(vn, axis=1, keepdims=True)
    out = np.empty(len(x))
    for c0 in range(0, len(x), 4096):
        px = x[c0:c0 + 4096, None]
        py = y[c0:c0 + 4096, None]
        t = ((px - a[:, 0]) * ab[:, 0] + (py - a[:, 1]) * ab[:, 1]) / seg_len2
        t = np.clip(t, 0.0, 1.0)
        qx = a[:, 0] + t * ab[:, 0]
        qy = a[:, 1] + t * ab[:, 1]
        dist = np.hypot(px - qx, py - qy)
        best = np.argmin(dist, axis=1)
        rows = np.arange(len(best))
        tb = t[rows, best]
        nx = np.where(tb <= 1e-9, vn[best, 0], np.where(tb >= 1 - 1e-9, vn[best + 1, 0], seg_n[best, 0]))
        ny = np.where(tb <= 1e-9, vn[best, 1], np.where(tb >= 1 - 1e-9, vn[best + 1, 1], seg_n[best, 1]))
        side = (px[:, 0] - qx[rows, best]) * nx + (py[:, 0] - qy[rows, best]) * ny
        out[c0:c0 + 4096] = np.where(side >= 0, 1.0, -1.0) * dist[rows, best]
    return out


# ---------------------------------------------------------------------------------------------- the basin
def shore_x(y):
    """The fjord's west waterline: the site's shore, carried on south of it."""
    y = np.asarray(y, np.float64)
    ys = np.array([p[0] for p in LY.SHORE[:8]])
    xs = np.array([p[1] for p in LY.SHORE[:8]])
    x = np.interp(y, ys, xs)
    return np.where(y < LY.SITE[1], xs[0] + 0.3 * (LY.SITE[1] - y), x)


def far_x(y):
    """The far shore across the fjord: it closes the fjord's head in the south and opens to the north-east."""
    y = np.asarray(y, np.float64)
    x = 470.0 + 70.0 * np.sin(y / 190.0 + 1.0) + 100.0 * (nfbm(y / 140.0, 3.7, 41, 3) - 0.5)
    x = x - np.clip(-150.0 - y, 0.0, None) * 0.75
    return x + np.clip(y - 640.0, 0.0, None) * 1.3


def in_site(x, y):
    x0, y0, x1, y1 = LY.SITE
    return (x >= x0) & (x <= x1) & (y >= y0) & (y <= y1)


def categorize(x, y, d=None):
    """0 = the site's own ground, 1 = water, 2 = land or rock; with the depth into the rock."""
    if d is None:
        d = signed_depth(x, y)
    rock = d > 0.0
    north = y > LY.CLIFF_Y
    water = ~rock & (x < far_x(y)) & ((north & (x > LY.CLIFF_EAST - 1.0)) | (~north & (x > shore_x(y))))
    site = in_site(x, y) & ~rock & ~water
    cat = np.full(x.shape, 2, np.int8)
    cat[water] = 1
    cat[site] = 0
    return cat, d


def land_height(x, y):
    """The land outside the site and the water: rising away from them into hills and snowy mountains."""
    x0, y0, x1, y1 = LY.SITE
    dx = np.maximum(np.maximum(x0 - x, x - x1), 0.0)
    dy = np.maximum(np.maximum(y0 - y, y - y1), 0.0)
    dist_site = np.hypot(dx, dy)
    fx = far_x(y)
    dist_water = np.where(x > fx, x - fx, np.where(y < y0, np.maximum(shore_x(y) - x, 0.0), 1e4))
    dist = np.minimum(dist_site, dist_water)
    base = 0.12 * dist + 0.00055 * dist * dist
    shore_dip = -1.3 * ramp(dist_site - dist_water, -10.0, 10.0) * ramp(dist_site, 0.0, 6.0)
    hills = 14.0 * (nfbm(x / 90.0, y / 90.0, 5) - 0.5) * ramp(dist, 12.0, 90.0)
    mtn = 360.0 * nridged(x / 430.0 + 1.3, y / 430.0 - 0.7, 9) ** 1.5 * ramp(dist, 110.0, 430.0)
    return base + shore_dip + hills + mtn


def rock_height(x, y, d):
    """The mountainside behind the cliffs (unclamped): the cliffs' tops 55-95 m, rising to ridges and peaks."""
    # the cliff tops vary a lot along the faces (45-115 m): buttresses rise, bays sag
    top = np.clip(45.0 + 130.0 * (nfbm(x / 110.0 + 3.0, y / 110.0, 13) - 0.32), 42.0, 118.0)
    cliff = top * ramp(y, -330.0, -170.0)
    h = cliff + 0.30 * d + 10.0 * (nfbm(x / 45.0, y / 45.0, 19) - 0.5)
    h = h + 460.0 * nridged(x / 380.0 + 7.0, y / 380.0, 23) ** 1.4 * ramp(d, 60.0, 360.0)
    # south of the site the cliffs fade into the rising slopes; elsewhere the faces keep their height
    south = ramp(LY.SITE[1] - y, 0.0, 40.0)
    return np.where(south > 0, np.maximum(h, land_height(x, y) * south + h * (1 - south)), h)


# ---------------------------------------------------------------------------------------------- strata
N_BANDS = 34


def _bands():
    z, out = 0.0, []
    for k in range(N_BANDS):
        t = 4.5 + 6.5 * float(nhash(k, 1, 77))
        out.append((z, z + t))
        z += t
    return out


BANDS = _bands()


def knot_noise(s, k, spacing, seed):
    """Piecewise-linear noise along the foot (knots every ~`spacing` m, jittered): the rock's block faces."""
    i = math.floor(s / spacing)
    a = float(nhash(i, k, seed)) - 0.5
    b = float(nhash(i + 1, k, seed)) - 0.5
    t = s / spacing - i
    return a + (b - a) * t


class Column:
    __slots__ = ("x", "y", "s", "n", "kind", "rows", "top", "drift", "hole")


def portal_zone(x, y):
    tx0, _, tx1, _ = LY.TUNNEL
    return abs(y - LY.CLIFF_Y) < 0.5 and tx0 - 5.0 <= x <= tx1 + 5.0


def make_columns():
    cols = []
    for ci, ((x, y), s, n) in enumerate(zip(COL_XY, COL_S, COL_N)):
        c = Column()
        c.x, c.y, c.s, c.n = float(x), float(y), float(s), (float(n[0]), float(n[1]))
        c.kind = "water" if (x >= LY.CLIFF_EAST - 0.05 and y > LY.CLIFF_Y + 0.5) else "land"
        c.hole = abs(y - LY.CLIFF_Y) < 0.5 and LY.TUNNEL[0] - 0.6 <= x <= LY.TUNNEL[2] + 0.6
        portal = portal_zone(x, y)
        if c.kind == "land" and not portal:
            dh = 1.2 + 1.1 * f1(s / 23.0, 7)
            c.drift = [(-1.0, 0.0), (-0.3, 0.10), (0.5, 0.42 * dh), (1.3, 0.85 * dh), (2.0, dh)]
            z0, inset0 = dh - 0.3, 2.2
        elif c.kind == "land":
            c.drift = None
            z0, inset0 = 0.0, 0.3
        else:
            c.drift = None
            z0, inset0 = -3.0, 0.4
        tilt = 6.0 * math.sin(s / 150.0) + 6.0 * (f1(s / 80.0, 3) - 0.5)
        mass = 26.0 * (f1(s / 75.0, 5) - 0.5)
        rows = []  # (z, inset, tag): per band bottom, mid, top (rock), lip, back (snow)
        inset, z = inset0, z0
        for k, (zb, zt) in enumerate(BANDS):
            # each column's band top and mid row jitter a little: irregular facets, not a grid of quads
            top_z = max(zt + tilt + 0.9 * (float(nhash(ci, k, 83)) - 0.5), z + 1.0)
            t = top_z - z
            lean = 0.08 + 0.26 * float(nhash(k, 2, 77)) + (0.5 if float(nhash(k, 6, 77)) > 0.8 else 0.0)
            o = 2.6 * knot_noise(s, k, 6.0 + 8.0 * float(nhash(k, 4, 77)), 91)
            mu = 0.25 + 0.5 * float(nhash(ci, k, 79))
            bulge = 0.7 * (f1(s / 11.0 + 11.0 * k, 29) - 0.5)
            mid_i = inset + lean * t * mu + 0.6 * o + bulge
            top_i = inset + lean * t + o
            rows.append((z, inset, "bottom"))
            rows.append((z + mu * t, mid_i, "mid"))
            rows.append((top_z, top_i, "top"))
            ledge = 8.0 * f1(s / 14.0 + 5.3 * k, 37) - 2.6
            ledge = min(4.5, ledge) if ledge > 0.4 else 0.0
            sh = (0.12 + 0.22 * ledge) if ledge > 0 else 0.0
            rows.append((top_z + 0.6 * sh, top_i + (0.12 if ledge > 0 else 0.0), "lip"))
            rows.append((top_z + sh, top_i + ledge, "back"))
            inset, z = top_i + ledge, top_z + sh
        # the mountainside's massing (buttresses and bays), then never in front of the drift, little overhang
        out, prev = [], None
        for (z, i, tag) in rows:
            i = i + mass * min(1.0, max(0.0, z / 45.0))
            if portal and z < 12.6:
                i = 0.3
            if prev is not None:
                i = max(i, prev[1] - 0.15 * max(0.0, z - prev[0]))
            i = max(i, inset0 if z < 12.6 or not portal else 0.3)
            out.append((z, i, tag))
            prev = (z, i)
        c.rows = out
        cols.append(c)
    # each column's top: the first band top above the mountainside there (plus one band of overlap)
    for c in cols:
        zs = np.array([r[0] for r in c.rows])
        ins = np.array([r[1] for r in c.rows])
        px = c.x + c.n[0] * ins
        py = c.y + c.n[1] * ins
        h = rock_height(px, py, ins)
        above = np.nonzero(zs >= h)[0]
        first = int(above[0]) if len(above) else len(c.rows) - 1
        c.top = min(len(c.rows) - 1, first - first % 5 + 4)  # finish that band and its ledge
    return cols


def zstar_bound(cols, x, y, d):
    """For points in the rock near the cliffs: the face's height at their depth (the terrain stays under it)."""
    out = np.full(x.shape, np.inf)
    near = (d > 0) & (d < 140.0)
    idx = np.nonzero(near)[0]
    if not len(idx):
        return out
    cx = np.array([c.x for c in cols])
    cy = np.array([c.y for c in cols])
    for c0 in range(0, len(idx), 2048):
        ii = idx[c0:c0 + 2048]
        dist = np.hypot(x[ii, None] - cx[None, :], y[ii, None] - cy[None, :])
        nearest = np.argsort(dist, axis=1)[:, :3]
        res = np.full(len(ii), np.inf)
        for col_k in range(3):
            for row, ci in enumerate(nearest[:, col_k]):
                c = cols[ci]
                rows = c.rows[: c.top + 1]
                ins = np.maximum.accumulate(np.array([r[1] for r in rows]))
                zs = np.array([r[0] for r in rows])
                dd = d[ii[row]]
                if dd > ins[-1]:
                    continue
                z = float(np.interp(dd, ins, zs))
                res[row] = min(res[row], z)
        out[ii] = res
    return out


# ---------------------------------------------------------------------------------------------- colours
def rock_col(v, cool=0.0):
    """Painted rock: cool blue-grey; v = value 0..1."""
    return (0.86 * v * (1 - 0.05 * cool), 0.92 * v, min(1.0, 1.0 * v * (1 + 0.04 * cool)), 1.0)


def snow_col(v, blue=0.0):
    return (min(1.0, v * (1 - 0.10 * blue)), min(1.0, v * (1 - 0.04 * blue)), min(1.0, v), 1.0)


def tri_split(acc, mat, a, b, c, d, cols, alt):
    """A quad as two flat triangles (the facets), its diagonal chosen by `alt`."""
    ca, cb, cc, cd = cols
    if alt:
        acc.face(mat, [a, b, c], cols=[ca, cb, cc])
        acc.face(mat, [a, c, d], cols=[ca, cc, cd])
    else:
        acc.face(mat, [a, b, d], cols=[ca, cb, cd])
        acc.face(mat, [b, c, d], cols=[cb, cc, cd])


def area(a, b, c):
    ux, uy, uz = b[0] - a[0], b[1] - a[1], b[2] - a[2]
    vx, vy, vz = c[0] - a[0], c[1] - a[1], c[2] - a[2]
    return 0.5 * math.sqrt((uy * vz - uz * vy) ** 2 + (uz * vx - ux * vz) ** 2 + (ux * vy - uy * vx) ** 2)


# ---------------------------------------------------------------------------------------------- the cliffs
ROCK_V = {"bottom": 0.58, "mid": 0.78, "top": 0.97}


def cliffs(acc, cols):
    for i in range(len(cols) - 1):
        a, b = cols[i], cols[i + 1]
        if math.hypot(b.x - a.x, b.y - a.y) > 3 * COL_STEP:
            continue
        if a.drift and b.drift:
            for r in range(len(a.drift) - 1):
                pa0 = (a.x + a.n[0] * a.drift[r][0], a.y + a.n[1] * a.drift[r][0], a.drift[r][1])
                pb0 = (b.x + b.n[0] * b.drift[r][0], b.y + b.n[1] * b.drift[r][0], b.drift[r][1])
                pa1 = (a.x + a.n[0] * a.drift[r + 1][0], a.y + a.n[1] * a.drift[r + 1][0], a.drift[r + 1][1])
                pb1 = (b.x + b.n[0] * b.drift[r + 1][0], b.y + b.n[1] * b.drift[r + 1][0], b.drift[r + 1][1])
                v0 = 1.0 - 0.05 * r
                v1 = 1.0 - 0.05 * (r + 1)
                ca, cb = snow_col(v0, 0.2 * r), snow_col(v1, 0.2 * (r + 1))
                if a.hole or b.hole:
                    continue
                acc.face("Snow", [pa0, pb0, pb1, pa1], cols=[ca, ca, cb, cb])
        top = max(a.top, b.top)
        cool_a = float(nhash(int(a.s // 9), 0, 5))
        for r in range(top):
            za, ia, tag = a.rows[r]
            za1, ia1, tag1 = a.rows[r + 1]
            zb, ib, _ = b.rows[r]
            zb1, ib1, _ = b.rows[r + 1]
            if (a.hole or b.hole) and max(za1, zb1) < LY.TUNNEL_H + 1.5:
                continue
            p00 = (a.x + a.n[0] * ia, a.y + a.n[1] * ia, za)
            p10 = (b.x + b.n[0] * ib, b.y + b.n[1] * ib, zb)
            p11 = (b.x + b.n[0] * ib1, b.y + b.n[1] * ib1, zb1)
            p01 = (a.x + a.n[0] * ia1, a.y + a.n[1] * ia1, za1)
            if area(p00, p10, p11) + area(p00, p11, p01) < 0.02:
                continue
            ledge = tag1 in ("lip", "back")
            band = r // 5
            tint = 0.92 + 0.12 * float(nhash(band, int(a.s // 11), 3))
            cool = 1.0 if band % 2 else 0.0
            if ledge:
                c0 = snow_col(0.97 if tag1 == "lip" else 1.0, 0.3)
                c1 = snow_col(0.97 if tag1 == "lip" else 0.84, 0.3 if tag1 == "lip" else 1.0)
            else:
                c0 = rock_col(ROCK_V.get(tag, 0.7) * tint, cool + cool_a)
                c1 = rock_col(ROCK_V.get(tag1, 0.7) * tint, cool + cool_a)
            alt = float(nhash(i, r, 61)) > 0.5
            # the rock's strata run along the cliff: u along the foot, v up (every facet, whichever way it faces)
            rep = K.REPEAT["Rock"]
            uv = {id(p00): (a.s / rep, za / rep), id(p10): (b.s / rep, zb / rep), id(p11): (b.s / rep, zb1 / rep),
                  id(p01): (a.s / rep, za1 / rep)}
            if alt:
                tris = (((p00, p10, p11), (c0, c0, c1)), ((p00, p11, p01), (c0, c1, c1)))
            else:
                tris = (((p00, p10, p01), (c0, c0, c1)), ((p10, p11, p01), (c0, c1, c1)))
            for m, (tri, tc) in enumerate(tris):
                # a rock facet that faces up enough holds snow (each triangle by itself: ragged, not blocky)
                up = K.normal(list(tri))[2]
                snowy = ledge or up > 0.6 + 0.25 * float(nhash(i * 2 + m, r, 67))
                if snowy and not ledge:
                    tc = (snow_col(0.95, 0.5),) * 3
                if snowy:
                    acc.face("Snow", list(tri), cols=list(tc))
                else:
                    acc.face("Rock", list(tri), cols=list(tc), uvs=[uv[id(q)] for q in tri])


# ---------------------------------------------------------------------------------------------- outer terrain
GRID = 10.0
DOMAIN = (-760.0, -705.0, 1200.0, 1395.0)  # x0, y0, x1, y1 (y0 on the site's south edge's grid)
NEAR_M = 260.0


def terrain_heights(cols, xs, ys):
    X, Y = np.meshgrid(xs, ys)
    x, y = X.ravel(), Y.ravel()
    cat, d = categorize(x, y)
    h = np.where(cat == 2, land_height(x, y), 0.0)
    rock = d > 0
    if rock.any():
        hr = rock_height(x[rock], y[rock], d[rock])
        h[rock] = hr
    bound = zstar_bound(cols, x, y, d)
    h = np.where(rock, np.minimum(h, bound - 2.0), h)
    h = np.where(cat == 0, -3.0, h)
    h = np.where(cat == 1, -8.0, h)
    return h.reshape(X.shape), cat.reshape(X.shape), d.reshape(X.shape)


def site_distance(x, y):
    x0, y0, x1, y1 = LY.SITE
    return math.hypot(max(x0 - x, 0.0, x - x1), max(y0 - y, 0.0, y - y1))


def outer_terrain(acc, cols):
    x0, y0, x1, y1 = DOMAIN
    xs = np.arange(x0, x1 + 0.1, GRID)
    ys = np.arange(y0, y1 + 0.1, GRID)
    H, C, D = terrain_heights(cols, xs, ys)
    snow_noise = nfbm(*np.meshgrid(xs / 60.0, ys / 60.0), 51)
    big = 256.0
    count = 0
    for j in range(len(ys) - 1):
        for i in range(len(xs) - 1):
            cats = (C[j, i], C[j, i + 1], C[j + 1, i + 1], C[j + 1, i])
            if 2 not in cats:
                continue
            p = [(xs[i], ys[j], H[j, i]), (xs[i + 1], ys[j], H[j, i + 1]), (xs[i + 1], ys[j + 1], H[j + 1, i + 1]),
                 (xs[i], ys[j + 1], H[j + 1, i])]
            if max(q[2] for q in p) < -2.5:
                continue
            # never across the tunnel's mouth (the cliff face and the portal close round it)
            if xs[i + 1] > -12.0 and xs[i] < 12.0 and ys[j + 1] > 298.0 and ys[j] < 330.0:
                continue
            cx, cy = (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2
            near = site_distance(cx, cy) < NEAR_M
            tris = ([p[0], p[1], p[2]], [p[0], p[2], p[3]]) if (i + j) % 2 else ([p[0], p[1], p[3]], [p[1], p[2], p[3]])
            for t in tris:
                nz = K.normal(t)[2]
                zc = sum(q[2] for q in t) / 3.0
                thresh = 0.66 - 0.18 * (snow_noise[j, i] - 0.5) * 2 - 0.12 * min(1.0, max(0.0, (zc - 180.0) / 150.0))
                snow = nz > thresh
                if near:
                    if snow:
                        v = 0.94 + 0.06 * snow_noise[j, i]
                        acc.face("Snow", t, cols=snow_col(v, 0.4 * (1.0 - nz)), cell=big)
                    else:
                        v = 0.62 + 0.3 * nz
                        acc.face("Rock", t, cols=rock_col(v, snow_noise[j, i]), cell=big)
                else:
                    if snow:
                        v = 0.92 + 0.08 * nz
                        col = snow_col(v, 0.5 * (1.0 - nz))
                    else:
                        v = 0.16 + 0.12 * nz + 0.04 * snow_noise[j, i]
                        col = (v * 0.86, v * 0.92, v * 1.12, 1.0)
                    acc.face("Mountain", t, cols=col, cell=big)
                count += 1
    print(f"FJORD terrain: {count} triangles")


# ---------------------------------------------------------------------------------------------- the site's ground
PATHS = [
    # (points, width): where people walk
    ([(30.5, -17.5), (60.0, -17.5), (84.0, -17.5), (84.0, -48.0)], 3.0),          # the east hall to the course
    ([(-24.5, -17.5), (-30.0, -18.5), (-34.0, -20.0)], 2.6),                       # the west hall to the side hall
    ([(-34.0, -22.0), (-34.0, -26.0)], 2.2),                                        # down to the yard
    ([(0.0, 0.5), (0.0, 30.0), (2.0, 120.0), (-1.0, 220.0), (0.0, 300.0)], 2.2),     # downrange to check targets
    ([(-12.0, 1.0), (-12.0, 26.0)], 1.6), ([(12.0, 1.0), (12.0, 26.0)], 1.6),
    ([(29.0, 1.0), (40.0, 6.0), (53.0, 9.0)], 2.4),                                 # deck's end into the arena
    ([(53.0, -18.5), (53.0, -24.0), (60.0, -17.8)], 2.0),                           # the stand's steps
    ([(-21.0, -2.0), (-23.0, 6.0), (-24.0, 20.0)], 2.0),                            # round the deck's west end
    ([(0.0, -60.5), (0.0, -69.0)], 3.0),                                             # the HQ's back to the pad
    ([(31.0, -26.0), (31.0, -60.0), (20.0, -66.0), (0.0, -67.5)], 2.0),             # round the HQ's east side
    ([(-25.0, -23.0), (-26.0, -60.0), (-14.0, -67.0)], 2.0),                         # round its west side
    ([(86.0, -15.0), (100.0, -8.0), (120.0, 0.0), (140.0, 6.0)], 1.8),               # the course's back path
]


def path_factor(x, y, wobble):
    """How trodden the snow is at (x, y): 1 on a path's core, fading out over its edges (`wobble` ~0.8..1.2)."""
    best = 0.0
    for pts, w in PATHS:
        wob = w * wobble
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            if min(ax, bx) - wob > x or max(ax, bx) + wob < x or min(ay, by) - wob > y or max(ay, by) + wob < y:
                continue
            dx, dy = bx - ax, by - ay
            ll = dx * dx + dy * dy
            t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / ll)) if ll else 0.0
            d = math.hypot(x - ax - t * dx, y - ay - t * dy)
            f = 1.0 - min(1.0, max(0.0, (d - 0.35 * wob) / (0.65 * wob)))
            best = max(best, f * f * (3 - 2 * f))
    return best


class WallField:
    """The nearest wall (a solid brush standing on the ground, 1 m or taller) for points of the ground."""

    def __init__(self, brushes):
        self.cell = 8.0
        self.grid = {}
        for b in brushes:
            (x0, y0, z0), (x1, y1, z1) = b["min"], b["max"]
            if b["kind"] not in ("solid", "solid_non_walkable") or b["look"] in ("Invisible", "Water"):
                continue
            if z0 > 0.2 or z1 < 1.0 or b.get("ramp"):
                continue
            r = (x0, y0, x1, y1)
            for i in range(int(math.floor((x0 - 3) / self.cell)), int(math.floor((x1 + 3) / self.cell)) + 1):
                for j in range(int(math.floor((y0 - 3) / self.cell)), int(math.floor((y1 + 3) / self.cell)) + 1):
                    self.grid.setdefault((i, j), []).append(r)

    def dist(self, x, y):
        best = 99.0
        for r in self.grid.get((int(math.floor(x / self.cell)), int(math.floor(y / self.cell))), ()):
            dx = max(r[0] - x, 0.0, x - r[2])
            dy = max(r[1] - y, 0.0, y - r[3])
            best = min(best, math.hypot(dx, dy))
        return best


def flat_weight(x, y):
    """1 where the snow stays flat (lines painted, people shooting), fading to 0 over 3 m."""
    w = 0.0
    for r in LY.FLAT_ZONES:
        dx = max(r[0] - x, 0.0, x - r[2])
        dy = max(r[1] - y, 0.0, y - r[3])
        w = max(w, 1.0 - min(1.0, math.hypot(dx, dy) / 3.0))
    return w


class SnowCover:
    """Where the site's snow floor is (a 0.5 m raster of the snow slabs), and how far each point is from its edge
    (from where it meets a pad, a floor of another kind, the water, the cliffs or the site's edge)."""

    RES = 0.5

    def __init__(self, slabs):
        x0, y0, x1, y1 = LY.SITE
        self.x0, self.y0 = x0, y0
        nx, ny = int((x1 - x0) / self.RES) + 1, int((y1 - y0) / self.RES) + 1
        m = np.zeros((ny, nx), bool)
        for (a, b, c, d) in slabs:
            i0, i1 = int(round((a - x0) / self.RES)), int(round((c - x0) / self.RES))
            j0, j1 = int(round((b - y0) / self.RES)), int(round((d - y0) / self.RES))
            m[j0:j1, i0:i1] = True
        # distance to the nearest uncovered cell, in cells, up to 5 (a few erosions)
        dist = np.zeros(m.shape, np.float32)
        cur = m.copy()
        for k in range(1, 6):
            dist[cur] = k
            nxt = cur.copy()
            nxt[1:, :] &= cur[:-1, :]
            nxt[:-1, :] &= cur[1:, :]
            nxt[:, 1:] &= cur[:, :-1]
            nxt[:, :-1] &= cur[:, 1:]
            nxt[0, :] = nxt[-1, :] = False
            nxt[:, 0] = nxt[:, -1] = False
            cur = nxt
        self.dist = dist

    def edge_m(self, x, y):
        """Metres to the snow's edge (0 on it, up to 2.5)."""
        i = (x - self.x0) / self.RES
        j = (y - self.y0) / self.RES
        best = 99.0
        for jj in (int(np.floor(j - 0.5)), int(np.ceil(j - 0.5))):
            for ii in (int(np.floor(i - 0.5)), int(np.ceil(i - 0.5))):
                if 0 <= jj < self.dist.shape[0] and 0 <= ii < self.dist.shape[1]:
                    best = min(best, float(self.dist[jj, ii]))
                else:
                    best = 0.0
        return max(0.0, best - 1.0) * self.RES


def slab_lines(slabs):
    """Every slab's corner coordinates, by the line they sit on: a slab's grid takes its neighbours' corners on its
    own edges too, so neighbouring grids share every edge vertex (no T-junctions, no cracks)."""
    xs_on_y, ys_on_x = {}, {}
    for (a, b, c, d) in slabs:
        for yy in (b, d):
            xs_on_y.setdefault(round(yy, 3), []).extend([a, c])
        for xx in (a, c):
            ys_on_x.setdefault(round(xx, 3), []).extend([b, d])
    return xs_on_y, ys_on_x


def snow_ground(acc, slabs, walls):
    """Each snow floor slab as a smooth grid: lumps, wall drifts, trodden paths, a tint that never repeats. The lumps
    run on across slabs (their edges share vertices) and only fade where the snow meets something else."""
    tris = 0
    cover = SnowCover(slabs)
    xs_on_y, ys_on_x = slab_lines(slabs)
    for (x0, y0, x1, y1) in slabs:
        extra_x = [v for yy in (y0, y1) for v in xs_on_y.get(round(yy, 3), []) if x0 + 0.05 < v < x1 - 0.05]
        extra_y = [v for xx in (x0, x1) for v in ys_on_x.get(round(xx, 3), []) if y0 + 0.05 < v < y1 - 0.05]
        xs = sorted(set([x0, x1] + extra_x + [v for v in np.arange(math.ceil(x0 / 2.0) * 2.0, x1, 2.0)
                                              if x0 + 0.05 < v < x1 - 0.05]))
        ys = sorted(set([y0, y1] + extra_y + [v for v in np.arange(math.ceil(y0 / 2.0) * 2.0, y1, 2.0)
                                              if y0 + 0.05 < v < y1 - 0.05]))
        X, Y = np.meshgrid(np.array(xs), np.array(ys))
        lump = 0.05 * nfbm(X / 5.0, Y / 5.0, 71, 3) + 0.05 * nfbm(X / 23.0, Y / 23.0, 72, 2)
        macro = nfbm(X / 45.0, Y / 45.0, 73, 3)
        cool = nfbm(X / 28.0 + 9.0, Y / 28.0, 74, 2)
        wobble = 0.8 + 0.4 * nvalue(X / 7.0, Y / 7.0, 3)
        grid_pts = []
        for j, y in enumerate(ys):
            row = []
            for i, x in enumerate(xs):
                fe = min(1.0, cover.edge_m(x, y) / 1.5)
                pf = path_factor(x, y, float(wobble[j, i]))
                fw = flat_weight(x, y)
                wd = walls.dist(x, y)
                drift = 0.22 * max(0.0, 1.0 - wd / 1.8) ** 1.5 if wd < 1.8 else 0.0
                z = (float(lump[j, i]) * (1.0 - pf) * (1.0 - fw) + drift * (1.0 - fw) * (1.0 - pf)) * fe
                v = 0.86 + 0.17 * float(macro[j, i]) - 0.16 * pf - (0.14 * (1.0 - wd / 0.5) if wd < 0.5 else 0.0)
                blue = 0.8 * float(cool[j, i]) + 1.2 * pf
                row.append(((x, y, z), snow_col(v, blue)))
            grid_pts.append(row)
        acc.grid("Snow", grid_pts)
        tris += 2 * (len(xs) - 1) * (len(ys) - 1)
    print(f"FJORD snow ground: {len(slabs)} slabs, {tris} triangles")


# ---------------------------------------------------------------------------------------------- snow banks
def snow_bank(acc, x0, y0, x1, y1, h, seed, toe_sides=("w", "e", "s", "n")):
    """A wind-shaped snow mound on a snow box: flat-topped at its height (people stand on it), shoulders rounded a
    little inside the box, a low drift toe round its foot, its sides lumpy (a few cm out of the box at most)."""
    long_x = (x1 - x0) >= (y1 - y0)
    length = (x1 - x0) if long_x else (y1 - y0)
    width = (y1 - y0) if long_x else (x1 - x0)
    n = max(2, int(length / 2.5))
    # cross-section (offset from the box's side, z) from one side's toe over the top to the other's
    def section(u, side):
        # the side carved inward by the wind (inside the box: nobody stands there), a cornice lip at the top, a low
        # toe outside it
        r = float(nvalue(np.array([u / 6.0]), np.array([side * 3.1 + seed]), seed + 5))
        q = float(nvalue(np.array([u / 3.5 + 7.0]), np.array([side * 1.7 + seed]), seed + 9))
        toe = 0.5 + 0.5 * r
        if h < 2.5:
            return [(-toe - 0.3, 0.0), (-0.3, 0.25 + 0.1 * r), (0.15 * q, 0.6 * h), (0.0, h - 0.25), (0.3, h - 0.04)]
        scoop = 0.35 + 0.75 * q
        return [(-toe - 0.3, 0.0), (-0.25, 0.3 + 0.1 * r), (scoop, 0.35 * h), (0.6 * scoop + 0.1, 0.72 * h),
                (-0.04, h - 0.35), (0.35, h - 0.05)]
    rows = []
    for k in range(n + 1):
        u = length * k / n
        sa = section(u, 0)
        sb = section(u, 1)
        prof = [(o, z) for (o, z) in sa] + [(width - o, z) for (o, z) in reversed(sb)]
        top_lump = 0.06 * float(nvalue(np.array([u / 4.0]), np.array([seed * 1.7]), seed))
        prof = [(o, z + (top_lump if z > h - 0.1 else 0.0)) for (o, z) in prof]
        pts = []
        for (o, z) in prof:
            if long_x:
                pts.append((x0 + u, y0 + o, z))
            else:
                pts.append((x0 + o, y0 + u, z))
        rows.append(pts)
    for k in range(n):
        a, b = rows[k], rows[k + 1]
        for m in range(len(a) - 1):
            za = (a[m][2] + a[m + 1][2]) / 2
            v = 0.86 + 0.14 * min(1.0, za / max(h, 0.1))
            c = snow_col(v, 0.6 * (1 - za / max(h, 0.1)))
            quad = [a[m], b[m], b[m + 1], a[m + 1]] if long_x else [a[m], a[m + 1], b[m + 1], b[m]]
            acc.face("Snow", quad, cols=c)
    # the ends
    for pts, flip in ((rows[0], True), (rows[-1], False)):
        poly = list(reversed(pts)) if flip == long_x else pts
        acc.face("Snow", poly, cols=snow_col(0.9, 0.4))


# ---------------------------------------------------------------------------------------------- water and ice
def water(acc):
    # the site's water: one quad per shore band east of the steps; outside the site, a grid of big quads
    ys = np.arange(LY.SITE[1], LY.SITE[3] + 0.1, 4.0)
    for ya, yb in zip(ys, ys[1:]):
        xa, xb = float(shore_x(ya)), float(shore_x(yb))
        if ya >= LY.CLIFF_Y:
            xa = xb = LY.CLIFF_EAST
        acc.face("Water", [(xa, ya, LY.WATER_Z), (LY.SITE[2], ya, LY.WATER_Z), (LY.SITE[2], yb, LY.WATER_Z),
                           (xb, yb, LY.WATER_Z)], uvs=[(0, 0), (1, 0), (1, 1), (0, 1)])
    step = 200.0
    for x in np.arange(-40.0, 1400.0, step):
        for y in np.arange(-505.0, 1600.0, step):
            cx0, cy0, cx1, cy1 = x, y, x + step, y + step
            s = LY.SITE
            # cut the site's rectangle out (its water is drawn above)
            pieces = [(cx0, cy0, cx1, cy1)]
            if cx1 > s[0] and cx0 < s[2] and cy1 > s[1] and cy0 < s[3]:
                pieces = []
                if cy0 < s[1]:
                    pieces.append((cx0, cy0, cx1, s[1]))
                if cy1 > s[3]:
                    pieces.append((cx0, s[3], cx1, cy1))
                if cx0 < s[0]:
                    pieces.append((cx0, max(cy0, s[1]), s[0], min(cy1, s[3])))
                if cx1 > s[2]:
                    pieces.append((s[2], max(cy0, s[1]), cx1, min(cy1, s[3])))
            for (a0, b0, a1, b1) in pieces:
                if a1 - a0 < 0.1 or b1 - b0 < 0.1:
                    continue
                acc.face("Water", [(a0, b0, LY.WATER_Z), (a1, b0, LY.WATER_Z), (a1, b1, LY.WATER_Z),
                                   (a0, b1, LY.WATER_Z)], uvs=[(0, 0), (1, 0), (1, 1), (0, 1)], cell=512.0)


def shore(acc):
    """The site's shore: a snow bank down to the waterline over the collision's steps, a band of shore ice."""
    ys = np.arange(LY.SITE[1], LY.CLIFF_Y + 0.1, 2.0)
    for ya, yb in zip(ys, ys[1:]):
        xa, xb = float(shore_x(ya)), float(shore_x(yb))
        na = float(nvalue(np.array([ya / 9.0]), np.array([0.5]), 81))
        nb = float(nvalue(np.array([yb / 9.0]), np.array([0.5]), 81))
        # bank: from 1.6 m inland (on the ground, a few cm up) down past the steps under the water
        # (the collision's steps zigzag up to 1.3 m either side of the line: the bank's flat top covers them)
        ha, hb = 0.04 + 0.04 * na, 0.04 + 0.04 * nb
        acc.face("Snow", [(xa - 1.7, ya, 0.0), (xa - 1.3, ya, ha), (xb - 1.3, yb, hb), (xb - 1.7, yb, 0.0)],
                 cols=snow_col(0.97, 0.3))
        acc.face("Snow", [(xa - 1.3, ya, ha), (xa + 1.35, ya, ha * 0.8), (xb + 1.35, yb, hb * 0.8), (xb - 1.3, yb, hb)],
                 cols=snow_col(0.98, 0.3))
        acc.face("Snow", [(xa + 1.35, ya, ha * 0.8), (xa + 2.7, ya, LY.WATER_Z - 0.25), (xb + 2.7, yb, LY.WATER_Z - 0.25),
                          (xb + 1.35, yb, hb * 0.8)],
                 cols=[snow_col(0.95, 0.4), snow_col(0.78, 1.2), snow_col(0.78, 1.2), snow_col(0.95, 0.4)])
        wa = 2.5 + 4.0 * na
        wb = 2.5 + 4.0 * nb
        acc.face("Ice", [(xa + 2.2, ya, LY.WATER_Z + 0.03), (xa + 2.2 + wa, ya, LY.WATER_Z + 0.03),
                         (xb + 2.2 + wb, yb, LY.WATER_Z + 0.03), (xb + 2.2, yb, LY.WATER_Z + 0.03)])
    # floes: flat pale plates scattered on the open water near the shores
    rng = np.random.default_rng(1207)
    placed = 0
    while placed < 70:
        y = float(rng.uniform(-420.0, 900.0))
        side = rng.uniform() < 0.55
        xw = float(shore_x(y)) if y < LY.CLIFF_Y else LY.CLIFF_EAST + 2.0
        xf = float(far_x(y))
        if xf - xw < 60:
            continue
        x = float(xw + rng.uniform(8.0, 70.0)) if side else float(xf - rng.uniform(10.0, 80.0))
        if in_site(np.array([x]), np.array([y]))[0] and x < LY.SITE[2] and x < float(shore_x(y)) + 6.0:
            continue
        r = float(rng.uniform(1.5, 6.0))
        k = int(rng.integers(5, 8))
        pts = []
        for m in range(k):
            a = 2 * math.pi * m / k + float(rng.uniform(-0.25, 0.25))
            rr = r * float(rng.uniform(0.7, 1.15))
            pts.append((x + rr * math.cos(a), y + rr * math.sin(a), LY.WATER_Z + 0.06))
        acc.face("Ice", pts, cell=512.0)
        placed += 1
