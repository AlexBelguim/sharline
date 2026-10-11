"""Geometry and collision helpers for the extraction map build (system Python: numpy, scipy).

Everything is in the design frame (metres, x east, y north, z up). Visual meshes go into buckets keyed by
(chunk, material), so the static kit is merged per 128 m chunk and per material; collision volumes are written in the
CollisionDocument schema 1 the game already reads (outward planes `n . p <= d`, vertices, AABB, thickness).
"""
import json
import math
import os

import numpy as np
from scipy.spatial import ConvexHull

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
CHUNK = 128.0
PHYS = {"glass", "wood_thin", "wood_thick", "sheet_metal", "metal_heavy", "drywall", "concrete", "brick", "cladding",
        "foliage_thin", "foliage_dense", "fabric", "plastic", "soil", "grass", "gravel", "sand", "asphalt", "paving",
        "water"}


# ------------------------------------------------------------------ terrain sampling (the game's exact surface)
class Terrain:
    def __init__(self):
        T = json.load(open(os.path.join(GAME, "terrain", "terrain.json"), encoding="utf-8"))
        self.T = T
        self.x0, self.y0 = T["origin"]
        self.cell = T["cell_m"]
        self.nx, self.ny = T["nx"], T["ny"]
        enc = T["height"]
        raw = np.fromfile(os.path.join(GAME, "terrain", "height.bin"), "<u2").reshape(self.ny, self.nx)
        self.hole = raw == enc["hole"]
        self.H = (enc["offset_m"] + raw.astype(np.float64) * enc["scale_m"]).astype(np.float64)
        self.H[self.hole] = np.nan
        self.cover = np.fromfile(os.path.join(GAME, "terrain", "cover.bin"), "u1").reshape(self.ny - 1, self.nx - 1)

    def z(self, x, y):
        """Surface height at design (x, y) (arrays ok): the SW-NE split triangles, as the game collides."""
        x = np.asarray(x, float)
        y = np.asarray(y, float)
        gx = np.clip((x - self.x0) / self.cell, 0, self.nx - 1.000001)
        gy = np.clip((y - self.y0) / self.cell, 0, self.ny - 1.000001)
        i = np.floor(gx).astype(int)
        j = np.floor(gy).astype(int)
        u = gx - i
        v = gy - j
        H = self.H
        h00, h10, h01, h11 = H[j, i], H[j, i + 1], H[j + 1, i], H[j + 1, i + 1]
        a = h00 + (h10 - h00) * u + (h11 - h10) * v
        b = h00 + (h11 - h01) * u + (h01 - h00) * v
        out = np.where(u >= v, a, b)
        return np.where(np.isnan(out), 0.0, out)

    def zmin(self, pts):
        pts = np.asarray(pts, float)
        return float(np.min(self.z(pts[:, 0], pts[:, 1])))

    def zmax(self, pts):
        pts = np.asarray(pts, float)
        return float(np.max(self.z(pts[:, 0], pts[:, 1])))


# ------------------------------------------------------------------ visual mesh buckets
class Buckets:
    def __init__(self):
        self.b = {}
        # --- storage (self-storage, phase B: roll-up doors that move) ---
        # While `group` is set, parts go to a node of their own, `<group>_+00_+00_<material>`, instead of their 128 m
        # chunk: a part the game moves (a locked unit's roll-up door, DESIGN_DELTAS 76).
        self.group = None
        self.groups = {}
        # --- end storage ---

    def add(self, mat, verts, faces, uvs, normals=None, key_xy=None):
        """Adds a mesh part (verts N x 3, faces M x 3 or 4 index lists, uvs N x 2) to its chunk / material bucket.
        Without `normals`, flat per-face normals are made by splitting vertices per face."""
        verts = np.asarray(verts, np.float64)
        uvs = np.asarray(uvs, np.float64)
        if key_xy is None:
            key_xy = verts[:, :2].mean(0)
        ck = (int(math.floor(key_xy[0] / CHUNK)), int(math.floor(key_xy[1] / CHUNK)))
        if self.group:                                   # storage: a moving part's own node
            e = self.groups.setdefault((self.group, mat), dict(v=[], n=[], uv=[], f=[], count=0))
        else:
            e = self.b.setdefault((ck, mat), dict(v=[], n=[], uv=[], f=[], count=0))
        tris = []
        for f in faces:
            for k in range(1, len(f) - 1):
                tris.append((f[0], f[k], f[k + 1]))
        tris = np.asarray(tris, np.int64)
        if normals is None:
            # flat faces: callers pass vertices unique to each polygon (box_uv), so every vertex of a polygon takes
            # that polygon's normal (Newell's method) and the polygon's triangles share them
            nrm = np.zeros_like(verts)
            for f in faces:
                p = verts[list(f)]
                n = np.zeros(3)
                for k in range(len(p)):
                    a, b = p[k], p[(k + 1) % len(p)]
                    n += np.array([(a[1] - b[1]) * (a[2] + b[2]), (a[2] - b[2]) * (a[0] + b[0]), (a[0] - b[0]) * (a[1] + b[1])])
                n /= max(np.linalg.norm(n), 1e-12)
                nrm[list(f)] = n
            normals = nrm
        e["v"].append(verts)
        e["n"].append(np.asarray(normals, np.float64))
        e["uv"].append(uvs)
        e["f"].append(tris + e["count"])
        e["count"] += len(verts)

    def save(self, path):
        out = {}
        names = []
        named = [(f"X_{ck[0]:+03d}_{ck[1]:+03d}_{mat}", e) for (ck, mat), e in sorted(self.b.items())]
        named += [(f"{grp}_+00_+00_{mat}", e) for (grp, mat), e in sorted(self.groups.items())]   # storage
        for name, e in named:
            names.append(name)
            out[name + "|v"] = np.concatenate(e["v"]).astype(np.float32)
            out[name + "|n"] = np.concatenate(e["n"]).astype(np.float32)
            out[name + "|uv"] = np.concatenate(e["uv"]).astype(np.float32)
            out[name + "|f"] = np.concatenate(e["f"]).astype(np.int32)
        out["__names__"] = np.array(names)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        np.savez_compressed(path, **out)
        tris = sum(len(np.concatenate(e["f"])) for _, e in named)
        return len(names), tris


def box_uv(verts, faces, scale):
    """Per-corner UVs by box projection (metres / scale) for flat-shaded parts: returns verts, faces, uvs split per
    face so every face gets its own projection."""
    V, F, UV = [], [], []
    for f in faces:
        p = verts[list(f)]
        n = np.cross(p[1] - p[0], p[2] - p[0])
        ax = int(np.argmax(np.abs(n)))
        a, b = [k for k in range(3) if k != ax]
        base = len(V)
        for q in p:
            V.append(q)
            UV.append((q[a] / scale, q[b] / scale))
        F.append(list(range(base, base + len(f))))
    return np.asarray(V), F, np.asarray(UV)


# ------------------------------------------------------------------ shapes (visual + collision)
def obox_corners(c, size, yaw=0.0):
    """8 corners of an oriented box: centre c (x, y, z0 is the bottom), size (lx, ly, h), yaw (rad) about z."""
    lx, ly, h = size
    cx, cy, z0 = c
    ca, sa = math.cos(yaw), math.sin(yaw)
    out = []
    for z in (z0, z0 + h):
        for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            dx, dy = sx * lx / 2, sy * ly / 2
            out.append((cx + dx * ca - dy * sa, cy + dx * sa + dy * ca, z))
    return np.asarray(out)


BOX_FACES = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]


def prism_corners(poly, z0, z1):
    """A convex polygon (CCW, N x 2) extruded from z0 to z1 (z per vertex allowed)."""
    poly = np.asarray(poly, float)
    n = len(poly)
    z0 = np.broadcast_to(np.asarray(z0, float), (n,))
    z1 = np.broadcast_to(np.asarray(z1, float), (n,))
    bottom = np.column_stack([poly, z0])
    top = np.column_stack([poly, z1])
    verts = np.vstack([bottom, top])
    faces = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))]
    for k in range(n):
        a, b = k, (k + 1) % n
        faces.append((a, b, n + b, n + a))
    return verts, faces


def circle(cx, cy, r, n=16, phase=0.0):
    a = phase + np.arange(n) * 2 * np.pi / n
    return np.column_stack([cx + r * np.cos(a), cy + r * np.sin(a)])


class Collision:
    def __init__(self):
        self.vols = []
        self.names = set()

    def hull(self, name, pts, phys, kind="solid", walkable=True):
        """A convex volume from points (its hull)."""
        assert phys in PHYS, (name, phys)
        pts = np.asarray(pts, float)
        h = ConvexHull(pts)
        planes = []
        for eq in h.equations:
            nrm = eq[:3] / np.linalg.norm(eq[:3])
            d = -eq[3] / np.linalg.norm(eq[:3])
            if not any(np.allclose(nrm, q[:3], atol=1e-6) and abs(d - q[3]) < 1e-5 for q in planes):
                planes.append([*nrm, d])
        verts = pts[h.vertices]
        P = np.asarray(planes)
        spans = [float((verts @ p[:3]).max() - (verts @ p[:3]).min()) for p in P]
        thick = min(spans)
        if thick < 0.005:
            raise ValueError(f"volume {name} thinner than 5 mm")
        base, k = name, 1
        while name in self.names:
            k += 1
            name = f"{base}_{k}"
        self.names.add(name)
        self.vols.append(dict(
            name="COL_" + name, phys=phys, kind=kind, walkable=bool(walkable),
            planes=[[round(float(v), 6) for v in p] for p in P],
            vertices=[[round(float(v), 4) for v in q] for q in verts],
            aabb=dict(min=[round(float(v), 4) for v in verts.min(0)], max=[round(float(v), 4) for v in verts.max(0)]),
            thickness_m=round(thick, 4)))
        return self.vols[-1]

    def write(self, path):
        doc = dict(schema=1, frame="design metres east X north Y up Z", plane_convention="inside: dot(normal,point) <= d",
                   generator="assets/maps/extraction/src/build_map_data.py", volumes=self.vols)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            json.dump(doc, f, separators=(",", ":"))
            f.write("\n")


# ------------------------------------------------------------------ polylines
def resample(P, step):
    P = np.asarray(P, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    if s[-1] < 1e-9:
        return P[:1], np.zeros(1)
    t = np.arange(0.0, s[-1], step)
    if s[-1] - t[-1] > 1e-6:
        t = np.append(t, s[-1])
    return np.column_stack([np.interp(t, s, P[:, 0]), np.interp(t, s, P[:, 1])]), t


def normals2d(P):
    P = np.asarray(P, float)
    d = np.gradient(P, axis=0)
    d /= np.maximum(np.linalg.norm(d, axis=1, keepdims=True), 1e-12)
    return np.column_stack([-d[:, 1], d[:, 0]]), d


def polyline_dist(P, q):
    """Distance from points q (N x 2) to polyline P, and the arc parameter of the nearest point."""
    P = np.asarray(P, float)
    q = np.atleast_2d(np.asarray(q, float))
    a, b = P[:-1], P[1:]
    v = b - a
    L2 = np.maximum((v * v).sum(1), 1e-12)
    best = np.full(len(q), np.inf)
    for k in range(len(a)):
        t = np.clip(((q - a[k]) @ v[k]) / L2[k], 0, 1)
        d = np.linalg.norm(q - (a[k] + np.outer(t, v[k])), axis=1)
        best = np.minimum(best, d)
    return best


def point_in_poly(poly, pts):
    from matplotlib.path import Path as MPath
    return MPath(np.asarray(poly, float)).contains_points(np.atleast_2d(pts))
