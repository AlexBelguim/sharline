"""Plan geometry for the Wervik town build (pure Python, no Blender): ear clipping, splitting triangles along lines,
merging triangles into convex pieces, roof profiles over a footprint, and the mesh buckets the build joins per LOD
cell and material.
"""
import math


def area2(poly):
    a = 0.0
    n = len(poly)
    for i in range(n):
        x0, y0 = poly[i][0], poly[i][1]
        x1, y1 = poly[(i + 1) % n][0], poly[(i + 1) % n][1]
        a += x0 * y1 - x1 * y0
    return a / 2


def _cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def _in_tri(p, a, b, c):
    d1, d2, d3 = _cross(a, b, p), _cross(b, c, p), _cross(c, a, p)
    return d1 >= -1e-12 and d2 >= -1e-12 and d3 >= -1e-12


def earclip(poly):
    """Triangles (index triples) of a simple polygon (any orientation), counter-clockwise."""
    n = len(poly)
    if n < 3:
        return []
    idx = list(range(n))
    if area2(poly) < 0:
        idx.reverse()
    tris = []
    guard = 0
    while len(idx) > 3 and guard < 10 * n * n:
        guard += 1
        m = len(idx)
        cut = False
        for k in range(m):
            i0, i1, i2 = idx[(k - 1) % m], idx[k], idx[(k + 1) % m]
            a, b, c = poly[i0], poly[i1], poly[i2]
            if _cross(a, b, c) <= 1e-10:
                continue
            if any(_in_tri(poly[j], a, b, c) for j in idx if j not in (i0, i1, i2)
                   and poly[j] not in (a, b, c)):
                continue
            tris.append((i0, i1, i2))
            idx.pop(k)
            cut = True
            break
        if not cut:   # degenerate remainder: fan it
            break
    if len(idx) >= 3:
        for k in range(1, len(idx) - 1):
            tris.append((idx[0], idx[k], idx[k + 1]))
    return tris


def split_tri_by_line(tri, n, c):
    """Split a triangle (3 points (x, y)) by the line n . p = c: a list of triangles, none crossing it."""
    d = [n[0] * p[0] + n[1] * p[1] - c for p in tri]
    pos = [i for i in range(3) if d[i] > 1e-7]
    neg = [i for i in range(3) if d[i] < -1e-7]
    if not pos or not neg:
        return [tri]

    def cut(i, j):
        t = d[i] / (d[i] - d[j])
        a, b = tri[i], tri[j]
        return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
    zero = [i for i in range(3) if i not in pos and i not in neg]
    if zero:   # one vertex on the line: two triangles
        z = zero[0]
        p, q = pos[0], neg[0]
        m = cut(p, q)
        order = [z, p, q] if (z + 1) % 3 == p else [z, q, p]
        a, b, cc = (tri[i] for i in order)
        return [(a, b, m), (a, m, cc)]
    lone = pos[0] if len(pos) == 1 else neg[0]
    i1, i2 = (lone + 1) % 3, (lone + 2) % 3
    m1, m2 = cut(lone, i1), cut(lone, i2)
    a, b, cc = tri[lone], tri[i1], tri[i2]
    return [(a, m1, m2), (m1, b, cc), (m1, cc, m2)]


def convex(poly):
    n = len(poly)
    for i in range(n):
        if _cross(poly[i], poly[(i + 1) % n], poly[(i + 2) % n]) < -1e-9:
            return False
    return True


def merge_convex(tris):
    """Greedy merge of counter-clockwise triangles that share an edge, while the union stays convex."""
    polys = [list(t) for t in tris]
    changed = True
    while changed:
        changed = False
        for i in range(len(polys)):
            for j in range(i + 1, len(polys)):
                A, B = polys[i], polys[j]
                for ia in range(len(A)):
                    a0, a1 = A[ia], A[(ia + 1) % len(A)]
                    for ib in range(len(B)):
                        b0, b1 = B[ib], B[(ib + 1) % len(B)]
                        if _close(a0, b1) and _close(a1, b0):
                            # A from a1 round to a0, then B from b1 (= a0) round to b0 (= a1)
                            ra = A[(ia + 1):] + A[:(ia + 1)]          # starts at a1, ends at a0
                            rb = B[(ib + 1):] + B[:(ib + 1)]          # starts at b1 (= a0), ends at b0 (= a1)
                            merged = ra[:-1] + rb[:-1]
                            merged = _dedupe(merged)
                            if len(merged) >= 3 and convex(merged) and abs(area2(merged)) > 1e-9:
                                polys[i] = merged
                                polys.pop(j)
                                changed = True
                            break
                    if changed:
                        break
                if changed:
                    break
            if changed:
                break
    return polys


def _close(a, b, eps=1e-6):
    return abs(a[0] - b[0]) < eps and abs(a[1] - b[1]) < eps


def _dedupe(poly):
    out = []
    for p in poly:
        if not out or not _close(out[-1], p):
            out.append(p)
    if len(out) > 1 and _close(out[0], out[-1]):
        out.pop()
    # drop collinear points
    k = 0
    while len(out) > 3 and k < len(out):
        a, b, c = out[k - 1], out[k], out[(k + 1) % len(out)]
        if abs(_cross(a, b, c)) < 1e-9:
            out.pop(k)
        else:
            k += 1
    return out


class Roof:
    """The roof over a footprint: eaves at height E along the edges parallel to the axis u, slopes of 45 degrees up
    to a ridge (or a flat top once the rise is reached). z(p) = E + min(R, d - d0, d1 - d), d the inward distance
    across the axis. R = 0: a flat roof at E."""

    def __init__(self, poly, u, E, R):
        self.u = u
        self.n = (-u[1], u[0])            # across the axis
        ds = [p[0] * self.n[0] + p[1] * self.n[1] for p in poly]
        self.d0, self.d1 = min(ds), max(ds)
        self.E = E
        D = self.d1 - self.d0
        self.R = max(0.0, min(R, D / 2))

    def z(self, p):
        d = p[0] * self.n[0] + p[1] * self.n[1]
        return self.E + max(0.0, min(self.R, d - self.d0, self.d1 - d))

    def breaks(self):
        """The lines (n, c) where the roof folds."""
        if self.R <= 1e-6:
            return []
        D = self.d1 - self.d0
        if self.R >= D / 2 - 1e-6:
            return [(self.n, (self.d0 + self.d1) / 2)]
        return [(self.n, self.d0 + self.R), (self.n, self.d1 - self.R)]

    def triangles(self, poly):
        """The roof surface: (a, b, c) triangles in plan, each on one plane (counter-clockwise)."""
        tris = [tuple(poly[i] for i in t) for t in earclip(poly)]
        for n, c in self.breaks():
            out = []
            for t in tris:
                out += split_tri_by_line(t, n, c)
            tris = out
        return [t for t in tris if abs(_cross(t[0], t[1], t[2])) > 1e-7]

    def plane_of(self, tri):
        """0 front slope, 1 flat top, 2 back slope (by the centroid)."""
        cx = sum(p[0] for p in tri) / 3
        cy = sum(p[1] for p in tri) / 3
        d = cx * self.n[0] + cy * self.n[1]
        if self.R <= 1e-6:
            return 1
        a, b = d - self.d0, self.d1 - d
        if a < self.R - 1e-6 and a <= b:
            return 0
        if b < self.R - 1e-6:
            return 2
        return 1

    def edge_profile(self, a, b):
        """The roof's height along the wall a -> b: [(t, z)] with the folds in between."""
        pts = [(0.0, self.z(a)), (1.0, self.z(b))]
        for n, c in self.breaks():
            da = a[0] * n[0] + a[1] * n[1] - c
            db = b[0] * n[0] + b[1] * n[1] - c
            if da * db < -1e-12:
                t = da / (da - db)
                p = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                pts.append((t, self.z(p)))
        return sorted(pts)


class Bucket:
    """Raw geometry for one joined mesh: vertices, polygons (vertex index lists), per-corner UVs and colours."""

    def __init__(self):
        self.v = []
        self.f = []
        self.uv = []
        self.col = []
        self.kit = []        # (mesh datablock, world matrix) kit pieces appended at join time

    def poly(self, pts, uvs=None, col=None):
        if len(pts) < 3:
            return
        i0 = len(self.v)
        self.v.extend(pts)
        self.f.append(list(range(i0, i0 + len(pts))))
        self.uv.append(uvs or [(0.0, 0.0)] * len(pts))
        self.col.append(col)
