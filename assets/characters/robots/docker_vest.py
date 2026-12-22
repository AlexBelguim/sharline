"""The dockers' hi-vis vest: a sheet of cloth hung round the chest, not a plate.

`Vest.sheet` makes a piece of the garment: the cloth's surface (loose round the chest, gathered into folds under the
arms, waving at the hem) as a fine grid, cut along smooth outlines, given a thickness. `Vest.binding` sews a tape round
every cut edge. The weave, seams, stitches, grime and the reflective tape's grain are painted by `docker_sheets.py`.
"""
import math

import bmesh
from mathutils import Vector

import robot_lib as R
from frame_a1 import se

N, M = 120, 40  # grid: round the body, up it
HEM, TOP = 1.088, 1.512
# z, half width, half depth, front
ROWS = [(1.080, 0.127, 0.103, 0.014), (1.140, 0.130, 0.106, 0.016), (1.200, 0.139, 0.112, 0.020), (1.280, 0.158, 0.126, 0.024),
        (1.370, 0.166, 0.128, 0.022), (1.440, 0.153, 0.114, 0.012), (1.485, 0.116, 0.088, 0.005), (1.515, 0.080, 0.068, 0.002)]
ARM = (0.000, 1.372, 0.074, 0.098)  # the armhole: front, up, half sizes


def lerp(rows, z):
    for a, b in zip(rows, rows[1:]):
        if z <= b[0] or b is rows[-1]:
            t = max(0.0, min(1.0, (z - a[0]) / (b[0] - a[0])))
            t = t * t * (3 - 2 * t) * 0.35 + t * 0.65
            return [p + (q - p) * t for p, q in zip(a[1:], b[1:])]


def step(a, b, x):
    t = max(0.0, min(1.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


# Folds: (angle from the front in degrees, z) start and end, half width (m), height (m). Mirrored, a little differently.
FOLDS = [((62, 1.262), (34, 1.140), 0.0075, 0.0070), ((70, 1.250), (52, 1.110), 0.0070, 0.0065), ((84, 1.262), (80, 1.105), 0.0080, 0.0060),
         ((104, 1.255), (118, 1.120), 0.0080, 0.0068), ((116, 1.265), (146, 1.150), 0.0075, 0.0060), ((50, 1.330), (22, 1.290), 0.0065, 0.0042),
         ((38, 1.440), (28, 1.350), 0.0065, 0.0040), ((128, 1.340), (160, 1.300), 0.0070, 0.0045), ((150, 1.430), (164, 1.330), 0.0070, 0.0040),
         ((14, 1.200), (30, 1.120), 0.0060, 0.0045)]


class Vest:
    def __init__(self, seed=0, wide=1.0, opening=((1.09, 0.006), (1.20, 0.006), (1.30, 0.026), (1.42, 0.054), (1.52, 0.066))):
        self.seed, self.wide, self.opening = seed, wide, opening

    def half_open(self, z):
        return lerp([(a, b) for a, b in self.opening], z)[0]

    def fold(self, th, z):
        deg = (math.degrees(th) + 180) % 360 - 180
        sd = 1 if deg >= 0 else -1
        d = 0.0
        for i, ((a0, z0), (a1, z1), w, h) in enumerate(FOLDS):
            j = math.sin(i * 7.3 + sd * 2.1 + self.seed * 3.7)  # neither side, nor two dockers, crease alike
            a0_, a1_ = a0 + 5 * j, a1 - 7 * j
            p = (abs(deg) * 0.00245, z)
            q0, q1 = (a0_ * 0.00245, z0 + 0.008 * j), (a1_ * 0.00245, z1)
            ex, ez = q1[0] - q0[0], q1[1] - q0[1]
            ln = math.hypot(ex, ez)
            t = ((p[0] - q0[0]) * ex + (p[1] - q0[1]) * ez) / ln / ln
            n = ((p[0] - q0[0]) * -ez + (p[1] - q0[1]) * ex) / ln + 0.004 * math.sin(3.2 * t + i)
            fade = step(-0.12, 0.18, t) * step(1.18, 0.55, t)
            wd = w * (0.8 + 0.7 * max(0.0, min(1.0, t)))
            d += h * (1 + 0.3 * j) * fade * (math.exp(-(n / wd) ** 2) - 0.45 * math.exp(-((n - 1.8 * wd) / wd) ** 2))
        s = self.seed * 1.7
        hem = step(1.235, HEM, z)
        d += hem * (0.0052 * math.sin(8 * th + 1.4 * math.sin(2 * th + s) + s) + 0.0024 * math.sin(17 * th + 40 * z + s))
        d += 0.0016 * math.sin(5 * th + 31 * z + s) * math.sin(3 * th - 23 * z)
        return d + 0.004 * hem

    def at(self, th, z, off=0.0):
        """The cloth's surface at the angle `th` (0 front, + to the robot's left) and height `z`, `off` out from it."""
        w, d, f = lerp(ROWS, z)
        c, s = math.cos(th), math.sin(th)
        p = 2.0 / 2.9
        r = self.fold(th, z) + off
        x = w * self.wide * math.copysign(abs(s) ** p, s)
        y = d * self.wide * math.copysign(abs(c) ** p, c)
        n = Vector((s / w, c / d)).normalized()
        lean = step(1.44, TOP, z) * 0.75
        zz = z + (0.0035 * math.sin(5 * th + self.seed) * step(HEM + 0.03, HEM, z)) + r * lean
        return Vector((x + n.x * r, -(y + n.y * r + f), zz))

    def on(self, x, z, off=0.0):
        """The point of the front at `x`."""
        lo, hi = -math.pi / 2, math.pi / 2
        for _ in range(40):
            mid = (lo + hi) / 2
            lo, hi = (mid, hi) if self.at(mid, z).x < x else (lo, mid)
        return self.at(lo, z, off)

    def outline(self, p):
        """Negative on the garment: the front opening, the armholes, the neck."""
        x, f, z = abs(p.x), -p.y, p.z
        g = 0.071 - math.hypot(p.x, p.y)
        if f > 0:
            g = max(g, self.half_open(z) - x)
        if x > 0.06:
            g = max(g, (1.0 - math.hypot((f - ARM[0]) / ARM[2], (z - ARM[1]) / ARM[3])) * 0.08)
        return g

    def surface(self, cuts=(), off=0.0):
        """The grid, cut by the outline and `cuts` (functions of a point, negative on what stays). `off`: a number or a
        function of a point: how far it lies over the cloth."""
        fn = off if callable(off) else (lambda p: off)
        base = [[self.at(2 * math.pi * i / N, HEM + (TOP - HEM) * j / M) for i in range(N)] for j in range(M + 1)]
        pts = [self.at(2 * math.pi * i / N, HEM + (TOP - HEM) * j / M, fn(base[j][i])) for j in range(M + 1) for i in range(N)]
        ref = [q for row in base for q in row]
        tris = []
        for j in range(M):
            for i in range(N):
                a, b, c, d = j * N + i, j * N + (i + 1) % N, (j + 1) * N + (i + 1) % N, (j + 1) * N + i
                tris += [(a, b, c), (a, c, d)] if (i + j) % 2 else [(a, b, d), (b, c, d)]
        for g in (self.outline, *cuts):
            val = [g(q) for q in ref]
            val = [v if abs(v) > 2e-5 else -2e-5 for v in val]
            mid, out = {}, []

            def cross(a, b):
                key = (min(a, b), max(a, b))
                if key not in mid:
                    t = val[a] / (val[a] - val[b])
                    mid[key] = len(pts)
                    pts.append(pts[a].lerp(pts[b], t))
                    ref.append(ref[a].lerp(ref[b], t))
                return mid[key]
            n0 = len(val)
            for tri in tris:
                poly = []
                for a, b in zip(tri, tri[1:] + tri[:1]):
                    if val[a] < 0:
                        poly.append(a)
                    if (val[a] < 0) != (val[b] < 0):
                        poly.append(cross(a, b))
                out += [(poly[0], poly[i], poly[i + 1]) for i in range(1, len(poly) - 1)]
            assert n0 <= len(pts)
            tris = out
        bm = bmesh.new()
        idx = {}
        for t in tris:
            vs = [idx.setdefault(i, None) or idx.__setitem__(i, bm.verts.new(pts[i])) or idx[i] for i in t]
            if len(set(vs)) == 3:
                try:
                    bm.faces.new(vs)
                except ValueError:
                    pass
        bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=0.0006)
        bmesh.ops.dissolve_degenerate(bm, edges=bm.edges[:], dist=1e-5)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        bm.normal_update()
        # outward: away from the body's axis
        if sum((f.calc_center_median().xy.dot(f.normal.xy)) * f.calc_area() for f in bm.faces) < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
            bm.normal_update()
        return bm

    def loops(self, bm):
        """The cut edges as closed or open runs of points."""
        left = {e for e in bm.edges if e.is_boundary}
        runs = []
        while left:
            e = left.pop()
            run = [e.verts[0], e.verts[1]]
            grow = True
            while grow:
                grow = False
                for e2 in run[-1].link_edges:
                    if e2 in left:
                        left.discard(e2)
                        run.append(e2.other_vert(run[-1]))
                        grow = True
                        break
            runs.append(run)
        return runs

    def sheet(self, cuts=(), off=0.0, thick=0.0026):
        """A closed shell: the cloth and its inner face."""
        bm = self.surface(cuts, off)
        outer = bm.faces[:]
        edge = [tuple(e.link_loops[0].vert if k == 0 else e.link_loops[0].link_loop_next.vert for k in (0, 1))
                for e in bm.edges if e.is_boundary]
        inner = {v: bm.verts.new(v.co - v.normal * thick) for v in bm.verts[:]}
        for f in outer:
            bm.faces.new([inner[v] for v in reversed(f.verts)])
        for a, b in edge:
            try:
                bm.faces.new((b, a, inner[a], inner[b]))
            except ValueError:
                pass
        return R._closed(bm)

    def binding(self, half=0.0052, thick=0.0030):
        """The sewn tape folded over every edge of the garment."""
        bm = self.surface()
        out = []
        for run in self.loops(bm):
            closed = run[0] is run[-1]
            pts = [(v.co.copy(), v.normal.copy()) for v in (run[:-1] if closed else run)]
            # even steps, a little smoothing
            keep = [pts[0]]
            for p in pts[1:]:
                if (p[0] - keep[-1][0]).length > 0.0085:
                    keep.append(p)
            n = len(keep)
            if n < 6:
                continue
            co = [p[0] for p in keep]
            for _ in range(2):
                co = [(co[i - 1] + co[i] * 2 + co[(i + 1) % n]) / 4 if closed or 0 < i < n - 1 else co[i] for i in range(n)]
            b2 = bmesh.new()
            rings = []
            for i in range(n):
                a, b = (co[i - 1], co[(i + 1) % n]) if closed else (co[max(i - 1, 0)], co[min(i + 1, n - 1)])
                d = (b - a).normalized()
                nr = (keep[i][1] - d * keep[i][1].dot(d)).normalized()
                sd = d.cross(nr)
                rings.append([b2.verts.new(co[i] - nr * 0.0013 + sd * u + nr * v) for u, v in se(half, thick, 6, 2.2)])
            for i in range(n if closed else n - 1):
                q0, q1 = rings[i], rings[(i + 1) % n]
                for j in range(6):
                    b2.faces.new((q0[j], q0[(j + 1) % 6], q1[(j + 1) % 6], q1[j]))
            if not closed:
                b2.faces.new(rings[0][::-1])
                b2.faces.new(rings[-1])
            out.append(R._closed(b2))
        bm.free()
        return out


def rect(x0, x1, z0, z1, front=None):
    """A cut that keeps a rectangle of the front (or, with front=False, the back; None both) view."""
    def g(p):
        d = max(x0 - p.x, p.x - x1, z0 - p.z, p.z - z1)
        return d if front is None or (p.y < 0) == front else 1.0
    return g


def tape(v0, v1, z0, z1):
    """The reflective tape: two bands up the front and back over the shoulders, one round the body."""
    def g(p):
        up = max(v0 - abs(p.x), abs(p.x) - v1, z0 - p.z, 0.030 - abs(p.y) if p.z < 1.44 else -1.0)
        return min(up, max(z0 - p.z, p.z - z1))
    return g
