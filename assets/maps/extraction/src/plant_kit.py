"""Art-pass parts for the water treatment plant (plant.py): round tubes, pipes with bends and bands, chamfered boxes,
decals on walls, water and ground, weed tufts, frames and sills for openings, door leaves, downpipes, louvres,
glazing grids and small coloured parts.

Everything here is visual only unless a function says otherwise, and emits through build_map_data's buckets (`g.B`)
and shape emitters, so it lands in the same static kit as the rest of the plant. `g` is set by plant.build().
Textures: paint_plant.py (decals, weeds, palette, grating, signs ...).
"""
import math

import numpy as np

g = None                  # the build_map_data module

UP = np.array([0.0, 0.0, 1.0])
DECALS = {name: (r, c) for r, row in enumerate(
    [["rust0", "rust1", "rust2", "rust3"], ["soot0", "soot1", "grime0", "grime1"],
     ["oil", "crack", "tyres", "patch"], ["puddle", "litter", "scum", "algae"]]) for c, name in enumerate(row)}
WEEDS = ["grass", "grass2", "grass3", "grass4", "dry", "dry2", "rosette", "rosette2",
         "seed", "seed2", "clover", "thistle", "thistle2", "moss", "dead", "grass5"]
PALETTE = ["red", "blue", "green", "yellow", "black", "white", "grey", "orange",
           "rubber", "chrome", "lamp_red", "lamp_green", "cream", "brown", "teal", "hazard"]


def unit(v):
    v = np.asarray(v, float)
    return v / max(float(np.linalg.norm(v)), 1e-12)


def cell_uv(r, c, u, v, grid=4, inset=0.006):
    """UV (Blender convention, v up) of point (u, v) in [0, 1] inside atlas cell (row r from the top, column c)."""
    u = inset + (1 - 2 * inset) * u
    v = inset + (1 - 2 * inset) * v
    return ((c + u) / grid, 1.0 - (r + 1 - v) / grid)


def quad(mat, P, uv, normal):
    """One quad (corners counter-clockwise seen from `normal`), explicit UVs and a flat normal."""
    P = np.asarray(P, float)
    g.B.add(mat, P, [(0, 1, 2, 3)], np.asarray(uv, float), normals=np.tile(unit(normal), (4, 1)))


# ------------------------------------------------------------------ decals
def wall_decal(cell, top, n_out, w, h, lift=0.012, mat="PDecal", u0=0.0, u1=1.0):
    """A decal on a vertical face: `top` = the top-centre point on the face (x, y, z), `n_out` its outward normal
    (2D or 3D); the decal hangs down h metres, w wide."""
    n = unit([n_out[0], n_out[1], 0.0])
    r = np.cross(UP, n)
    t = np.asarray(top, float) + n * lift
    P = [t - r * w / 2 - UP * h, t + r * w / 2 - UP * h, t + r * w / 2, t - r * w / 2]
    rr, cc = DECALS[cell]
    uv = [cell_uv(rr, cc, u0, 0), cell_uv(rr, cc, u1, 0), cell_uv(rr, cc, u1, 1), cell_uv(rr, cc, u0, 1)]
    quad(mat, P, uv, n)


def ground_decal(cell, c, z, w, length, yaw, mat="PDecal"):
    """A decal lying flat at height z, centred on c, w across and `length` along the direction yaw (rad)."""
    d = np.array([math.cos(yaw), math.sin(yaw), 0.0])
    s = np.array([-d[1], d[0], 0.0])
    p = np.array([c[0], c[1], z])
    P = [p + s * w / 2 - d * length / 2, p - s * w / 2 - d * length / 2, p - s * w / 2 + d * length / 2,
         p + s * w / 2 + d * length / 2]
    rr, cc = DECALS[cell]
    uv = [cell_uv(rr, cc, 0, 0), cell_uv(rr, cc, 1, 0), cell_uv(rr, cc, 1, 1), cell_uv(rr, cc, 0, 1)]
    quad(mat, P, uv, UP)                         # +s, -s, ... runs counter-clockwise seen from above


def track_decal(cell, pts, w, z_of, lift=0.02):
    """A strip decal along a polyline (tyre tracks): pieces `w` long, each showing the whole cell (the cell tiles
    along its length), on the ground z_of(x, y) + lift."""
    P = np.asarray(pts, float)
    rs, _ = g.resample(P, w)
    rr, cc = DECALS[cell]
    for a, b in zip(rs[:-1], rs[1:]):
        d = unit([b[0] - a[0], b[1] - a[1], 0.0])
        s = np.array([-d[1], d[0], 0.0])
        za, zb = z_of(*a) + lift, z_of(*b) + lift
        A = np.array([a[0], a[1], za])
        Bp = np.array([b[0], b[1], zb])
        Q = [A - s * w / 2, A + s * w / 2, Bp + s * w / 2, Bp - s * w / 2]
        Q = [Q[1], Q[0], Q[3], Q[2]]
        uv = [cell_uv(rr, cc, 0, 0, inset=0.0), cell_uv(rr, cc, 1, 0, inset=0.0), cell_uv(rr, cc, 1, 1, inset=0.0),
              cell_uv(rr, cc, 0, 1, inset=0.0)]
        uv = [uv[1], uv[0], uv[3], uv[2]]
        quad("PDecal", Q, uv, UP)


def ring_decal(cell, cx, cy, r, z0, z1, inward=True, seg_len=2.0, a0=0.0, a1=2 * math.pi):
    """A decal band on the inside (or outside) of a round wall of radius r between z0 and z1 (a left-right tiling
    cell such as the algae line or the base grime)."""
    L = r * (a1 - a0)
    n = max(3, int(round(L / seg_len)))
    rr, cc = DECALS[cell]
    for k in range(n):
        t0, t1 = a0 + (a1 - a0) * k / n, a0 + (a1 - a0) * (k + 1) / n
        p0 = np.array([cx + r * math.cos(t0), cy + r * math.sin(t0)])
        p1 = np.array([cx + r * math.cos(t1), cy + r * math.sin(t1)])
        mid = (t0 + t1) / 2
        nrm = -np.array([math.cos(mid), math.sin(mid), 0.0]) if inward else np.array([math.cos(mid), math.sin(mid), 0.0])
        Q = [np.array([*p0, z0]), np.array([*p1, z0]), np.array([*p1, z1]), np.array([*p0, z1])]
        uv = [cell_uv(rr, cc, 0, 0, inset=0.0), cell_uv(rr, cc, 1, 0, inset=0.0), cell_uv(rr, cc, 1, 1, inset=0.0),
              cell_uv(rr, cc, 0, 1, inset=0.0)]
        # wind the quad so it faces the normal
        if np.dot(np.cross(Q[1] - Q[0], Q[3] - Q[0]), nrm) < 0:
            Q = [Q[1], Q[0], Q[3], Q[2]]
            uv = [uv[1], uv[0], uv[3], uv[2]]
        Q = [q + nrm * 0.012 for q in Q]
        quad("PDecal", Q, uv, nrm)


def wall_streaks(a, b, n_out, z_top, rng, every=3.0, cells=("soot0", "soot1"), h=(1.6, 3.2), p=0.7, lift=0.012):
    """Rain and soot streaks hanging from a coping along the face a-b (2D) at z_top."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    s = rng.uniform(0.5, every)
    while s < L - 0.6:
        if rng.random() < p:
            w = rng.uniform(1.2, 2.6)
            w = min(w, 2 * min(s, L - s))
            q = a + d * s
            wall_decal(cells[rng.integers(0, len(cells))], (q[0], q[1], z_top), n_out, w, rng.uniform(*h), lift=lift)
        s += rng.uniform(0.6, 1.4) * every


def wall_grime(a, b, n_out, z0, h, cell="grime0", lift=0.011, seg=2.6):
    """A continuous grime / moss band at the foot of the face a-b (2D), from z0 up to z0 + h."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    n = max(1, int(round(L / seg)))
    d = (b - a) / L
    for k in range(n):
        p = a + d * (L * (k + 0.5) / n)
        wall_decal(cell, (p[0], p[1], z0 + h), n_out, L / n + 0.002, h, lift=lift)


# ------------------------------------------------------------------ weeds
def tuft(x, y, z, h, kind, yaw):
    """A weed tuft: two crossed cards (the PWeeds atlas cell `kind`), h tall and wide, each in both windings with
    normals up."""
    k = WEEDS.index(kind) if isinstance(kind, str) else int(kind)
    rr, cc = divmod(k, 4)
    for a in (yaw, yaw + math.pi / 2):
        d = np.array([math.cos(a), math.sin(a), 0.0]) * h / 2
        b = np.array([x, y, z - 0.03])
        P = [b - d, b + d, b + d + UP * h, b - d + UP * h]
        uv = [cell_uv(rr, cc, 0, 0, inset=0.01), cell_uv(rr, cc, 1, 0, inset=0.01),
              cell_uv(rr, cc, 1, 1, inset=0.01), cell_uv(rr, cc, 0, 1, inset=0.01)]
        # both windings (the material culls back faces), normals up on both, as foliage cards
        g.B.add("PWeeds", np.asarray(P), [(0, 1, 2, 3), (3, 2, 1, 0)], np.asarray(uv), normals=np.tile(UP, (4, 1)))


def weeds_along(P, spacing, rng, z_of, h=(0.25, 0.6), kinds=None, jitter=0.25, p=0.8):
    """Tufts along a polyline (a crack, a kerb, a wall foot), roughly `spacing` apart."""
    kinds = kinds or ["grass", "grass2", "grass3", "grass4", "dry", "rosette", "seed", "clover", "dead", "grass5"]
    P = np.asarray(P, float)
    if len(P) < 2:
        return 0
    pts, _ = g.resample(P, spacing)
    n = 0
    for q in pts:
        if rng.random() > p:
            continue
        x, y = q[0] + rng.normal(0, jitter), q[1] + rng.normal(0, jitter)
        tuft(x, y, z_of(x, y), rng.uniform(*h), kinds[rng.integers(0, len(kinds))], rng.uniform(0, math.pi))
        n += 1
    return n


def weeds_patch(cx, cy, r, count, rng, z_of, h=(0.3, 0.8), kinds=None):
    kinds = kinds or ["grass", "grass2", "grass3", "grass4", "dry", "dry2", "seed", "seed2", "thistle", "rosette2"]
    for _ in range(count):
        a, d = rng.uniform(0, 2 * math.pi), r * math.sqrt(rng.random())
        x, y = cx + d * math.cos(a), cy + d * math.sin(a)
        tuft(x, y, z_of(x, y), rng.uniform(*h), kinds[rng.integers(0, len(kinds))], rng.uniform(0, math.pi))


# ------------------------------------------------------------------ tubes, pipes, bands
def fillet(P, R, steps=6):
    """The polyline P with each corner rounded (a quadratic curve through the corner, radius about R)."""
    P = [np.asarray(p, float) for p in P]
    out = [P[0]]
    for i in range(1, len(P) - 1):
        a, b, c = P[i - 1], P[i], P[i + 1]
        d0, d1 = unit(b - a), unit(c - b)
        ang = math.acos(float(np.clip(d0 @ d1, -1.0, 1.0)))
        if ang < 1e-3:
            out.append(b)
            continue
        t = min(R * math.tan(ang / 2), 0.45 * np.linalg.norm(b - a), 0.45 * np.linalg.norm(c - b))
        p0, p1 = b - d0 * t, b + d1 * t
        for s in np.linspace(0.0, 1.0, steps):
            out.append((1 - s) ** 2 * p0 + 2 * s * (1 - s) * b + s * s * p1)
    out.append(P[-1])
    return np.asarray(out)


def tube(mat, P, r, n=8, cap=False, uv_point=None):
    """A round tube along the 3D polyline P (rotation-minimising frames), smooth-shaded, visual. `uv_point` maps
    the whole tube to one texel (a palette swatch)."""
    P = np.asarray(P, float)
    keep = [0]
    for i in range(1, len(P)):
        if np.linalg.norm(P[i] - P[keep[-1]]) > 1e-4:
            keep.append(i)
    P = P[keep]
    m = len(P)
    if m < 2:
        return
    T = []
    for i in range(m):
        if i == 0:
            t = P[1] - P[0]
        elif i == m - 1:
            t = P[-1] - P[-2]
        else:
            t = unit(P[i + 1] - P[i]) + unit(P[i] - P[i - 1])
        T.append(unit(t))
    a = UP if abs(T[0][2]) < 0.9 else np.array([1.0, 0.0, 0.0])
    N = unit(a - (a @ T[0]) * T[0])
    rep = g.mat_uv_scale(mat)
    V, NN, UV, F = [], [], [], []
    s = 0.0
    for i in range(m):
        if i > 0:
            N = unit(N - (N @ T[i]) * T[i])
            s += float(np.linalg.norm(P[i] - P[i - 1]))
        Bv = np.cross(T[i], N)
        for k in range(n + 1):
            th = 2 * math.pi * k / n
            nr = math.cos(th) * N + math.sin(th) * Bv
            V.append(P[i] + r * nr)
            NN.append(nr)
            UV.append((k / n * 2 * math.pi * r / rep, s / rep))
    for i in range(m - 1):
        for k in range(n):
            a0, a1 = i * (n + 1) + k, i * (n + 1) + k + 1
            F.append((a0, a1, a1 + n + 1, a0 + n + 1))
    if uv_point is not None:
        UV = [uv_point] * len(V)
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.array(NN))
    if cap:
        for i, sgn in ((0, -1.0), (m - 1, 1.0)):
            ring = [V[i * (n + 1) + k] for k in range(n)]
            c = P[i]
            pts = np.array([c] + ring)
            faces = [(0, 1 + (k + 1) % n, 1 + k) if sgn < 0 else (0, 1 + k, 1 + (k + 1) % n) for k in range(n)]
            cuv = np.tile(uv_point, (len(pts), 1)) if uv_point is not None else pts[:, :2] / rep
            g.B.add(mat, pts, faces, cuv, normals=np.tile(T[i] * sgn, (len(pts), 1)))


def pipe(mat, P, r, bend=None, flanges=True, n=10, flange_mat=None):
    """A pipe along a cornered path: rounded bends (radius `bend`, default 2.5 r) and flanges at each straight's
    ends."""
    P = [np.asarray(p, float) for p in P]
    path = fillet(P, bend or 2.5 * r)
    tube(mat, path, r, n)
    if flanges:
        fm = flange_mat or mat
        for i in range(len(P) - 1):
            a, b = P[i], P[i + 1]
            d = unit(b - a)
            L = float(np.linalg.norm(b - a))
            for t in ((0.6 * r + (bend or 2.5 * r)) if i > 0 else 0.15, L - ((0.6 * r + (bend or 2.5 * r)) if i < len(P) - 2 else 0.15)):
                if 0.05 < t < L - 0.05:
                    c = a + d * t
                    tube(fm, [c - d * 0.03, c + d * 0.03], r * 1.35, n, cap=True)


def band(mat, cx, cy, z0, z1, r, n=32):
    """An open cylinder band (outward normals), e.g. an insulation strap round a tank."""
    V, N, UV, F = [], [], [], []
    rep = g.mat_uv_scale(mat)
    for k in range(n + 1):
        a = 2 * math.pi * k / n
        c, s = math.cos(a), math.sin(a)
        for z in (z0, z1):
            V.append((cx + r * c, cy + r * s, z))
            N.append((c, s, 0.0))
            UV.append((a * r / rep, z / rep))
    for k in range(n):
        F.append((2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1))
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.array(N))


def cone_band(mat, cx, cy, ring0, ring1, n=32):
    """A band between two rings (z, r) (a conical strip, outward normals)."""
    (z0, r0), (z1, r1) = ring0, ring1
    V, N, UV, F = [], [], [], []
    rep = g.mat_uv_scale(mat)
    dz, dr = z1 - z0, r1 - r0
    for k in range(n + 1):
        a = 2 * math.pi * k / n
        c, s = math.cos(a), math.sin(a)
        nn = unit([dz * c, dz * s, -dr])
        for z, r in ((z0, r0), (z1, r1)):
            V.append((cx + r * c, cy + r * s, z))
            N.append(nn)
            UV.append((a * r / rep, z / rep))
    for k in range(n):
        F.append((2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1))
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.array(N))


def disc(mat, cx, cy, z, r, n=24, down=False):
    pts = np.array([(cx, cy, z)] + [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n), z)
                                    for k in range(n)])
    faces = [(0, 1 + k, 1 + (k + 1) % n) if not down else (0, 1 + (k + 1) % n, 1 + k) for k in range(n)]
    g.B.add(mat, pts, faces, pts[:, :2] / g.mat_uv_scale(mat), normals=np.tile([0, 0, -1.0 if down else 1.0], (n + 1, 1)))


# ------------------------------------------------------------------ boxes
def chamfer_box(mat, c, size, yaw=0.0, ch=0.03, **kw):
    """A box with chamfered edges (a 24-point hull): c = (x, y, z bottom), size (lx, ly, h). Collides like
    emit_hull unless collide=False."""
    lx, ly, h = size
    ch = min(ch, lx / 3, ly / 3, h / 3)
    ca, sa = math.cos(yaw), math.sin(yaw)
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                for ax in range(3):
                    q = [sx * lx / 2, sy * ly / 2, sz * h / 2]
                    for k in range(3):
                        if k != ax:
                            q[k] -= np.sign(q[k]) * ch
                    x, y, z = q
                    pts.append((c[0] + x * ca - y * sa, c[1] + x * sa + y * ca, c[2] + h / 2 + z))
    g.emit_hull(mat, pts, **kw)


def palette_box(color, c, size, yaw=0.0):
    """A small solid-colour box (the PPalette swatch `color`), visual."""
    k = PALETTE.index(color)
    r, cc = divmod(k, 4)
    uv0 = ((cc + 0.5) / 4, 1 - (r + 0.5) / 4)
    V = g.obox_corners(c, size, yaw)
    v, f, _ = g.box_uv(V, g.BOX_FACES, 1.0)
    g.B.add("PPalette", v, f, np.tile(uv0, (len(v), 1)))


def palette_tube(color, P, r, n=8):
    """A small solid-colour tube (the PPalette swatch `color`), visual."""
    k = PALETTE.index(color)
    rr, cc = divmod(k, 4)
    tube("PPalette", P, r, n, uv_point=((cc + 0.5) / 4, 1 - (rr + 0.5) / 4))


# ------------------------------------------------------------------ openings, doors, walls
def frame_opening(a, d, n_out, t, s0, s1, zb, zt, door, rng=None, mat="PWinFrame", sill_mat="PConcrete", fw=0.07,
                  depth=0.09, mullions=None, transom=None):
    """A window or door frame in the opening (s0..s1 along the wall from a, zb..zt) of a wall of thickness t whose
    outside is n_out: jambs and head (and the bottom rail, mullions, a transom and an outside sill for a window),
    set just inside the outer face."""
    a, d, n = np.asarray(a, float), unit([d[0], d[1]]), unit([n_out[0], n_out[1]])
    off = t / 2 - depth / 2 - 0.012
    yaw = math.atan2(d[1], d[0])

    def member(sa, sb, za, zc, dep=depth, o=off):
        c = a + d * ((sa + sb) / 2) + n * o
        g.emit_box(mat, (c[0], c[1], za), (sb - sa, dep, zc - za), yaw, collide=False)

    s0i, s1i = s0 + 0.002, s1 - 0.002
    member(s0i, s0i + fw, zb, zt)
    member(s1i - fw, s1i, zb, zt)
    member(s0i + fw, s1i - fw, zt - fw, zt - 0.002)
    if door:
        return
    member(s0i + fw, s1i - fw, zb + 0.002, zb + fw)
    W = s1 - s0
    k = mullions if mullions is not None else (1 if W > 1.3 else 0)
    for i in range(1, k + 1):
        s = s0 + W * i / (k + 1)
        member(s - fw * 0.4, s + fw * 0.4, zb + fw, zt - fw, dep=depth * 0.7)
    tz = transom if transom is not None else (zb + 0.7 * (zt - zb) if zt - zb > 1.6 else None)
    if tz:
        member(s0i + fw, s1i - fw, tz - fw * 0.4, tz + fw * 0.4, dep=depth * 0.7)
    if sill_mat:
        c = a + d * ((s0 + s1) / 2) + n * (t / 2 + 0.03)
        g.emit_box(sill_mat, (c[0], c[1], zb - 0.06), (W + 0.12, 0.2, 0.065), yaw, collide=False)


def door_leaf(a, d, n_out, t, s0, s1, zb, zt, rng, mat="PPanelBlue", swing=None, double=None):
    """Door leaves in the opening, swung open (90 deg against the inside wall, or ajar): visual only."""
    a, d, n = np.asarray(a, float), unit([d[0], d[1]]), unit([n_out[0], n_out[1]])
    W = s1 - s0
    double = double if double is not None else W > 1.8
    leaves = [(s0, 1)] if not double else [(s0, 1), (s1, -1)]
    lw = W / len(leaves) - 0.02
    for s_h, sgn in leaves:
        ang = swing if swing is not None else rng.uniform(math.radians(70), math.radians(100))
        hinge = a + d * (s_h + sgn * 0.06) - n * (t / 2 - 0.03)
        # the leaf turns inward (-n) about the hinge
        dirv = d * sgn * math.cos(ang) - n * math.sin(ang)
        c = hinge + dirv * lw / 2
        g.emit_box(mat, (c[0], c[1], zb + 0.01), (lw, 0.045, zt - zb - 0.03), math.atan2(dirv[1], dirv[0]),
                   collide=False)


def glazing(a, d, n_out, t, s0, s1, zb, zt, cols, rows, rng, broken=0.15, bars="PWinFrame"):
    """Small-paned industrial glazing in an opening: a grid of glazing bars and panes, some broken out."""
    a, d, n = np.asarray(a, float), unit([d[0], d[1]]), unit([n_out[0], n_out[1]])
    yaw = math.atan2(d[1], d[0])
    W, H = s1 - s0, zt - zb
    o = t / 2 - 0.08
    for i in range(1, cols):
        s = s0 + W * i / cols
        c = a + d * s + n * o
        g.emit_box(bars, (c[0], c[1], zb), (0.035, 0.05, H), yaw, collide=False)
    for j in range(1, rows):
        z = zb + H * j / rows
        c = a + d * ((s0 + s1) / 2) + n * o
        g.emit_box(bars, (c[0], c[1], z - 0.0175), (W, 0.05, 0.035), yaw, collide=False)
    for i in range(cols):
        for j in range(rows):
            if rng.random() < broken:
                continue
            sa, sb = s0 + W * i / cols, s0 + W * (i + 1) / cols
            za, zc = zb + H * j / rows, zb + H * (j + 1) / rows
            c = a + d * ((sa + sb) / 2) + n * (o - 0.03)
            g.emit_box("Glass", (c[0], c[1], za), (sb - sa, 0.012, zc - za), yaw, collide=False)


def boards(a, d, n_out, t, s0, s1, zb, zt, rng, mat="PBoard"):
    """Planks nailed over an opening from outside (visual; the caller adds a player clip if it should block)."""
    a, d, n = np.asarray(a, float), unit([d[0], d[1]]), unit([n_out[0], n_out[1]])
    W, H = s1 - s0, zt - zb
    k = max(2, int(H / 0.32))
    for i in range(k):
        if rng.random() < 0.18:
            continue
        z = zb + H * (i + 0.5) / k + rng.normal(0, 0.03)
        tilt = rng.normal(0, 0.06)
        p0 = a + d * (s0 - 0.08) + n * (t / 2 + 0.02 + 0.026 * (i % 2))
        p1 = a + d * (s1 + 0.08) + n * (t / 2 + 0.02 + 0.026 * (i % 2))
        za, zc = z - 0.11 + tilt * W / 2, z - 0.11 - tilt * W / 2
        e = n * 0.012
        pts = [(p0[0] - e[0], p0[1] - e[1], za), (p0[0] + e[0], p0[1] + e[1], za), (p1[0] - e[0], p1[1] - e[1], zc),
               (p1[0] + e[0], p1[1] + e[1], zc)]
        pts += [(p[0], p[1], p[2] + 0.2) for p in pts]
        g.emit_hull(mat, pts, collide=False)


def downpipe(x, y, z_top, z_bot, n_out, mat="PGalv", r=0.055):
    """A rainwater downpipe on a wall face at (x, y) (on the face), with its hopper head, brackets and shoe."""
    n = unit([n_out[0], n_out[1]])
    p = np.array([x, y]) + n * 0.11
    tube(mat, fillet([(p[0], p[1], z_top - 0.25), (p[0], p[1], z_bot + 0.35),
                      (p[0] + n[0] * 0.25, p[1] + n[1] * 0.25, z_bot + 0.08)], 0.15), r, 8)
    yaw = math.atan2(n[1], n[0])
    hc = np.array([x, y]) + n * 0.13
    g.emit_box(mat, (hc[0], hc[1], z_top - 0.3), (0.26, 0.34, 0.26), yaw + math.pi / 2, collide=False)
    for z in np.arange(z_bot + 1.2, z_top - 0.4, 1.8):
        bc = np.array([x, y]) + n * 0.06
        g.emit_box(mat, (bc[0], bc[1], z), (0.12, 0.16, 0.04), yaw, collide=False)


def louvre(p, n_out, w, h, z0, mat="PGalv"):
    """A louvred vent on a wall face (p = the face point at its centre-bottom): frame and slats."""
    n = unit([n_out[0], n_out[1]])
    d = np.array([-n[1], n[0]])
    yaw = math.atan2(d[1], d[0])
    c = np.asarray(p, float) + n * 0.03
    for za, zc in ((z0, z0 + 0.05), (z0 + h - 0.05, z0 + h)):
        g.emit_box(mat, (c[0], c[1], za), (w, 0.08, zc - za), yaw, collide=False)
    for s in (-w / 2 + 0.025, w / 2 - 0.025):
        q = c + d * s
        g.emit_box(mat, (q[0], q[1], z0), (0.05, 0.08, h), yaw, collide=False)
    k = max(2, int((h - 0.1) / 0.09))
    for i in range(k):
        z = z0 + 0.05 + (h - 0.1) * (i + 0.5) / k
        a0 = c - d * (w / 2 - 0.05)
        a1 = c + d * (w / 2 - 0.05)
        pts = []
        for q in (a0, a1):
            pts += [(q[0] - n[0] * 0.035, q[1] - n[1] * 0.035, z + 0.03), (q[0] + n[0] * 0.035, q[1] + n[1] * 0.035, z - 0.03),
                    (q[0] - n[0] * 0.035, q[1] - n[1] * 0.035, z + 0.045), (q[0] + n[0] * 0.035, q[1] + n[1] * 0.035, z - 0.015)]
        g.emit_hull("PWinFrame", pts, collide=False)


def sign(p, n_out, w, h, z0, which, mat="PSign", posts=False):
    """A signboard on a wall (or on two posts): `which` 0 white, 1 blue, 2 hazard, 3 green arrow (plant_signs)."""
    n = unit([n_out[0], n_out[1]])
    d = np.array([-n[1], n[0]])
    c = np.asarray(p, float) + n * 0.035
    r, cc = divmod(which, 2)
    nn = np.array([n[0], n[1], 0.0])
    rr = np.array([d[0], d[1], 0.0])
    base = np.array([c[0], c[1], z0])
    P = [base - rr * w / 2, base + rr * w / 2, base + rr * w / 2 + UP * h, base - rr * w / 2 + UP * h]
    # the image's rows: 0 top, cells 2 x 2
    uv = [cell_uv(r, cc, 0, 0, grid=2, inset=0.01), cell_uv(r, cc, 1, 0, grid=2, inset=0.01),
          cell_uv(r, cc, 1, 1, grid=2, inset=0.01), cell_uv(r, cc, 0, 1, grid=2, inset=0.01)]
    quad(mat, P, uv, nn)
    back = np.asarray(p, float) + n * 0.015
    g.emit_box("PWinFrame", (back[0], back[1], z0 - 0.02), (w + 0.04, 0.03, h + 0.04), math.atan2(d[1], d[0]),
               collide=False)
    if posts:
        for s in (-w / 2 + 0.1, w / 2 - 0.1):
            q = np.asarray(p, float) + d * s
            tube("PGalv", [(q[0], q[1], z0 - posts), (q[0], q[1], z0 + h)], 0.04, 8)


def roller(a, d, n_out, t, s0, s1, zb, zt, rng, mat="PSheet"):
    """A roller shutter over a wide door: its box above the opening on the outside and the shutter stuck part way
    down (it always leaves at least 2.4 m clear), and its guides; visual."""
    a, d, n = np.asarray(a, float), unit([d[0], d[1]]), unit([n_out[0], n_out[1]])
    yaw = math.atan2(d[1], d[0])
    W = s1 - s0
    c = a + d * ((s0 + s1) / 2) + n * (t / 2 + 0.22)
    g.emit_box("PGalv", (c[0], c[1], zt + 0.02), (W + 0.3, 0.44, 0.48), yaw, collide=False)
    low = max(zb + 2.4, zt - rng.uniform(0.6, 1.6))
    c2 = a + d * ((s0 + s1) / 2) + n * (t / 2 + 0.05)
    g.emit_box(mat, (c2[0], c2[1], low), (W + 0.1, 0.04, zt + 0.02 - low), yaw, collide=False)
    for s in (s0 - 0.05, s1 + 0.05):
        q = a + d * s + n * (t / 2 + 0.05)
        g.emit_box("PGalv", (q[0], q[1], zb), (0.1, 0.1, zt - zb), yaw, collide=False)
