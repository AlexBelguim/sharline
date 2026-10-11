"""The water treatment plant (L3) as procedural architecture, for build_map_data.py (phase B of
../sites/treatment_plant/PLAN.md; site data in ../sites/treatment_plant/plan.json).

build(g) is called with the build_map_data module and emits through its shape emitters, so the plant lands in the
same static kit (meshes merged per 128 m chunk and material) and collision.json as the rest of the map:

- the control building (three floors, rooms, two stairs, roof with a bulkhead, glass) and its open stair tower;
- the inlet pump house (brick hall, pumps, mezzanine, wet-well basement under a hatch, roof stairs), the screen
  annex and the weir gate house;
- four clarifiers (walkable rims, railed bridges, drive housings, no-entry clip rings), the aeration basin
  (walkable walls, railed catwalks, a collapsed section, no-entry clips);
- the digester eggs on legs (non-walkable curved shells: nobody stands on them), their stair tower to the +12 m
  gallery rings and a pipe bridge; the boiler house and chimney, the gas holder dome, the blower house;
- six drying beds, the press shed and workshop, the chemical store, the outfall channel, pipe racks, vehicles;
- the palisade fence with three gates and five breaches (a player clip that stops at its top: jetpacks hop it);
- the weir crossing's 3.2 m deck with seven cover pieces and the gate hoist frames (weir_deck(g), from crossings()).

All heights are relative to the plant yard (the terrain pad level). Loot spots and catalog containers come back
from loot() for the map's placements.
"""
import json
import math
import os

import numpy as np

import plant_kit as K

HERE = os.path.dirname(os.path.abspath(__file__))
PLAN = json.load(open(os.path.join(HERE, "..", "sites", "treatment_plant", "plan.json"), encoding="utf-8"))
S = {s["id"]: s for s in PLAN["structures"]}
CLIP_TOP = 6.5            # no-entry clips reach this far above a tank rim or catwalk (above a jet from there)

g = None                  # the build_map_data module (set by build)
Y = 0.0                   # the yard level
WEIR = None               # (deck centre, deck top, upstream unit vector, span direction) once weir_deck has run
PROPS = []                # catalog dressing (placements instances, not lootable unless said), filled by build()


# ------------------------------------------------------------------ primitives
def box(mat, x0, y0, z0, x1, y1, z1, **kw):
    if x1 - x0 < 0.01 or y1 - y0 < 0.01 or z1 - z0 < 0.01:
        return
    g.emit_box(mat, ((x0 + x1) / 2, (y0 + y1) / 2, z0), (x1 - x0, y1 - y0, z1 - z0), 0.0, **kw)


def obox(mat, c, lx, ly, z0, h, yaw, **kw):
    g.emit_box(mat, (c[0], c[1], z0), (lx, ly, h), yaw, **kw)


def seg_box(mat, a, b, z0, z1, t, **kw):
    """A box along the segment a-b (2D), thickness t centred on it."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    if L < 0.02:
        return
    c = (a + b) / 2
    g.emit_box(mat, (c[0], c[1], z0), (L, t, z1 - z0), math.atan2(b[1] - a[1], b[0] - a[0]), **kw)


def cyl(mat, cx, cy, r, z0, z1, n=16, **kw):
    g.emit_prism(mat, g.circle(cx, cy, r, n), z0, z1, **kw)


def wall(name, a, b, z0, z1, t, mat, openings=(), glass=None, phys=None, rng=None, dress=None, kind="solid"):
    """A straight wall from a to b with rectangular openings (s0, s1, zb, zt): s along the wall from a, z absolute.
    The solid part is cut into a grid of pieces between the openings' edges, none overlapping another. `glass`
    fills window openings (zb above the floor) with panes, some of them broken out.

    `dress` (the art pass) frames the openings: dict(floors=[...] (an opening starting within 0.35 m of one is a
    door), sill=material or None, glazing=(cols, rows) for small-paned industrial windows, boards=probability that a
    window below `board_below` is boarded up (a player clip then fills it), leaf=door leaf material or None). The
    outside is the wall's right-hand side (walls run counter-clockwise round a building)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    ops = [(max(0.0, o[0]), min(L, o[1]), o[2], o[3]) for o in openings if o[1] > 0.0 and o[0] < L]
    cuts = sorted({0.0, L, *[o[0] for o in ops], *[o[1] for o in ops]})
    k = 0
    for sa, sb in zip(cuts[:-1], cuts[1:]):
        if sb - sa < 0.03:
            continue
        holes = sorted((o[2], o[3]) for o in ops if o[0] <= sa + 1e-6 and o[1] >= sb - 1e-6)
        z = z0
        spans = []
        for zb, zt in holes:
            if zb > z:
                spans.append((z, zb))
            z = max(z, zt)
        if z < z1:
            spans.append((z, z1))
        for za, zc in spans:
            if zc - za < 0.03:
                continue
            seg_box(mat, a + d * sa, a + d * sb, za, zc, t, name=f"{name}_{k}", phys=phys, kind=kind)
            k += 1
    n_out = np.array([d[1], -d[0]])
    for s0, s1, zb, zt in ops:
        door = dress is not None and any(abs(zb - f) < 0.35 for f in dress.get("floors", [])) or zb <= z0 + 0.4
        boarded = (dress is not None and not door and rng is not None and zb < dress.get("board_below", -1e9)
                   and rng.random() < dress.get("boards", 0.0))
        has_glass = False
        if glass and not door and not boarded:
            has_glass = rng is None or rng.random() > 0.35
            if dress is not None and dress.get("glazing"):
                cols, rows = dress["glazing"]
                K.glazing(a, d, n_out, t, s0, s1, zb, zt, cols, rows, rng, broken=0.12 if has_glass else 0.75)
                if has_glass:
                    seg_box(glass, a + d * s0, a + d * s1, zb, zt, 0.02, name=f"{name}_pane_{k}", phys="glass",
                            visual=False)
            elif has_glass:
                seg_box(glass, a + d * s0, a + d * s1, zb, zt, 0.02, name=f"{name}_pane_{k}", phys="glass")
            k += 1
        if dress is None:
            continue
        if dress.get("frame", True):
            gl = bool(dress.get("glazing"))
            K.frame_opening(a, d, n_out, t, s0, s1, zb, zt, door, rng, sill_mat=dress.get("sill", "PConcrete"),
                            mullions=0 if (gl or not has_glass) else None, transom=0 if gl else None,
                            fw=0.1 if gl else 0.07)
        if door and s1 - s0 > 2.5:
            K.roller(a, d, n_out, t, s0, s1, zb, zt, rng)
            continue
        if boarded:
            K.boards(a, d, n_out, t, s0, s1, zb, zt, rng)
            seg_box("PBoard", a + d * s0, a + d * s1, zb, zt, 0.04, name=f"{name}_boarded", kind="player_clip",
                    visual=False)
        if door and dress.get("leaf") and rng is not None and rng.random() < dress.get("leaf_p", 0.8):
            K.door_leaf(a, d, n_out, t, s0, s1, zb, zt, rng, mat=dress["leaf"])


def rail(a, b, z, h=1.1, mat="PYellow", clip_top=None, name="rail", toe=True):
    """A railing along a-b at deck height z: round posts, a top and a knee rail and a toe board (bullets pass),
    and a player clip to the rail's top (or up to `clip_top` over water: no entry)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    if L < 0.1:
        return
    d = (b - a) / L
    n = max(1, int(L / 1.6))
    for i in range(n + 1):
        p = a + d * (L * i / n)
        K.tube(mat, [(p[0], p[1], z), (p[0], p[1], z + h)], 0.024, 6)
    for zz in (h - 0.025, h * 0.5):
        K.tube(mat, [(a[0], a[1], z + zz), (b[0], b[1], z + zz)], 0.022, 6)
    if toe and L > 0.4:
        g.emit_box(mat, (*((a + b) / 2), z), (L, 0.015, 0.1), math.atan2(d[1], d[0]), collide=False)
    top = z + h if clip_top is None else clip_top
    seg_box("PYellow", a, b, z, top, 0.08, name=name, kind="player_clip", visual=False)


def ramp(name, x0, y0, x1, y1, z0, z1, axis, mat="PSteel", steps=True):
    """A straight stair from z0 to z1 rising along `axis` ('+x', '-x', '+y', '-y') over the rect: a walkable wedge
    (collision) and visible treads."""
    sgn = 1 if axis[0] == "+" else -1
    along_x = axis[1] == "x"
    lo, hi = (x0, x1) if along_x else (y0, y1)
    start, end = (lo, hi) if sgn > 0 else (hi, lo)
    pts = []
    for t, z in ((start, z0), (end, z1)):
        for u in ((y0, y1) if along_x else (x0, x1)):
            q = (t, u) if along_x else (u, t)
            pts.append((q[0], q[1], z0 - 0.15))
            pts.append((q[0], q[1], z))
    g.emit_hull(mat, pts, name=name, visual=False)
    if steps:
        n = max(2, int(round((z1 - z0) / 0.18)))
        run = (hi - lo) / n
        for i in range(n):
            z = z0 + (z1 - z0) * (i + 1) / n
            t0 = start + sgn * run * i
            t1 = t0 + sgn * run
            a_, b_ = min(t0, t1), max(t0, t1)
            if along_x:
                box(mat, a_, y0, z - 0.06, b_, y1, z, collide=False)
            else:
                box(mat, x0, a_, z - 0.06, x1, b_, z, collide=False)
        # stringers
        for u in ((y0, y1) if along_x else (x0, x1)):
            q0 = (start, u) if along_x else (u, start)
            q1 = (end, u) if along_x else (u, end)
            g.beam(mat, (q0[0], q0[1], z0 - 0.2), (q1[0], q1[1], z1 - 0.2), 0.08, 0.2, collide=False)


def switchback(name, x0, y0, x1, y1, z0, z1, flights, mat="PSteel"):
    """A switchback stair in the rect: flights along y on alternating halves (west half rising north, east half
    rising south), landings at the north and south ends. Returns the floor-level landings' heights."""
    w = (x1 - x0) / 2
    land = 1.4
    rise = (z1 - z0) / flights
    levels = [z0]
    for k in range(flights):
        za, zb = z0 + rise * k, z0 + rise * (k + 1)
        if k % 2 == 0:
            ramp(f"{name}_f{k}", x0 + 0.1, y0 + land, x0 + w - 0.05, y1 - land, za, zb, "+y", mat)
            box(mat, x0, y1 - land, zb - 0.15, x1, y1, zb, name=f"{name}_l{k}")
        else:
            ramp(f"{name}_f{k}", x0 + w + 0.05, y0 + land, x1 - 0.1, y1 - land, za, zb, "-y", mat)
            box(mat, x0, y0, zb - 0.15, x1, y0 + land, zb, name=f"{name}_l{k}")
        levels.append(zb)
    return levels


def lathe(mat, cx, cy, profile, n=28, walkable=True, name=None, collide=True, unit_uv=False, u0=0.0):
    """A surface of revolution (profile [(z, r)] bottom to top), smooth-shaded; its collision is the convex hull
    of the profile (`walkable` False: players slide off it). `unit_uv` maps the texture once round and once up
    (u0 turns it), for a painted shell such as the eggs'."""
    ring = []
    for z, r in profile:
        ring.append([(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n), z)
                     for k in range(n + 1)])
    V, N, UV, F = [], [], [], []
    m = len(profile)
    for i, (z, r) in enumerate(profile):
        z0 = profile[max(i - 1, 0)]
        z1 = profile[min(i + 1, m - 1)]
        dz, dr = z1[0] - z0[0], z1[1] - z0[1]
        for k in range(n + 1):
            a = 2 * math.pi * k / n
            V.append(ring[i][k])
            nn = np.array([dz * math.cos(a), dz * math.sin(a), -dr])
            N.append(nn / max(np.linalg.norm(nn), 1e-9))
            if unit_uv:
                UV.append((k / n + u0, (z - profile[0][0]) / (profile[-1][0] - profile[0][0])))
            else:
                UV.append((k / n * 2 * math.pi * max(r, 0.5) / 2.0, z / 2.0))
    for i in range(m - 1):
        for k in range(n):
            a0, a1 = i * (n + 1) + k, i * (n + 1) + k + 1
            b0, b1 = a0 + n + 1, a1 + n + 1
            F.append((a0, a1, b1, b0))
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.array(N))
    if collide:
        pts = [q for rg in ring for q in rg[:-1]]
        g.C.hull(name or mat.lower(), np.array(pts), g.MATERIALS[mat][5], walkable=walkable)


def ring_wall(name, cx, cy, r_in, r_out, z0, z1, mat, n=32, gaps=(), kind="solid", visual=True):
    """A ring of wall segments between r_in and r_out; `gaps` = angles (rad, width in m at r_out) left open."""
    for k in range(n):
        a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
        am = (a0 + a1) / 2
        if any(abs(math.atan2(math.sin(am - ga), math.cos(am - ga))) * r_out < gw / 2 + 0.5 * (a1 - a0) * r_out
               for ga, gw in gaps):
            continue
        pts = []
        for a in (a0, a1):
            for r in (r_in, r_out):
                for z in (z0, z1):
                    pts.append((cx + r * math.cos(a), cy + r * math.sin(a), z))
        g.emit_hull(mat, pts, name=f"{name}_{k}", kind=kind, visual=visual)


def water(cx_poly, z, mat="PAlgae"):
    poly = np.asarray(cx_poly, float)
    V = np.column_stack([poly, np.full(len(poly), z)])
    g.B.add(mat, V, [tuple(range(len(poly)))], poly / 6.0, normals=np.tile([0, 0, 1.0], (len(poly), 1)))


# ------------------------------------------------------------------ catalog dressing
def prop(pid, x, y, z, front=None, yaw=None, tilt=None, lootable=False, locked=False, scale=1.0):
    """Places a catalog prop (bottom centre at x, y, z; its front, -Y in the prop, turned to face `front`, or
    `yaw` degrees)."""
    if yaw is None:
        fx, fy = front if front is not None else (0.0, -1.0)
        yaw = math.degrees(math.atan2(fx, -fy))
    n = sum(1 for q in PROPS if q["prop_id"] == pid)
    rec = dict(id=f"plant_{pid}_d{n:02d}", prop_id=pid, position=[round(float(x), 3), round(float(y), 3),
                                                                     round(float(z), 3)],
               yaw_deg=round(float(yaw), 1), lootable=lootable, locked=locked)
    if tilt is not None:
        rec["tilt_deg"] = [float(tilt[0]), float(tilt[1])]
    if scale != 1.0:
        rec["scale"] = float(scale)
    PROPS.append(rec)
    return rec


def dressing():
    """The catalog dressing placed by build() (placements.ron instances)."""
    return list(PROPS)


# ------------------------------------------------------------------ building dressing
def loop_walls(x0, y0, x1, y1):
    """The four walls of a rectangle, counter-clockwise (outside on each wall's right)."""
    return dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                west=((x0, y1), (x0, y0)))


def outward(a, b):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    return np.array([d[1], -d[0]])


def strip(mat, a, b, t, proud, za, zc, skip=(), name=None, collide=False, phys=None):
    """A band on the outside face of the wall a-b (thickness t), `proud` metres out, between za and zc, broken
    where it would cross one of the `skip` ranges (s0, s1) along the wall."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    n = np.array([d[1], -d[0]])
    cuts = [(0.0, L)]
    for s0, s1 in sorted(skip):
        out = []
        for c0, c1 in cuts:
            if s1 <= c0 or s0 >= c1:
                out.append((c0, c1))
                continue
            if s0 > c0:
                out.append((c0, s0))
            if s1 < c1:
                out.append((s1, c1))
        cuts = out
    for c0, c1 in cuts:
        if c1 - c0 < 0.05:
            continue
        p0 = a + d * c0 + n * (t / 2 + proud / 2)
        p1 = a + d * c1 + n * (t / 2 + proud / 2)
        seg_box(mat, p0, p1, za, zc, proud, name=name or "strip", collide=collide, phys=phys)


def weather_walls(walls, t, z_foot, z_top, rng, grime="grime0", streaks=True, rust_sills=(), moss=None,
                  grime_proud=0.0, rust_proud=0.0):
    """Grime along every wall's foot, rain and soot streaks from the top, rust runs under some sills (the proud
    offsets clear a plinth or spandrel standing out of the face)."""
    for side, (a, b) in walls.items():
        n = outward(a, b)
        a2, b2 = np.asarray(a) + n * (t / 2), np.asarray(b) + n * (t / 2)
        K.wall_grime(a2 + n * grime_proud, b2 + n * grime_proud, n, z_foot, 0.9 if side != moss else 1.3,
                     cell=grime if side != moss else "grime1")
        if streaks:
            K.wall_streaks(a2, b2, n, z_top, rng)
    for (a, b, s0, s1, zb) in rust_sills:
        n = outward(a, b)
        d = (np.asarray(b, float) - np.asarray(a, float))
        d /= np.linalg.norm(d)
        c = np.asarray(a, float) + d * ((s0 + s1) / 2) + n * (t / 2 + rust_proud)
        K.wall_decal("rust2", (c[0], c[1], zb - 0.07), n, s1 - s0 + 0.1, rng.uniform(0.8, 1.6))


def corner_downpipes(x0, y0, x1, y1, z_top, z_bot, t, extra=(), proud=0.03):
    """Downpipes at the four corners (on the east and west faces, 0.5 m in) and at any extra (x, y, normal), on
    the outside faces of walls t thick (`proud` clears a plinth)."""
    for x, y, n in ((x0, y0 + 0.5, (-1, 0)), (x1, y0 + 0.5, (1, 0)), (x1, y1 - 0.5, (1, 0)), (x0, y1 - 0.5, (-1, 0)),
                    *extra):
        K.downpipe(x + n[0] * (t / 2 + proud), y + n[1] * (t / 2 + proud), z_top, z_bot, n)


def pitched_roof(name, x0, y0, x1, y1, z_eave, rise, holes=(), over=0.45, verge=0.3, mat="PRoofSheet"):
    """A gable roof with its ridge along y at the middle of x0..x1: two sloped sheet slabs (walkable hulls, cut
    around `holes` = rects on the west slope), eaves `over` beyond the walls, the ridge cap and rooflights. The
    collision stops at the walls (the eaves' overhang is visual)."""
    xm = (x0 + x1) / 2
    k = rise / (xm - x0)
    th = 0.15

    def zr(x):                                     # the roof's top surface over x (the eaves continue the slope)
        return z_eave + k * ((xm - x0) - abs(x - xm))

    def slab(xa, xb, ya, yb, collide=True, visual=True):
        pts = []
        for x in (xa, xb):
            for y in (ya, yb):
                z = zr(x)
                pts += [(x, y, z), (x, y, z - th)]
        if collide:
            g.emit_hull(mat, pts, name=name, visual=False)
        if visual:
            # the sheet's corrugations run down the slope: uv (y, x along the slope)
            P = np.array([(xa, ya, zr(xa)), (xb, ya, zr(xb)), (xb, yb, zr(xb)), (xa, yb, zr(xa))])
            up_n = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
            if up_n[2] < 0:
                P = P[[1, 0, 3, 2]]
                up_n = -up_n
            rep_ = g.mat_uv_scale(mat)
            slope = np.hypot(1.0, k)
            uv = [(q[1] / rep_, (q[0] - xm) * slope / rep_) for q in P]
            g.B.add(mat, P, [(0, 1, 2, 3)], np.array(uv), normals=np.tile(up_n, (4, 1)))
            Pd = P[[1, 0, 3, 2]] - np.array([0, 0, th])
            g.B.add("PSteel", Pd, [(0, 1, 2, 3)], np.array(uv), normals=np.tile(-up_n, (4, 1)))

    # the slopes, the west one cut round the holes
    hx = [(hx0, hy0, hx1, hy1) for hx0, hy0, hx1, hy1 in holes]
    yb = [y0] + sorted({v for h in hx for v in (h[1], h[3])}) + [y1]
    for ya, yc in zip(yb[:-1], yb[1:]):
        inside = [h for h in hx if h[1] <= ya + 1e-6 and h[3] >= yc - 1e-6]
        xs = [x0] + sorted({v for h in inside for v in (h[0], h[2])}) + [xm]
        for xa, xc in zip(xs[:-1], xs[1:]):
            if any(h[0] <= xa + 1e-6 and h[2] >= xc - 1e-6 for h in inside):
                continue
            slab(xa, xc, ya, yc)
    slab(xm, x1, y0, y1)
    # eaves and verges (visual), the ridge cap, gutters
    slab(x0 - over, x0, y0 - verge, y1 + verge, collide=False)
    slab(x1, x1 + over, y0 - verge, y1 + verge, collide=False)
    slab(x0, xm, y0 - verge, y0, collide=False)
    slab(x0, xm, y1, y1 + verge, collide=False)
    slab(xm, x1, y0 - verge, y0, collide=False)
    slab(xm, x1, y1, y1 + verge, collide=False)
    K.tube("PGalv", [(xm, y0 - verge, zr(xm) + 0.02), (xm, y1 + verge, zr(xm) + 0.02)], 0.12, 8)
    for x in (x0 - over + 0.05, x1 + over - 0.05):
        K.tube("PGalv", [(x, y0 - verge, zr(x) - 0.12), (x, y1 + verge, zr(x) - 0.12)], 0.08, 8)
    # rooflights: glass strips on both slopes
    for xa, xb in ((x0 + 3.0, xm - 3.5), (xm + 3.5, x1 - 3.0)):
        for ya in np.arange(y0 + 2.0, y1 - 3.0, 6.0):
            yc = min(ya + 4.0, y1 - 2.0)
            P = np.array([(xa, ya, zr(xa) + 0.03), (xb, ya, zr(xb) + 0.03), (xb, yc, zr(xb) + 0.03),
                          (xa, yc, zr(xa) + 0.03)])
            nrm = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
            if nrm[2] < 0:
                P = P[[1, 0, 3, 2]]
                nrm = -nrm
            g.B.add("Glass", P, [(0, 1, 2, 3)], np.zeros((4, 2)), normals=np.tile(nrm, (4, 1)))
    return zr


# ------------------------------------------------------------------ the control building
def control_building():
    x0, y0, x1, y1 = S["CB"]["at"]
    F = [Y + 0.15, Y + 3.65, Y + 7.15]
    R = Y + 10.65
    rng = np.random.default_rng(5)
    box("PConcrete", x0, y0, Y - 0.4, x1, y1, F[0], name="cb_floor0")
    core = (860.0, 368.0, 866.0, 378.0)
    # floor slabs with the stair core and the stair tower door left open
    for k, f in enumerate(F[1:] + [R]):
        cx0, cy0, cx1, cy1 = core
        for part in ((x0, y0, x1, cy0), (x0, cy1, x1, y1), (x0, cy0, cx0, cy1), (cx1, cy0, x1, cy1)):
            box("PConcrete", part[0], part[1], f - 0.3, part[2], part[3], f, name=f"cb_slab{k}")
        box("PTile", x0 + 0.3, y0 + 0.3, f + 0.001, x1 - 0.3, y1 - 0.3, f + 0.016, collide=False)
    box("PTile", x0 + 0.3, y0 + 0.3, F[0] + 0.001, x1 - 0.3, y1 - 0.3, F[0] + 0.016, collide=False)
    # outer walls with ribbon windows; doors: north (main), east, south, the stair tower (west, every floor)
    t = 0.3
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    rust_sills = []
    for side, (a, b) in walls.items():
        L = float(np.hypot(b[0] - a[0], b[1] - a[1]))
        ops = []
        for k, f in enumerate(F):
            big = k == 2 and side in ("west", "south")         # the control room's windows
            s = 1.6
            while s + 2.2 < L - 1.4:
                ops.append((s, s + 2.2, f + (0.9 if big else 1.0), f + (2.9 if big else 2.5)))
                s += 3.0
        doors = dict(north=[(11.0, 15.0)], east=[(11.0, 12.4)], south=[(18.0, 19.4)], west=[(28.1, 29.5)])
        if side == "west":
            ops.append((28.1, 29.5, R, R + 1.2))               # the stair tower's landing onto the roof
        for s0, s1 in doors.get(side, []):
            ops = [o for o in ops if o[1] < s0 - 0.3 or o[0] > s1 + 0.3 or o[2] > F[0] + 3.0]
            for k, f in enumerate(F):
                if side == "west" or k == 0:
                    ops = [o for o in ops if not (o[2] < f + 2.6 and o[3] > f and not (o[1] < s0 - 0.3 or o[0] > s1 + 0.3))]
                    ops.append((s0, s1, f, f + 2.5))
        wall(f"cb_{side}", a, b, Y - 0.4, R + 1.1, t, "PPanel", ops, glass="Glass", rng=rng,
             dress=dict(floors=F + [R], sill="PConcrete", boards=0.3 if side in ("north", "east") else 0.12,
                        board_below=F[1], leaf="PPanelBlue", leaf_p=0.7))
        # the facade: a dark plinth, blue-grey spandrel panels under the windows, concrete floor bands, slim fins
        # between the bays, a coping on the parapet (all visual, proud of the wall face)
        door_s = [(o[0] - 0.12, o[1] + 0.12) for o in ops if any(abs(o[2] - f) < 0.35 for f in F + [R])]
        strip("PConcreteDark", a, b, t, 0.06, Y - 0.4, Y + 0.45, door_s)
        for k, f in enumerate(F):
            big = k == 2 and side in ("west", "south")
            lo = Y + 0.45 if k == 0 else f + 0.1
            strip("PPanelBlue", a, b, t, 0.05, lo, f + (0.83 if big else 0.93), door_s)
            if k > 0:
                strip("PConcrete", a, b, t, 0.12, f - 0.32, f + 0.1, door_s)
        strip("PConcrete", a, b, t, 0.12, R - 0.32, R + 0.1, door_s)
        lift = dict(south=0.0, east=0.003, north=0.006, west=0.009)[side]          # corners never share a plane
        seg_box("PConcrete", a, b, R + 1.1, R + 1.22 + lift, t + 0.16, collide=False)
        d2 = (np.asarray(b, float) - np.asarray(a, float)) / L
        n2 = np.array([d2[1], -d2[0]])
        s = 4.2
        while s < L - 1.0:
            if not any(s0 - 0.3 < s < s1 + 0.3 for s0, s1 in door_s):
                c = np.asarray(a, float) + d2 * s + n2 * (t / 2 + 0.09)
                g.emit_box("PConcrete", (c[0], c[1], Y - 0.4), (0.3, 0.18, R + 1.22 - (Y - 0.4)),
                           math.atan2(d2[1], d2[0]), collide=False)
            s += 3.0
        for o in ops:
            if o[2] > F[0] + 0.5 and rng.random() < 0.35:
                rust_sills.append((a, b, o[0], o[1], o[2]))
    weather_walls(walls, t, Y - 0.4, R + 1.1, rng, rust_sills=rust_sills, moss="north", grime_proud=0.062,
                  rust_proud=0.052)
    corner_downpipes(x0, y0, x1, y1, R + 1.0, Y, t, proud=0.07)
    # the entrance canopy over the north door (walkable: a jetpack perch at +3.3), its columns and fascia sign
    box("PConcrete", 853.6, y1 + 0.2, Y + 3.05, 860.4, y1 + 3.2, Y + 3.3, name="cb_canopy")
    strip("PPanelBlue", (860.4, y1 + 3.2), (853.6, y1 + 3.2), 0.0, 0.1, Y + 2.85, Y + 3.45)
    for cxp in (854.0, 860.0):
        K.tube("PGalv", [(cxp, y1 + 2.9, Y), (cxp, y1 + 2.9, Y + 3.05)], 0.11, 10)
        box("PGalv", cxp - 0.11, y1 + 2.79, Y, cxp + 0.11, y1 + 3.01, Y + 3.05, name="cb_canopy_col", visual=False)
    K.sign((857.0, y1 + 3.32), (0, 1), 2.4, 0.45, Y + 2.92, 1)
    K.sign((849.0, y1 + 0.16), (0, 1), 6.0, 0.8, R + 0.2, 0)                 # a blank on the north parapet
    K.sign((x1 + 0.16, 362.0), (1, 0), 1.0, 1.0, Y + 1.6, 2)                 # the east door's hazard board
    K.ground_decal("oil", (857.0, y1 + 5.0), Y + 0.04, 2.0, 2.4, 0.4)
    # louvres for the ground floor plant room (east), wall air-conditioning units on the south face
    for yy in (355.0, 357.5):
        K.louvre((x1 + 0.15, yy), (1, 0), 1.6, 1.0, Y + 1.2)
    for xx, zz in ((833.4, F[1] + 0.2), (842.4, F[2] + 0.15), (851.4, F[1] + 0.2)):
        c = np.array([xx, y0 - 0.15 - 0.2])
        box("PGalv", c[0] - 0.45, c[1] - 0.2, zz, c[0] + 0.45, c[1] + 0.2, zz + 0.62, collide=False)
        K.disc("PWinFrame", c[0] + 0.12, c[1] - 0.205, zz + 0.31, 0.22, 16)
        K.wall_decal("rust1", (c[0], y0 - 0.15, zz), (0, -1), 0.8, 1.2)
    # the roof: parapet gap at the stair tower, a stair bulkhead over the core, HVAC boxes
    cx0, cy0, cx1, cy1 = core
    wall("cb_bulk_w", (cx0, cy0), (cx0, cy1), R, R + 2.8, 0.25, "PConcrete", [(4.0, 5.2, R, R + 2.4)])
    wall("cb_bulk_e", (cx1, cy0), (cx1, cy1), R, R + 2.8, 0.25, "PConcrete")
    wall("cb_bulk_s", (cx0, cy0), (cx1, cy0), R, R + 2.8, 0.25, "PConcrete")
    wall("cb_bulk_n", (cx0, cy1), (cx1, cy1), R, R + 2.8, 0.25, "PConcrete")
    box("PRoof", cx0 - 0.2, cy0 - 0.2, R + 2.8, cx1 + 0.2, cy1 + 0.2, R + 3.0, name="cb_bulk_roof")
    for hx, hy in ((835.0, 372.0), (842.0, 358.0), (852.0, 374.0)):
        box("PPanelBlue", hx - 1.5, hy - 1.0, R, hx + 1.5, hy + 1.0, R + 1.6, name="cb_hvac")
        for fx in (hx - 0.75, hx + 0.75):                  # fans in their shrouds on top
            K.band("PGalv", fx, hy, R + 1.6, R + 1.85, 0.6, 20)
            K.disc("PWinFrame", fx, hy, R + 1.62, 0.58, 20)
            K.tube("PGalv", [(fx - 0.55, hy, R + 1.84), (fx + 0.55, hy, R + 1.84)], 0.015, 4)
            K.tube("PGalv", [(fx, hy - 0.55, R + 1.84), (fx, hy + 0.55, R + 1.84)], 0.015, 4)
        K.louvre((hx + 1.5, hy), (1, 0), 1.6, 1.0, R + 0.3)
        K.louvre((hx - 1.5, hy), (-1, 0), 1.6, 1.0, R + 0.3)
        K.ground_decal("oil", (hx, hy - 1.6), R + 0.03, 1.4, 1.2, 0.0)
    # ducts from the units into the stair bulkhead, a cable tray, the radio mast on the bulkhead
    K.tube("PGalv", K.fillet([(836.5, 372.0, R + 0.9), (848.0, 372.0, R + 0.9), (848.0, 373.0, R + 0.9),
                              (core[0], 373.0, R + 0.9)], 0.6), 0.32, 12)
    K.tube("PGalv", K.fillet([(853.5, 374.0, R + 0.9), (core[0], 374.0, R + 0.9)], 0.5), 0.28, 12)
    K.tube("PGalv", K.fillet([(842.0, 359.0, R + 0.7), (842.0, 362.5, R + 0.7), (core[0] - 0.1, 369.0, R + 0.7)], 0.8),
           0.25, 12)
    for xx in np.arange(834.0, 859.0, 3.0):
        box("PGalv", xx - 0.05, 366.0, R, xx + 0.05, 366.6, R + 0.35, collide=False)
    box("PGalv", 834.0, 366.0, R + 0.35, 859.0, 366.6, R + 0.4, collide=False)
    K.tube("PGalv", [(863.0, 373.0, R + 3.0), (863.0, 373.0, R + 9.0)], 0.06, 8)
    for zz in (R + 6.0, R + 8.0):
        K.tube("PGalv", [(862.2, 373.0, zz), (863.8, 373.0, zz)], 0.025, 6)
    K.disc("PGalv", 863.4, 372.6, R + 7.0, 0.45, 16)
    for k2 in range(6):                                    # puddles and moss on the flat roof
        px, py = 832.0 + 5.2 * k2, 356.0 + 3.7 * ((k2 * 7) % 5)
        K.ground_decal("puddle", (px, py), R + 0.035, 2.4, 1.8, 0.3 * k2, mat="PPuddle")
    box("PRoof", x0 + 0.3, y0 + 0.3, R + 0.001, x1 - 0.3, y1 - 0.3, R + 0.02, collide=False)
    # the internal stair: two flights a storey, landings at the north end (mid) and the south end (floors)
    levels = [F[0], F[1], F[2], R]
    for k in range(3):
        za, zb = levels[k], levels[k + 1]
        zm = (za + zb) / 2
        ramp(f"cb_core{k}a", cx0 + 0.1, cy0 + 1.4, cx0 + 2.9, cy1 - 1.4, za, zm, "+y")
        box("PConcrete", cx0, cy1 - 1.4, zm - 0.2, cx1, cy1, zm, name=f"cb_core{k}m")
        ramp(f"cb_core{k}b", cx0 + 3.1, cy0 + 1.4, cx1 - 0.1, cy1 - 1.4, zm, zb, "-y")
        rail((cx0 + 3.0, cy0 + 1.4), (cx0 + 3.0, cy1 - 1.4), zm - 1.0, h=2.0, mat="PSteel", name=f"cb_core{k}r")
    for k, f in enumerate(F[1:] + [R]):
        box("PConcrete", cx0, cy0, f - 0.3, cx1, cy0 + 1.4, f, name=f"cb_core_land{k}")
        rail((cx1, cy0 + 1.4), (cx1, cy1), f, mat="PSteel", name=f"cb_well_e{k}")
        rail((cx0, cy1), (cx1, cy1), f, mat="PSteel", name=f"cb_well_n{k}")
    wall("cb_core_w", (cx0, cy0), (cx0, cy1), Y - 0.3, R, 0.2, "PConcrete",
         [(0.2, 1.3, f, f + 2.3) for f in F])
    # partitions (drywall: bullets go through), per floor
    P = "PPlaster"
    pz = [(F[0], F[1] - 0.3), (F[1], F[2] - 0.3), (F[2], R - 0.3)]
    inner = dict(floors=F, sill=None, leaf="PPanelBlue", leaf_p=0.75)

    def pwall(*a, **kw):                                     # the partitions: framed doors with leaves
        return wall(*a, rng=rng, dress=inner, **kw)
    gf, f1, f2 = pz
    pwall("cb_p0a", (846, y0), (846, y1), *gf, 0.12, P, [(5.0, 6.0, gf[0], gf[0] + 2.2), (21.0, 22.0, gf[0], gf[0] + 2.2)])
    pwall("cb_p0b", (x0, 366), (846, 366), *gf, 0.12, P, [(8.0, 9.0, gf[0], gf[0] + 2.2)])
    pwall("cb_p0c", (846, 370), (860, 370), *gf, 0.12, P, [(5.0, 6.2, gf[0], gf[0] + 2.2)])
    pwall("cb_p1a", (x0, 362), (860, 362), *f1, 0.12, P,
         [(4.0, 5.0, f1[0], f1[0] + 2.2), (14.0, 15.0, f1[0], f1[0] + 2.2), (25.0, 26.0, f1[0], f1[0] + 2.2)])
    pwall("cb_p1b", (838, y0), (838, 362), *f1, 0.12, P)
    pwall("cb_p1c", (849, y0), (849, 362), *f1, 0.12, P)
    pwall("cb_p1d", (846, 362), (846, y1), *f1, 0.12, P, [(3.0, 4.0, f1[0], f1[0] + 2.2)])
    pwall("cb_p1e", (846, 370), (860, 370), *f1, 0.12, P, [(9.0, 10.2, f1[0], f1[0] + 2.2)])
    pwall("cb_p2a", (852, y0), (852, y1), *f2, 0.12, P, [(14.0, 15.2, f2[0], f2[0] + 2.2)])
    pwall("cb_p2b", (852, 362), (860, 362), *f2, 0.12, P, [(3.0, 4.2, f2[0], f2[0] + 2.2)])
    furnish_control_building(F, R, rng)


def console(c, ang, length=2.6, rng=None, name="cb_console"):
    """A control desk: a cabinet on a kick plinth, a writing ledge with keyboards, a sloped switch panel and a
    screen housing with three screens (some dead). Its operator side faces direction `ang` (rad); one collision
    hull (metal: cover for a crouching player)."""
    f = np.array([math.cos(ang), math.sin(ang)])
    u = np.array([-f[1], f[0]])
    cz = c[2]

    def P(s_, t_, z_):
        q = np.array(c[:2]) + u * s_ + f * t_
        return (q[0], q[1], cz + z_)

    L = length / 2
    yaw_u = math.atan2(u[1], u[0])
    base = np.array(c[:2]) + f * 0.0
    K.chamfer_box("PConsole", (base[0], base[1], cz + 0.08), (length, 0.8, 0.66), yaw_u, 0.025, collide=False)
    g.emit_box("PWinFrame", (base[0], base[1], cz), (length - 0.1, 0.7, 0.08), yaw_u, collide=False)
    led = np.array(c[:2]) + f * 0.33
    g.emit_box("PConsole", (led[0], led[1], cz + 0.74), (length + 0.04, 0.26, 0.035), yaw_u, collide=False)
    g.emit_hull("PConsole", [P(sx, t_, z_) for sx in (-L, L) for t_, z_ in ((0.2, 0.775), (0.2, 0.74), (-0.1, 1.0),
                                                                              (-0.1, 0.74))], collide=False)
    g.emit_hull("PConsole", [P(sx, t_, z_) for sx in (-L, L) for t_, z_ in ((-0.1, 0.98), (-0.42, 0.98),
                                                                              (-0.12, 1.5), (-0.42, 1.5))],
                collide=False)
    for k, sx in enumerate((-0.84, 0.0, 0.84)):
        dead = rng is not None and rng.random() < 0.35
        nrm = np.array([*f, 0.0])
        q0, q1 = np.array(P(sx - 0.3, -0.095, 1.06)), np.array(P(sx + 0.3, -0.095, 1.06))
        Q = [q1, q0, q0 + [0, 0, 0.38], q1 + [0, 0, 0.38]]
        if np.dot(np.cross(Q[1] - Q[0], Q[3] - Q[0]), nrm) < 0:
            Q = [Q[1], Q[0], Q[3], Q[2]]
        K.quad("PWinFrame" if dead else "PScreen", [q + nrm * 0.004 for q in Q], np.zeros((4, 2)), nrm)
        kb = np.array(c[:2]) + u * sx + f * 0.33
        K.palette_box("black", (kb[0], kb[1], cz + 0.775), (0.46, 0.15, 0.025), yaw_u + (rng.normal(0, 0.08)
                                                                                        if rng is not None else 0))
    g.emit_hull("PConsole", [P(sx, t_, z_) for sx in (-L, L) for t_ in (-0.42, 0.46) for z_ in (0.0, 1.5)],
                name=name, visual=False, phys="metal_heavy")


def mimic_wall(x, ya, yb, z0, name="cb_mimic"):
    """The mimic board along a wall at x (facing west): a low switch cabinet and the painted process board."""
    box("PConsole", x - 0.45, ya, z0, x, yb, z0 + 0.9, name=name)
    g.emit_hull("PConsole", [(xx, yy, zz) for yy in (ya, yb) for xx, zz in ((x - 0.45, z0 + 0.9), (x - 0.45, z0 + 0.93),
                                                                          (x - 0.14, z0 + 1.0), (x, z0 + 1.0),
                                                                          (x, z0 + 0.9))], collide=False)
    box("PConsole", x - 0.14, ya, z0 + 1.0, x, yb, z0 + 2.8, name=name)
    za, zb = z0 + 1.05, z0 + 2.72
    Q = [(x - 0.141, yb, za), (x - 0.141, ya, za), (x - 0.141, ya, zb), (x - 0.141, yb, zb)]
    uv = [((yb - yy) / 6.0, (zz - za) / (zb - za)) for _, yy, zz in Q]
    K.quad("PMimic", Q, uv, (-1.0, 0.0, 0.0))


def ceiling(x0, y0, x1, y1, z, rng, holes=0.07, fallen_z=None, skip=()):
    """A suspended ceiling of 600 mm tiles (faces down), some missing, a few of those lying on the floor below."""
    xs = np.arange(math.floor(x0 / 0.6) * 0.6, x1, 0.6)
    ys = np.arange(math.floor(y0 / 0.6) * 0.6, y1, 0.6)
    for xa in xs:
        for ya in ys:
            xa_, xb_ = max(xa, x0), min(xa + 0.6, x1)
            ya_, yb_ = max(ya, y0), min(ya + 0.6, y1)
            if xb_ - xa_ < 0.02 or yb_ - ya_ < 0.02:
                continue
            if any(sx0 < (xa_ + xb_) / 2 < sx1 and sy0 < (ya_ + yb_) / 2 < sy1 for sx0, sy0, sx1, sy1 in skip):
                continue
            if rng.random() < holes:
                if fallen_z is not None and rng.random() < 0.25:
                    cx, cy = (xa_ + xb_) / 2 + rng.normal(0, 0.4), (ya_ + yb_) / 2 + rng.normal(0, 0.4)
                    lift = rng.uniform(0.0, 0.25)
                    K.chamfer_box("PCeiling", (cx, cy, fallen_z + 0.003), (0.6, 0.6, 0.015), rng.uniform(0, 3.1), 0.003,
                                  collide=False) if lift < 0.12 else g.emit_hull(
                        "PCeiling", [(cx + dx, cy + dy, fallen_z + 0.003 + (lift if dx > 0 else 0.0) + dz)
                                     for dx in (-0.3, 0.3) for dy in (-0.3, 0.3) for dz in (0.0, 0.015)], collide=False)
                continue
            Q = [(xa_, ya_, z), (xa_, yb_, z), (xb_, yb_, z), (xb_, ya_, z)]
            K.quad("PCeiling", Q, [(q[0] / 2.4, q[1] / 2.4) for q in Q], (0, 0, -1.0))


def litter_floor(x0, y0, x1, y1, z, rng, binders=10, papers=24):
    """Binders (lying open or shut) and loose papers on a floor, and a dirt decal or two."""
    cols = ["red", "blue", "green", "yellow", "black", "blue"]
    for _ in range(binders):
        x, y = rng.uniform(x0, x1), rng.uniform(y0, y1)
        a = rng.uniform(0, math.pi)
        col = cols[rng.integers(0, len(cols))]
        if rng.random() < 0.4:                    # open, splayed
            for sgn in (-1, 1):
                q = (x + math.cos(a) * 0.16 * sgn, y + math.sin(a) * 0.16 * sgn)
                K.palette_box(col, (q[0], q[1], z), (0.3, 0.31, 0.012), a)
            K.palette_box("white", (x, y, z + 0.012), (0.56, 0.28, 0.02), a)
        else:
            K.palette_box(col, (x, y, z), (0.31, 0.29, 0.055), a)
    for _ in range(papers):
        x, y = rng.uniform(x0, x1), rng.uniform(y0, y1)
        K.palette_box("white", (x, y, z), (0.21, 0.297, 0.002), rng.uniform(0, math.pi))
    for _ in range(2):
        K.ground_decal("litter", (rng.uniform(x0 + 1, x1 - 1), rng.uniform(y0 + 1, y1 - 1)), z + 0.004, 2.0, 2.0,
                       rng.uniform(0, 3.0))


def binder_shelf(x, y, z, ang, rng, n=8):
    """A row of binders standing on a surface, along direction ang."""
    cols = ["red", "blue", "green", "yellow", "black", "blue", "white"]
    d = np.array([math.cos(ang), math.sin(ang)])
    for k in range(n):
        q = np.array([x, y]) + d * (k * 0.065 - n * 0.0325)
        K.palette_box(cols[rng.integers(0, len(cols))], (q[0], q[1], z), (0.058, 0.29, 0.32), ang)


def furnish_control_building(F, R, rng):
    """The control building's rooms (area 2 of the art pass): catalog furniture, lights and loot containers come
    as placements instances (prop()); desks, the mimic board, ceilings, binders and papers are kit geometry.

    Ground floor: the lab (south-west), the mess and workshop room (north-west), the locker room (south-east), the
    lobby with the reception (north-east). First floor: three offices along the south, the open office (north-west),
    the server room (north-east, the locked rack). Second floor: the control room (west, big windows), the
    supervisor's office (south-east) and the east hall."""
    x0, y0, x1, y1 = S["CB"]["at"]
    W, E, So, N = x0 + 0.15, x1 - 0.15, y0 + 0.15, y1 - 0.15        # inner faces of the outer walls
    f0, f1, f2 = F
    rng2 = np.random.default_rng(41)

    # ---- the control room (2F, x 828-852): consoles facing the west windows, the mimic board on the east wall
    for k, (cy, a) in enumerate(((361.4, -0.18), (365.8, 0.0), (370.2, 0.18))):
        console((836.6, cy, f2), a, rng=rng2, name=f"cb_console{k}")
        ch = prop("office_chair", 837.9 + rng2.normal(0, 0.15), cy + rng2.normal(0, 0.4), f2,
                  yaw=-90 + rng2.normal(0, 25))
    prop("office_chair", 842.6, 375.4, f2, yaw=37.0, tilt=(90.0, 0.0))                 # one knocked over
    prop("office_chair", 846.2, 357.8, f2, yaw=150.0)
    prop("office_desk", 845.0, 366.0, f2, front=(1, 0))                             # the shift supervisor's desk
    prop("office_pc", 845.0, 366.0, f2 + 0.74, front=(1, 0))
    prop("office_chair", 846.1, 366.3, f2, yaw=-80.0)
    mimic_wall(852.0 - 0.06, 352.6, 364.6, f2, name="cb_mimic_s")
    mimic_wall(852.0 - 0.06, 367.6, 375.4, f2, name="cb_mimic_n")
    for k in range(4):
        prop("locker_bank", 851.6, 376.3 + 0.97 * k, f2, front=(-1, 0))
    for k in range(4):
        prop("filing_cabinet_2", 838.6 + 0.52 * k, N - 0.32, f2, front=(0, -1))
    binder_shelf(839.4, N - 0.4, f2 + 0.72, 0.0, rng2, n=12)
    prop("bookcase", 830.4, N - 0.2, f2, front=(0, -1))
    prop("water_cooler", 850.8, 364.0 - 0.6, f2, front=(-1, 0))
    prop("printer_copier", 847.8, N - 0.35, f2, front=(0, -1))
    litter_floor(831.0, 354.0, 849.0, 378.0, f2 + 0.017, rng2, binders=14, papers=40)
    ceiling(W, So, 851.94, N, f2 + 2.95, rng2, holes=0.05, fallen_z=f2 + 0.016)
    # the shift office corner: two desks with their screens, a meeting table, boxes of files
    for k, yy in enumerate((355.6, 357.4)):
        prop("office_desk", 847.6, yy, f2, front=(-1, 0))
        prop("office_pc", 847.6, yy, f2 + 0.74, front=(-1, 0))
        prop("office_chair", 846.6 + rng2.normal(0, 0.2), yy + rng2.normal(0, 0.2), f2, yaw=90.0 + rng2.normal(0, 30))
    prop("dining_table", 843.0, 377.6, f2, yaw=90.0)
    for dx, dy, yw in ((-0.6, -0.9, 0.0), (0.6, -0.9, 0.0), (-0.6, 0.9, 180.0), (0.7, 0.95, 160.0)):
        prop("dining_chair", 843.0 + dx, 377.6 + dy, f2, yaw=yw)
    prop("box_stack", 849.6, 358.9, f2, yaw=12.0)
    prop("box_medium_open", 848.9, 360.6, f2, yaw=-30.0)
    prop("box_small", 843.0, 377.6, f2 + 0.76, yaw=20.0)
    for xx in (832.0, 838.0, 844.0, 849.4):
        for yy in (355.0, 361.0, 367.0, 373.0, 378.5):
            if (xx, yy) in ((838.0, 367.0), (849.4, 355.0)):
                continue                                                           # two fittings fell out
            dangling = (xx, yy) in ((844.0, 373.0), (832.0, 361.0))
            prop("led_panel", xx, yy, f2 + 2.95 - (0.25 if dangling else 0.0), front=(0, -1),
                 tilt=(18.0, 0.0) if dangling else None)
    K.palette_box("white", (845.0 - 0.25, 366.4, f2 + 0.74), (0.21, 0.297, 0.002), 0.3)

    # ---- the supervisor's office (2F, x 852-860, y 351-362) and the east hall
    prop("office_desk", 856.0, 357.6, f2, front=(0, -1))
    prop("office_chair", 856.2, 356.6, f2, yaw=170.0)
    prop("filing_cabinet_4", 859.5, 360.5, f2, front=(-1, 0))
    prop("bookcase", 852.3, 356.0, f2, front=(1, 0))
    litter_floor(853.0, 352.0, 859.5, 361.5, f2 + 0.017, rng2, binders=4, papers=10)
    for yy in (354.0, 359.0):
        prop("flush_light", 856.0, yy, R - 0.3, front=(0, -1))
    for xx, yy in ((856.0, 366.0), (856.0, 372.0), (867.0, 380.0), (868.0, 362.0)):
        prop("flush_light", xx, yy, R - 0.3, front=(0, -1))

    # ---- first floor: offices along the south, the open office, the server room (the locked rack)
    for k, (xa, xb) in enumerate(((828.0, 838.0), (838.0, 849.0), (849.0, 860.0))):
        cx = (xa + xb) / 2
        prop("office_desk", cx - 1.5, 354.2, f1, front=(0, 1))
        prop("office_chair", cx - 1.5 + rng2.normal(0, 0.2), 355.3, f1, yaw=rng2.normal(0, 30))
        prop("office_pc", cx - 1.5, 354.2, f1 + 0.74, front=(0, 1))
        prop("filing_cabinet_4", xb - 0.45, 360.9, f1, front=(-1, 0))
        prop("flush_light", cx, 356.5, f2 - 0.3, front=(0, -1))
        litter_floor(xa + 0.6, So + 0.6, xb - 0.6, 361.4, f1 + 0.017, rng2, binders=3, papers=8)
    for r_, yy in enumerate((365.5, 369.0, 372.5)):
        for k, xx in enumerate((831.5, 835.0, 838.5)):
            if (r_, k) == (1, 2):
                continue
            prop("office_desk", xx, yy, f1, front=(0, 1))
            prop("office_chair", xx + rng2.normal(0, 0.2), yy + 0.9 + rng2.normal(0, 0.15), f1,
                 yaw=rng2.normal(0, 35), tilt=(90.0, 0.0) if (r_, k) == (2, 0) else None)
            if rng2.random() < 0.6:
                prop("office_pc", xx, yy, f1 + 0.74, front=(0, 1))
    for k in range(2):
        prop("filing_cabinet_4", 845.5, 374.0 + 0.52 * k, f1, front=(-1, 0))
    for xx in (832.0, 838.0, 843.5):
        for yy in (366.0, 373.0, 378.5):
            prop("flush_light", xx, yy, f2 - 0.3, front=(0, -1))
    litter_floor(829.0, 363.0, 845.0, 380.0, f1 + 0.017, rng2, binders=8, papers=26)
    # the server room (x 846-860, y 370-381): two rows of racks, the open one locked (keycard), cable trays
    for k in range(5):
        prop("server_rack", 848.0 + 0.62 * k, 379.6, f1, front=(0, -1))
    for k in range(4):
        prop("server_rack", 848.0 + 0.62 * k, 375.2, f1, front=(0, 1))
    prop("network_cabinet", 859.7, 372.5, f1 + 1.2, front=(-1, 0))
    prop("flush_light", 850.0, 377.4, f2 - 0.3, front=(0, -1))
    prop("flush_light", 855.0, 374.0, f2 - 0.3, front=(0, -1))
    for yy in (377.4, 373.0):
        box("PGalv", 847.0, yy - 0.2, f2 - 0.75, 858.5, yy + 0.2, f2 - 0.7, collide=False)
        for xx in (847.5, 853.0, 858.0):
            box("PGalv", xx - 0.02, yy - 0.02, f2 - 0.7, xx + 0.02, yy + 0.02, f2 - 0.3, collide=False)
        for k in range(6):
            K.palette_tube(["blue", "yellow", "grey", "red"][k % 4], [(847.0, yy - 0.15 + 0.06 * k, f2 - 0.68),
                                                                     (858.5, yy - 0.15 + 0.06 * k, f2 - 0.68)], 0.018, 5)
    box("PPanel", 857.6, 379.6, f1, 859.8, 380.8, f1 + 1.9, name="cb_server_ac")
    K.louvre((857.6, 380.2), (-1, 0), 1.0, 0.6, f1 + 1.0)
    K.sign((855.6, 370.0 - 0.07), (0, -1), 0.35, 0.35, f1 + 1.5, 2)                  # the keycard door's board
    K.palette_box("black", (857.0, 370.0 - 0.1, f1 + 1.2), (0.12, 0.04, 0.16), 0.0)  # its card reader
    K.palette_box("lamp_red", (857.0, 370.0 - 0.122, f1 + 1.33), (0.03, 0.005, 0.03), 0.0)

    # ---- ground floor: the lab, the mess and workshop room, the locker room, the lobby
    for bx in (830.0, 834.2, 838.4):                      # lab benches with their upstands (the lab, south-west)
        K.chamfer_box("PConsole", (bx + 1.5, 353.0, f0), (3.0, 0.75, 0.9), 0.0, 0.02, name="cb_bench",
                      phys="metal_heavy")
        box("PPanel", bx, 352.62, f0 + 0.9, bx + 3.0, 353.38, f0 + 0.94, collide=False)
        K.palette_box("chrome", (bx + 0.6, 353.0, f0 + 0.94), (0.4, 0.3, 0.12), 0.0)
        binder_shelf(bx + 2.2, 352.8, f0 + 0.94, 0.0, rng2, n=6)
    for bx in (831.0, 836.0, 841.0):                      # the old benches, now the workshop room's
        K.chamfer_box("PSteel", (bx + 1.5, 371.5, f0), (3.0, 1.0, 0.95), 0.0, 0.02, name="cb_bench")
        K.palette_box("grey", (bx + 0.8, 371.5, f0 + 0.95), (0.5, 0.35, 0.3), 0.2)
    prop("first_aid_cabinet", 845.9, 358.0, f0 + 1.2, front=(-1, 0))
    prop("locker_bank", 847.1, 369.6, f0, front=(0, -1))
    for k, xx in enumerate((848.1, 849.1, 850.1, 853.3, 854.3, 855.3, 856.3, 858.3)):
        prop("locker_bank", xx, 369.6, f0, front=(0, -1))
    prop("office_chair", 851.8, 375.3, f0, yaw=170.0)
    prop("water_cooler", 846.6, 380.4, f0, front=(0, -1))
    for xx, yy in ((837.0, 358.0), (837.0, 362.0), (837.0, 374.0), (852.0, 356.0), (852.0, 362.0), (852.0, 374.0),
                   (857.0, 378.5), (867.5, 358.0)):
        prop("flush_light", xx, yy, f1 - 0.3, front=(0, -1))
    litter_floor(847.0, 371.0, 859.5, 380.5, f0 + 0.017, rng2, binders=2, papers=12)
    litter_floor(829.0, 352.0, 845.0, 365.0, f0 + 0.017, rng2, binders=3, papers=10)
    K.ground_decal("litter", (857.0, 379.0), f0 + 0.02, 3.0, 3.0, 0.4)
    # wall lanterns at the doors outside
    prop("wall_lantern", 857.0, y1 + 0.15, f0 + 2.7, front=(0, 1))
    prop("wall_lantern", x1 + 0.15, 363.5, f0 + 2.6, front=(1, 0))
    prop("wall_lantern", 846.5, y0 - 0.15, f0 + 2.6, front=(0, -1))


def stair_tower(name, x0, y0, x1, y1, levels, top, clad=()):
    """An open steel stair tower: corner posts, switchback flights between the given floor levels and up to a
    top landing (no roof over it), railings."""
    for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        box("PSteel", px - 0.12, py - 0.12, Y - 0.2, px + 0.12, py + 0.12, top + 1.1, name=f"{name}_post",
            walkable=False)
    zs = sorted(set(levels + [top]))
    for k in range(len(zs) - 1):
        switchback(f"{name}_{k}", x0, y0, x1, y1, zs[k], zs[k + 1], 2)
    box("PSteel", x0, y0, top - 0.15, x1, y1, top, name=f"{name}_top")
    for a, b in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        rail(a, b, top, name=f"{name}_toprail")
    # the outer sides' railings, every flight
    for z in zs[1:-1]:
        rail((x0, y1), (x1, y1), z - 0.15, mat="PSteel", name=f"{name}_rail")
    if clad:
        # perforated sheet cladding in vertical strips with gaps on the outer faces (sheet metal: bullets pass,
        # players do not; never walkable: no perch on their tops)
        for (a, b) in clad:
            a, b = np.asarray(a, float), np.asarray(b, float)
            L = float(np.linalg.norm(b - a))
            d = (b - a) / L
            nrm = np.array([d[1], -d[0]])
            s = 0.15
            while s < L - 0.3:
                w = min(0.85, L - 0.15 - s)
                p0 = a + d * s + nrm * 0.2
                p1 = a + d * (s + w) + nrm * 0.2
                seg_box("PSheet", p0, p1, Y + 1.6, top - 0.6, 0.04, name=f"{name}_clad", phys="sheet_metal",
                        walkable=False)
                s += w + 0.4


# ------------------------------------------------------------------ pump house, screen annex, gate house
def pump_house():
    """The inlet pump house: a brick hall with piers between tall small-paned windows, a gable roof (ridge along y,
    eaves at +7.3, ridge +10.3) with rooflights, steel trusses and an overhead crane on runway beams; four pump sets
    on plinths with their pipework, the north mezzanine with a stair up through a roof hatch, the wet well under its
    hatch, an outside stair up the east wall to the eaves."""
    x0, y0, x1, y1 = S["PH"]["at"]
    rng = np.random.default_rng(9)
    F = Y + 0.15
    R = Y + 7.3
    RISE = 3.0
    MZ = Y + 3.5
    t = 0.4
    xm = (x0 + x1) / 2
    # the hall floor, with the wet-well hatch left open over the basement stair
    hatch = (658.8, 337.0, 660.6, 345.5)
    for part in ((x0, y0, x1, hatch[1]), (x0, hatch[3], x1, y1), (x0, hatch[1], hatch[0], hatch[3]),
                 (hatch[2], hatch[1], x1, hatch[3])):
        box("PConcrete", part[0], part[1], Y - 0.3, part[2], part[3], F, name="ph_floor")
    # the wet well: walls and floor 3.35 m down (the terrain has a hole here)
    bx0, by0, bx1, by1 = 658.0, 336.0, 672.0, 346.0
    BF = Y - 3.2
    box("PConcreteDark", bx0, by0, BF - 0.4, bx1, by1, BF, name="ph_wet_floor")
    for a, b in (((bx0, by0), (bx1, by0)), ((bx1, by0), (bx1, by1)), ((bx1, by1), (bx0, by1)), ((bx0, by1), (bx0, by0))):
        seg_box("PConcreteDark", a, b, BF - 0.4, Y - 0.3, 0.4, name="ph_wet_wall")
    box("PConcreteDark", 661.0, by0, Y - 0.3, bx1, by1, Y - 0.3 + 0.015, collide=False)
    ramp("ph_wet_stair", hatch[0], hatch[1], hatch[2], hatch[3], BF, F, "+y", mat="PSteel")
    for q in ((664.0, 339.0), (668.0, 343.0)):                 # pipes down into the well
        K.pipe("PPanelBlue", [(q[0], q[1], BF), (q[0], q[1], F + 0.8)], 0.35)
        cyl("PPanelBlue", q[0], q[1], 0.35, BF, F + 0.8, 10, name="ph_pipe", visual=False)
    K.ground_decal("algae", (665.0, 341.0), BF + 0.02, 6.0, 4.0, 0.0)
    K.ground_decal("puddle", (668.0, 338.5), BF + 0.03, 3.0, 2.2, 0.6, mat="PPuddle")
    rail((hatch[2] + 0.05, hatch[1]), (hatch[2] + 0.05, hatch[3]), F, name="ph_hatch_rail")
    rail((hatch[0], hatch[1] - 0.05), (hatch[2], hatch[1] - 0.05), F, name="ph_hatch_rail")
    # brick walls: eaves walls (east, west) up to the eaves, gable walls (north, south) and their gable triangles
    walls = loop_walls(x0, y0, x1, y1)
    wz = (Y + 2.0, Y + 6.2)
    bays = dict(south=[2.5, 7.5, 12.5, 17.5, 22.5, 27.5], north=[2.5, 7.5, 12.5, 22.5, 27.5],
                east=[2.0, 6.0, 10.0, 18.0, 22.0, 26.0], west=[2.0, 6.0, 10.0, 18.0, 22.0, 26.0])
    piers = dict(south=[5.0, 10.0, 15.0, 20.0, 25.0], north=[5.0, 10.0, 15.0, 20.0, 25.0],
                 east=[4.0, 8.0, 12.0, 16.0, 20.0, 24.0], west=[4.0, 8.0, 12.0, 16.0, 20.0, 24.0])
    doors = dict(west=[(12.4, 15.6, F, F + 4.2)], east=[(13.4, 14.6, F, F + 2.4)], north=[(16.9, 18.1, F, F + 2.4)],
                 south=[])
    rust_sills = []
    for side, (a, b) in walls.items():
        hw = 1.0 if side in ("north", "south") else 0.9
        ops = [(c - hw, c + hw, *wz) for c in bays[side]] + doors[side]
        wall(f"ph_{side}", a, b, Y - 0.4, R, t, "PBrick", ops, glass="Glass", rng=rng,
             dress=dict(floors=[F], sill="PConcrete", glazing=(4, 8), boards=0.15, board_below=Y + 2.5,
                        leaf="PSteel", leaf_p=0.6))
        door_s = [(o[0] - 0.1, o[1] + 0.1) for o in doors[side]]
        strip("PConcreteStain", a, b, t, 0.08, Y - 0.4, Y + 0.7, door_s)               # plinth
        strip("PBrick", a, b, t, 0.1, R - 0.38, R - 0.05)                              # corbel course
        L = float(np.hypot(b[0] - a[0], b[1] - a[1]))
        d2 = (np.asarray(b, float) - np.asarray(a, float)) / L
        n2 = np.array([d2[1], -d2[0]])
        yaw = math.atan2(d2[1], d2[0])
        for sp in piers[side]:
            c = np.asarray(a, float) + d2 * sp + n2 * (t / 2 + 0.1)
            g.emit_box("PBrick", (c[0], c[1], Y - 0.4), (0.7, 0.2, R - 0.38 - (Y - 0.4)), yaw, collide=False)
            g.emit_box("PConcrete", (c[0], c[1], R - 0.38 - 0.12), (0.78, 0.26, 0.12), yaw, collide=False)
        for c0 in bays[side]:                                                          # concrete lintels
            c = np.asarray(a, float) + d2 * c0 + n2 * (t / 2 + 0.03)
            g.emit_box("PConcrete", (c[0], c[1], wz[1]), (2 * hw + 0.3, 0.06, 0.28), yaw, collide=False)
            if rng.random() < 0.5:
                rust_sills.append((a, b, c0 - hw, c0 + hw, wz[0]))
    for cx_, cy_ in ((x0, y0), (x1, y0), (x1, y1), (x0, y1)):                          # corner piers
        box("PBrick", cx_ - 0.5, cy_ - 0.5, Y - 0.4, cx_ + 0.5, cy_ + 0.5, R + 0.1, collide=False)
        box("PConcrete", cx_ - 0.56, cy_ - 0.56, R + 0.1, cx_ + 0.56, cy_ + 0.56, R + 0.22, collide=False)
    for yy, sgn in ((y0, -1), (y1, 1)):                                               # the gables
        pts = [(x, yy + e, z) for x, z in ((x0, R), (x1, R), (xm, R + RISE - 0.05)) for e in (-t / 2, t / 2)]
        g.emit_hull("PBrick", pts, name="ph_gable")
        K.louvre((xm, yy + sgn * t / 2), (0, sgn), 1.4, 1.0, R + 0.7)
    zr = pitched_roof("ph_roof", x0, y0, x1, y1, R, RISE, holes=[(656.4, 352.9, 661.0, 354.5)])
    weather_walls(walls, t, Y - 0.4, R - 0.05, rng, rust_sills=rust_sills, moss="north", grime_proud=0.082)
    corner_downpipes(x0, y0, x1, y1, R - 0.1, Y, t, proud=0.55)
    K.sign((x1 + t / 2 + 0.1, 342.2), (1, 0), 0.9, 0.9, Y + 1.4, 2)
    K.sign((670.0, y1 + t / 2), (0, 1), 1.6, 0.9, Y + 2.6, 0)
    # the roof hatch: a curb round the opening, the lid thrown back
    hx0, hy0, hx1, hy1 = 656.4, 352.9, 661.0, 354.5
    for a, b in (((hx0, hy0), (hx1, hy0)), ((hx1, hy0), (hx1, hy1)), ((hx1, hy1), (hx0, hy1)), ((hx0, hy1), (hx0, hy0))):
        za = min(zr(a[0]), zr(b[0]))
        seg_box("PGalv", a, b, za - 0.15, max(zr(a[0]), zr(b[0])) + 0.12, 0.1, collide=False)
    g.emit_hull("PGalv", [(hx0 - 0.05, hy0, zr(hx0) + 0.1), (hx0 - 0.05, hy1, zr(hx0) + 0.1),
                          (hx0 - 0.9, hy0, zr(hx0) + 1.2), (hx0 - 0.9, hy1, zr(hx0) + 1.2),
                          (hx0 - 0.12, hy0, zr(hx0) + 0.1), (hx0 - 0.12, hy1, zr(hx0) + 0.1),
                          (hx0 - 0.97, hy0, zr(hx0) + 1.2), (hx0 - 0.97, hy1, zr(hx0) + 1.2)], collide=False)
    # steel trusses every 4 m: a tie beam, rafters, a king post and struts (visual)
    k = RISE / (xm - x0)
    for yy in np.arange(y0 + 4.0, y1 - 1.0, 4.0):
        g.beam("PSteel", (x0 + 0.2, yy, R - 0.45), (x1 - 0.2, yy, R - 0.45), 0.14, 0.24, collide=False)
        for xa, xb in ((x0 + 0.2, xm), (x1 - 0.2, xm)):
            g.beam("PSteel", (xa, yy, R - 0.45), (xb, yy, R + RISE - 0.45), 0.14, 0.22, collide=False)
        g.emit_box("PSteel", (xm, yy, R - 0.45), (0.14, 0.14, RISE), 0.0, collide=False)
        for xs in (xm - 5.0, xm + 5.0):                # struts from the tie beam up to the rafters
            xr = xm + (xs - xm) * 0.45
            zt = R - 0.45 + k * ((xm - x0) - abs(xr - xm))
            g.beam("PSteel", (xs, yy, R - 0.3), (xr, yy, zt), 0.1, 0.12, collide=False)
    # the overhead crane: runway beams on brick corbels along both eaves walls, the yellow bridge, its trolley and
    # the hook hanging on its chain (visual: overhead)
    zc = Y + 5.9
    for xr in (x0 + t / 2 + 0.25, x1 - t / 2 - 0.25):
        g.beam("PSteel", (xr, y0 + 0.6, zc - 0.4), (xr, y1 - 0.6, zc - 0.4), 0.32, 0.4, collide=False)
        for yy in (335.0, 339.0, 343.0, 347.0, 351.0, 355.0):
            box("PBrick", xr - 0.25, yy - 0.3, zc - 0.8, xr + 0.25, yy + 0.3, zc - 0.4, collide=False)
    cy_ = 347.5
    box("PYellow", x0 + 0.5, cy_ - 0.3, zc, x1 - 0.5, cy_ + 0.3, zc + 0.75, collide=False)
    for xr in (x0 + 0.75, x1 - 0.75):
        box("PYellow", xr - 0.35, cy_ - 1.3, zc - 0.05, xr + 0.35, cy_ + 1.3, zc + 0.5, collide=False)
        K.wall_decal("rust1", (xr, cy_ - 1.31, zc + 0.5), (0, -1), 0.6, 0.6)
    tx = 666.0
    box("PSteel", tx - 0.6, cy_ - 0.55, zc + 0.75, tx + 0.6, cy_ + 0.55, zc + 1.2, collide=False)
    K.palette_box("hazard", (tx, cy_ - 0.56, zc + 0.8), (1.0, 0.02, 0.3), 0.0)
    K.tube("PGalv", [(tx, cy_, zc), (tx, cy_, Y + 3.5)], 0.03, 6)
    box("PYellow", tx - 0.2, cy_ - 0.14, Y + 3.0, tx + 0.2, cy_ + 0.14, Y + 3.5, collide=False)
    K.tube("PGalv", [(tx, cy_, Y + 3.0), (tx, cy_, Y + 2.75), (tx + 0.14, cy_, Y + 2.62), (tx + 0.26, cy_, Y + 2.78)],
           0.035, 6)
    # four pump sets on their plinths: volute casing, coupling guard, motor; suction into the floor, discharge up
    # into a header that runs out through the east wall
    for i, px in enumerate((664.0, 669.0, 674.0, 679.0)):
        box("PConcrete", px - 1.2, 334.0, F, px + 1.2, 337.6, F + 0.5, name=f"ph_plinth{i}")
        box("PSteel", px - 0.85, 334.3, F + 0.5, px + 0.85, 337.4, F + 0.62, collide=False)
        K.tube("PPanelBlue", [(px, 334.75, F + 1.3), (px, 335.4, F + 1.3)], 0.66, 18, cap=True)
        K.tube("PPanelBlue", [(px, 334.45, F + 1.3), (px, 334.75, F + 1.3)], 0.3, 12, cap=True)
        box("PYellow", px - 0.28, 335.4, F + 1.0, px + 0.28, 336.0, F + 1.55, collide=False)
        K.tube("PPanelBlue", [(px, 336.0, F + 1.18), (px, 337.25, F + 1.18)], 0.44, 18, cap=True)
        K.tube("PGalv", [(px, 337.25, F + 1.18), (px, 337.45, F + 1.18)], 0.4, 14, cap=True)
        for fz in np.arange(F + 0.9, F + 1.5, 0.12):
            box("PPanelBlue", px - 0.47, 336.1, fz, px + 0.47, 337.15, fz + 0.03, collide=False)
        K.pipe("PPanelBlue", [(px, 334.45, F + 1.3), (px, 333.0, F + 1.3), (px, 333.0, Y - 0.6)], 0.25)
        K.pipe("PPanelBlue", [(px, 335.08, F + 1.9), (px, 335.08, F + 3.2), (px + 2.5, 335.08, F + 3.2)], 0.2)
        box("PPanelBlue", px - 0.7, 334.3, F + 0.62, px + 0.7, 337.45, F + 1.95, name=f"ph_pump{i}", visual=False)
        K.ground_decal("oil", (px + 0.6, 338.4), F + 0.006, 1.4, 1.1, 0.5 * i)
    K.pipe("PPanelBlue", [(662.0, 335.08, F + 3.2), (x1 - 0.1, 335.08, F + 3.2)], 0.3)
    K.pipe("PPanelBlue", [(x1 + 0.3, 335.08, F + 3.2), (x1 + 4.0, 335.08, F + 3.2), (x1 + 4.0, 335.08, Y - 0.6)], 0.3)
    for yy in (333.0,):
        K.tube("PGalv", [(662.0, yy, F + 2.2), (x1 - 0.4, yy, F + 2.2)], 0.09, 8)
    # the drain channel along the pumps, litter blown in at the roller door
    box("PGrating", 662.5, 338.0, F + 0.002, 681.0, 338.4, F + 0.014, collide=False)
    for k2 in range(5):
        K.ground_decal("litter", (x0 + 1.8 + 1.4 * (k2 % 2), 341.0 + 1.6 * k2), F + 0.008, 2.2, 2.2, 0.7 * k2)
    # the mezzanine on the north wall (grating), its stair; the stair on up through the roof hatch
    box("PGrating", x0 + 0.4, 352.0, MZ - 0.15, x1 - 0.4, y1 - 0.4, MZ, name="ph_mezz")
    for px in np.arange(x0 + 3.0, x1 - 1.0, 6.0):
        box("PSteel", px - 0.12, 351.9, F, px + 0.12, 352.15, MZ - 0.15, name="ph_mezz_col")
    rail((x0 + 0.4, 352.0), (678.6, 352.0), MZ, name="ph_mezz_rail")
    ramp("ph_mezz_stair", 680.0, 344.0, 681.4, 352.0, F, MZ, "+y")
    zt = zr(658.2)
    ramp("ph_roof_stair", 658.2, 353.0, 666.0, 354.4, MZ, zt, "-x")
    box("PGrating", hx0, hy0, zt - 0.15, 658.2, hy1, zt, name="ph_roof_hatch_land")
    # the outside stair up the east wall to the eaves
    ramp("ph_ext_stair1", 684.6, 333.0, 686.0, 341.0, Y, Y + 3.65, "+y")
    box("PGrating", 684.6, 341.0, Y + 3.5, 687.4, 342.4, Y + 3.65, name="ph_ext_land")
    ramp("ph_ext_stair2", 686.0, 342.4, 687.4, 350.4, Y + 3.65, R, "+y")
    box("PGrating", 684.4, 349.0, R - 0.15, 687.4, 351.0, R, name="ph_ext_top")
    rail((687.4, 333.0), (687.4, 351.0), Y + 3.65, mat="PSteel", name="ph_ext_rail")
    rail((687.4, 349.0), (687.4, 351.0), R, mat="PSteel", name="ph_ext_top_rail")
    rail((684.4, 351.0), (687.4, 351.0), R, mat="PSteel", name="ph_ext_top_rail")


def screen_annex():
    x0, y0, x1, y1 = S["SA"]["at"]
    for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1), ((x0 + x1) / 2, y1), ((x0 + x1) / 2, y0)):
        box("PConcrete", px - 0.2, py - 0.2, Y, px + 0.2, py + 0.2, Y + 4.0, name="sa_col")
    box("PConcrete", x0 - 0.3, y0 - 0.3, Y + 4.0, x1 + 0.3, y1 + 0.3, Y + 4.35, name="sa_roof")
    box("PConcrete", x0, y0, Y, x0 + 0.25, y1, Y + 1.0, name="sa_wall_w")
    box("PConcrete", x1 - 0.25, y0, Y, x1, y1, Y + 1.0, name="sa_wall_e")
    # the inlet channel and its bar screens
    box("PConcreteDark", x0 + 1.0, 362.2, Y - 0.1, x1 - 1.0, 364.2, Y + 0.6, name="sa_channel")
    for bx in np.arange(x0 + 2.0, x1 - 2.0, 0.25):
        box("PSteel", bx, 362.9, Y + 0.6, bx + 0.04, 363.0, Y + 2.4, collide=False)
    box("PSteel", x0 + 2.0, 362.85, Y + 2.4, x1 - 2.0, 363.05, Y + 2.6, name="sa_screen_top")
    box("PSteel", x0 + 1.9, 362.85, Y + 0.6, x1 - 1.9, 363.05, Y + 2.6, name="sa_screen", kind="bullet_only",
        visual=False)


def gate_house():
    x0, y0, x1, y1 = S["GH"]["at"]
    rng = np.random.default_rng(13)
    t = 0.3
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="gh_floor")
    walls = loop_walls(x0, y0, x1, y1)
    ops = dict(south=[(3.0, 4.2, Y + 0.15, Y + 2.4)], west=[(2.5, 5.5, Y + 1.0, Y + 2.2)],
               north=[(3.0, 6.0, Y + 1.0, Y + 2.2)], east=[])
    for side, (a, b) in walls.items():
        wall(f"gh_{side}", a, b, Y - 0.3, Y + 4.0, t, "PBrick", ops[side], glass="Glass", rng=rng,
             dress=dict(floors=[Y + 0.15], sill="PConcrete", boards=0.5, board_below=Y + 1.5, leaf="PSteel"))
        strip("PConcreteStain", a, b, t, 0.06, Y - 0.3, Y + 0.6, [(o[0] - 0.1, o[1] + 0.1) for o in ops[side]
                                                                 if o[2] < Y + 0.5])
    box("PConcrete", x0, y0, Y + 3.6, x1, y1, Y + 3.8, name="gh_roof")
    box("PRoofSheet", x0 - 0.25, y0 - 0.25, Y + 3.8, x1 + 0.25, y1 + 0.25, Y + 4.05, collide=False)
    box("PPanelBlue", x0 + 0.4, y1 - 1.2, Y + 0.15, x0 + 3.0, y1 - 0.4, Y + 1.4, name="gh_controls")
    weather_walls(walls, t, Y - 0.3, Y + 3.8, rng, moss="west", grime_proud=0.062)
    corner_downpipes(x0, y0, x1, y1, Y + 3.8, Y, t, proud=0.07)
    K.louvre((x1 + t / 2, 324.0), (1, 0), 1.0, 0.8, Y + 2.2)
    K.sign((x0 + 6.6, y0 - t / 2), (0, -1), 1.0, 1.0, Y + 1.5, 2)


# ------------------------------------------------------------------ tanks and basin
def annulus(mat, cx, cy, r0, r1, z, n=40, uv_scale=None):
    """A flat ring (faces up) between r0 and r1 at height z."""
    rep_ = uv_scale or g.mat_uv_scale(mat)
    V, F, UV = [], [], []
    for k in range(n + 1):
        a = 2 * math.pi * k / n
        for r in (r0, r1):
            q = (cx + r * math.cos(a), cy + r * math.sin(a), z)
            V.append(q)
            UV.append((q[0] / rep_, q[1] / rep_))
    for k in range(n):
        F.append((2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2))
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.tile([0, 0, 1.0], (len(V), 1)))


def vnotch_weir(cx, cy, r, z0, z_top, depth=0.07, pitch=0.3, mat="PGalv"):
    """A round V-notch weir plate: a thin wall of radius r from z0 to a saw-toothed top."""
    n = max(8, int(2 * math.pi * r / pitch)) * 2
    V, F, UV, N = [], [], [], []
    for k in range(n + 1):
        a = 2 * math.pi * k / n
        zt = z_top - (depth if k % 2 else 0.0)
        for z in (z0, zt):
            V.append((cx + r * math.cos(a), cy + r * math.sin(a), z))
            N.append((math.cos(a), math.sin(a), 0.0))
            UV.append((a * r, z))
    for k in range(n):
        F.append((2 * k, 2 * k + 2, 2 * k + 3, 2 * k + 1))
    g.B.add(mat, np.array(V), F, np.array(UV), normals=np.array(N))


def clarifier(sid, rng):
    """A round settling tank: the concrete rim (walkable, +1.5) with a coping, the launder channel inside it behind
    a V-notch weir, the tank's scummy water, the centre pier with its feed well and drive, the full-span scraper
    bridge (a grating walkway on a truss, railed: no entry over the water), its end carriages on the rim, the
    scraper hangers and the skimmer arm, steps up at both ends; algae at the waterlines, grime and weeds outside."""
    cx, cy, r = S[sid]["at"]
    rim = Y + 1.5
    ring_wall(f"{sid}_rim", cx, cy, r - 0.6, r, Y - 0.3, rim, "PConcreteStain", n=40)
    annulus("PConcrete", cx, cy, r - 0.66, r + 0.06, rim + 0.012, 40)
    # the launder (r - 1.45 .. r - 0.6, lower water) behind the V-notch weir plate, and the tank water inside it
    water(g.circle(cx, cy, r - 1.45, 40), Y + 0.93)
    annulus("PAlgae", cx, cy, r - 1.45, r - 0.6, Y + 0.72, 40, uv_scale=6.0)
    vnotch_weir(cx, cy, r - 1.45, Y + 0.35, Y + 0.98)
    K.ring_decal("algae", cx, cy, r - 0.6, Y + 0.55, Y + 1.15, inward=True, seg_len=2.4)
    K.ring_decal("algae", cx, cy, r - 1.44, Y + 0.6, Y + 1.0, inward=False, seg_len=2.4)
    K.ring_decal("grime1", cx, cy, r, Y - 0.3, Y + 0.7, inward=False, seg_len=2.6)
    for k in range(9):                                    # floating scum, thicker toward the rim
        a = rng.uniform(0, 2 * math.pi)
        d0 = rng.uniform(3.0, r - 2.2)
        K.ground_decal("scum", (cx + d0 * math.cos(a), cy + d0 * math.sin(a)), Y + 0.936, rng.uniform(2.0, 4.0),
                       rng.uniform(2.0, 4.0), rng.uniform(0, 3.1))
    # the centre: pier, feed well skirt, turntable
    cyl("PConcreteDark", cx, cy, 1.5, Y + 0.6, rim - 0.15, 12, name=f"{sid}_drive")
    K.band("PGalv", cx, cy, Y + 0.55, Y + 1.25, 2.6, 28)
    K.ground_decal("scum", (cx, cy), Y + 0.94, 4.6, 4.6, 0.7)
    K.band("PSteel", cx, cy, rim - 0.35, rim - 0.15, 1.35, 24)
    # the bridge: a grating walkway (walkable) on a steel truss under it
    box("PGrating", cx - r, cy - 0.8, rim - 0.15, cx + r, cy + 0.8, rim, name=f"{sid}_bridge")
    for sd in (-1, 1):
        yy = cy + sd * 0.82
        g.beam("PSteel", (cx - r + 0.6, yy, rim - 0.55), (cx + r - 0.6, yy, rim - 0.55), 0.12, 0.14, collide=False)
        g.beam("PSteel", (cx - r + 0.3, yy, rim - 0.32), (cx + r - 0.3, yy, rim - 0.32), 0.1, 0.17, collide=False)
        xs = np.arange(cx - r + 1.2, cx + r - 1.0, 1.8)
        for i, xx in enumerate(xs):
            K.tube("PSteel", [(xx, yy, rim - 0.45), (xx, yy, rim - 0.15)], 0.03, 5)
            if i + 1 < len(xs):
                K.tube("PSteel", [(xx, yy, rim - 0.45), (xs[i + 1], yy, rim - 0.17)], 0.025, 5)
    for xx in np.arange(cx - r + 2.5, cx + r - 2.0, 3.0):  # cross beams
        g.beam("PSteel", (xx, cy - 0.85, rim - 0.4), (xx, cy + 0.85, rim - 0.4), 0.1, 0.12, collide=False)
    # the drive unit on the bridge's centre (cover on the walkway), its rail cage
    box("PPanelBlue", cx - 0.6, cy + 0.15, rim, cx + 0.6, cy + 0.75, rim + 0.9, name=f"{sid}_motor", visual=False)
    K.chamfer_box("PPanelBlue", (cx, cy + 0.45, rim), (1.15, 0.58, 0.55), 0.0, 0.05, collide=False)
    K.tube("PPanelBlue", [(cx - 0.55, cy + 0.45, rim + 0.68), (cx + 0.15, cy + 0.45, rim + 0.68)], 0.22, 12, cap=True)
    K.tube("PGalv", [(cx + 0.35, cy + 0.45, rim + 0.55), (cx + 0.35, cy + 0.45, rim + 0.9)], 0.12, 10, cap=True)
    K.palette_box("hazard", (cx, cy + 0.155, rim + 0.15), (0.9, 0.01, 0.12), 0.0)
    K.wall_decal("rust1", (cx - 0.3, cy + 0.155, rim + 0.5), (0, -1), 0.5, 0.5)
    # the scraper hangers down into the water, the skimmer arm trailing at the surface
    for xx in np.arange(cx - r + 2.0, cx + r - 1.5, 3.2):
        for sd in (-1, 1):
            K.tube("PSteel", [(xx, cy + sd * 0.7, rim - 0.4), (xx, cy + sd * 0.7, Y + 0.5)], 0.035, 5)
    a_sk = math.radians(25.0)
    g.beam("PYellow", (cx + 1.6 * math.cos(a_sk), cy - 1.6 * math.sin(a_sk) - 0.9, Y + 0.88),
           (cx + (r - 1.6) * math.cos(a_sk), cy - (r - 1.6) * math.sin(a_sk) - 0.9, Y + 0.88), 0.08, 0.22,
           collide=False)
    # the end carriages on the rim beside the bridge: wheel boxes and the drive motor at the east end
    for sx in (-1, 1):
        ex = cx + sx * (r - 0.3)
        for sd in (-1, 1):
            box("PYellow", ex - 0.28, cy + sd * 0.82 + (0.0 if sd > 0 else -0.36), rim, ex + 0.28,
                cy + sd * 0.82 + (0.36 if sd > 0 else 0.0), rim + 0.42, name=f"{sid}_carriage")
            K.palette_tube("rubber", [(ex, cy + sd * 1.0 - 0.06, rim + 0.16), (ex, cy + sd * 1.0 + 0.06, rim + 0.16)],
                           0.16, 10)
    K.tube("PPanelBlue", [(cx + r - 0.3, cy + 1.2, rim + 0.6), (cx + r - 0.3, cy + 1.75, rim + 0.6)], 0.17, 10,
           cap=True)
    for side in (-1, 1):
        rail((cx - r + 0.6, cy + side * 0.8), (cx + r - 0.6, cy + side * 0.8), rim, clip_top=rim + CLIP_TOP,
             name=f"{sid}_bridge_rail")
        ramp(f"{sid}_steps{side}", *( (cx + r, cy - 0.8, cx + r + 2.8, cy + 0.8) if side > 0
                                     else (cx - r - 2.8, cy - 0.8, cx - r, cy + 0.8)),
             Y, rim, "-x" if side > 0 else "+x", mat="PConcrete")
    # no entry: a clip ring on the rim's inner edge, open where the bridge meets it
    ring_wall(f"{sid}_noentry", cx, cy, r - 0.65, r - 0.55, rim, rim + CLIP_TOP, "PConcrete", n=40,
              gaps=((0.0, 1.8), (math.pi, 1.8)), kind="player_clip", visual=False)
    if sid == "S2":           # the broken, bent railing
        g.beam("PYellow", (cx + 3.0, cy + 0.8, rim + 1.0), (cx + 5.5, cy + 2.4, rim + 0.4), 0.05, 0.05, collide=False)
    # weeds round the foot of the rim, a few on the rim itself
    pts = [(cx + (r + 0.35) * math.cos(a), cy + (r + 0.35) * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 60)]
    K.weeds_along(pts, 1.1, rng, g.T.z, h=(0.3, 0.7), p=0.75)
    for k in range(10):
        a = rng.uniform(0, 2 * math.pi)
        rr = r - 0.3
        K.tuft(cx + rr * math.cos(a), cy + rr * math.sin(a), rim + 0.012, rng.uniform(0.15, 0.3),
               ["grass", "moss", "clover", "dry"][rng.integers(0, 4)], rng.uniform(0, 3))


def aeration_basin():
    """The aeration basin: four lanes between walkable walls and railed catwalks (no entry over the lanes). Lanes 1
    and 2 still hold scummy water, lanes 3 and 4 are drained to mud, puddles and weeds with the old waterline in
    algae on their walls. The inlet gantry along the north carries the penstock wheels, the air header and its drop
    pipes; divider 3 has collapsed between y 339 and 347: its catwalk hangs into lane 4 behind hazard tape."""
    x0, y0, x1, y1 = S["AB"]["at"]
    rng = np.random.default_rng(37)
    floor = Y - 3.3
    top = Y + 1.0
    cat = Y + 1.5
    for name, a, b in (("s", (x0, y0 + 0.4), (x1, y0 + 0.4)), ("e", (x1 - 0.4, y0), (x1 - 0.4, y1 - 1.6)),
                       ("w", (x0 + 0.4, y0), (x0 + 0.4, y1 - 1.6))):
        seg_box("PConcreteStain", a, b, floor - 0.3, top, 0.8, name=f"ab_wall_{name}")
    # the north wall is the gantry: wider, at catwalk height
    box("PConcreteStain", x0, y1 - 1.6, floor - 0.3, x1, y1, cat - 0.15, name="ab_wall_n")
    box("PGrating", x0, y1 - 1.6, cat - 0.15, x1, y1, cat, name="ab_gantry")
    lane = (x1 - x0) / 4
    for k in range(4):
        xa, xb = x0 + lane * k + (0.8 if k == 0 else 0.6), x0 + lane * (k + 1) - (0.8 if k == 3 else 0.6)
        if k < 2:
            wz = floor + 2.3
            water([(xa, y0 + 0.8), (xb, y0 + 0.8), (xb, y1 - 1.6), (xa, y1 - 1.6)], wz)
            for _ in range(6):
                K.ground_decal("scum", (rng.uniform(xa + 1, xb - 1), rng.uniform(y0 + 3, y1 - 4)), wz + 0.006,
                               rng.uniform(2, 4), rng.uniform(3, 6), rng.uniform(0, 3.1))
            K.ground_decal("scum", ((xa + xb) / 2, y1 - 2.6), wz + 0.007, xb - xa - 0.2, 2.0, 0.0)
        else:
            wz = floor + 0.3
            box("PMud", xa, y0 + 0.8, floor - 0.1, xb, y1 - 1.6, floor + 0.05, collide=False)
            for _ in range(7):
                K.ground_decal("puddle", (rng.uniform(xa + 1, xb - 1), rng.uniform(y0 + 3, y1 - 4)), floor + 0.06,
                               rng.uniform(1.5, 3.5), rng.uniform(2, 5), rng.uniform(0, 3.1), mat="PPuddle")
            K.weeds_patch((xa + xb) / 2, (y0 + y1) / 2, min(xb - xa, 20) / 2.2, 70, rng, lambda x, y: floor + 0.05,
                          h=(0.3, 0.9))
            for xx in (xa + 0.01, xb - 0.01):           # the old waterline in algae on both lane walls
                nrm = (1, 0) if xx == xa + 0.01 else (-1, 0)
                for yy in np.arange(y0 + 2.0, y1 - 2.0, 2.6):
                    K.wall_decal("algae", (xx, yy, floor + 2.75), nrm, 2.6, 1.1)
        # waterline algae on the lane walls of the full lanes, moss below the coping of all
        if k < 2:
            for xx, nrm in ((xa + 0.01, (1, 0)), (xb - 0.01, (-1, 0))):
                for yy in np.arange(y0 + 2.0, y1 - 2.0, 2.6):
                    K.wall_decal("algae", (xx, yy, wz + 0.4), nrm, 2.6, 0.9)
    for k in range(1, 4):
        x = x0 + lane * k
        if k == 3:   # the collapsed section: the wall broken down below the waterline between y 339 and 347
            box("PConcreteStain", x - 0.6, y0 + 0.8, floor - 0.3, x + 0.6, 339.0, cat - 0.15, name=f"ab_div{k}a")
            box("PConcreteStain", x - 0.6, 347.0, floor - 0.3, x + 0.6, y1 - 1.6, cat - 0.15, name=f"ab_div{k}b")
            box("PConcreteStain", x - 0.6, 339.0, floor - 0.3, x + 0.6, 347.0, floor + 0.8, name=f"ab_div{k}c")
            for ya, yb in ((y0 + 0.8, 339.0), (347.0, y1 - 1.6)):
                box("PGrating", x - 0.8, ya, cat - 0.15, x + 0.8, yb, cat, name=f"ab_cat{k}")
                for side in (-1, 1):
                    rail((x + side * 0.8, ya), (x + side * 0.8, yb), cat, clip_top=cat + CLIP_TOP,
                         name=f"ab_cat{k}_rail")
            for yy in (339.0, 347.0):          # the ends of the broken catwalk: no step into the gap
                rail((x - 0.8, yy), (x + 0.8, yy), cat, clip_top=cat + CLIP_TOP, name=f"ab_cat{k}_end")
                for zz, col in ((cat + 0.95, "hazard"), (cat + 0.55, "red")):
                    K.palette_tube(col, [(x - 0.8, yy + (0.05 if yy > 340 else -0.05), zz),
                                         (x + 0.8, yy + (0.05 if yy > 340 else -0.05), zz - 0.04)], 0.02, 4)
                K.sign((x, yy + (-0.06 if yy < 340 else 0.06)), (0, -1 if yy < 340 else 1), 0.45, 0.45, cat + 0.25, 2)
            # the broken wall ends: jagged concrete and rebar; rubble below in lane 4
            for yy, sg in ((339.0, 1), (347.0, -1)):
                for i in range(4):
                    zt = floor + 0.8 + (cat - 0.15 - floor - 0.8) * (1 - i / 4)
                    pts = [(x + sx * 0.6, yy + sg * (0.0 if i == 0 else 0.0), zt) for sx in (-1, 1)]
                    pts += [(x + sx * 0.6, yy + sg * (0.5 + 0.6 * i + rng.uniform(0, 0.3)), zt - 0.9) for sx in (-1, 1)]
                    pts += [(x + sx * 0.6, yy, zt - 1.2) for sx in (-1, 1)]
                    g.emit_hull("PConcreteStain", pts, collide=False)
                for i in range(6):
                    zz = floor + 1.0 + i * 0.6
                    K.tube("PSteel", [(x + rng.uniform(-0.5, 0.5), yy, zz),
                                      (x + rng.uniform(-0.5, 0.5), yy + sg * rng.uniform(0.3, 0.8), zz + rng.normal(0, 0.2))],
                           0.012, 4)
            for i in range(9):
                cx_, cy_ = x + rng.uniform(0.6, 3.5), rng.uniform(339.5, 346.5)
                rr = rng.uniform(0.3, 0.7)
                pts = [(cx_ + rr * math.cos(a) * rng.uniform(0.6, 1), cy_ + rr * math.sin(a) * rng.uniform(0.6, 1),
                        floor + (0.0 if j % 2 else rng.uniform(0.2, 0.6))) for j, a in
                       enumerate(np.linspace(0, 2 * math.pi, 8, endpoint=False))]
                g.emit_hull("PConcreteStain", pts, collide=False)
            # the fallen catwalk: one section still hinged at the 339 end, slumped into lane 4, its railing bent;
            # a second section lies flat in the mud
            P0 = np.array([x + 0.1, 339.3, cat - 0.12])
            P1 = np.array([x + 3.2, 345.6, floor + 0.35])
            dirv = K.unit(P1 - P0)
            side_v = K.unit(np.cross(dirv, [0, 0, 1.0]))
            pts = []
            for q in (P0, P1):
                for sv in (-0.75, 0.75):
                    pts += [q + side_v * sv, q + side_v * sv + np.array([0, 0, 0.06])]
            g.emit_hull("PGrating", pts, collide=False)
            for sv, bend in ((-0.75, 0.0), (0.75, 0.6)):
                base0 = P0 + side_v * sv
                base1 = P1 + side_v * sv
                posts = [base0 + (base1 - base0) * t for t in np.linspace(0.0, 1.0, 5)]
                for i, q in enumerate(posts):
                    lean = side_v * (bend * i / 4) * np.sign(sv)
                    K.tube("PYellow", [q, q + np.array([0, 0, 1.0]) + lean], 0.024, 6)
                K.tube("PYellow", [q + np.array([0, 0, 1.0]) + side_v * (bend * i / 4) * np.sign(sv)
                                   for i, q in enumerate(posts)], 0.022, 6)
            q0 = np.array([x + 3.0, 341.0, floor + 0.08])
            pts = [q0 + np.array([dx, dy, dz]) for dx in (0.0, 1.6) for dy in (0.0, 4.2) for dz in (0.0, 0.06)]
            g.emit_hull("PGrating", pts, collide=False)
            continue
        box("PConcreteStain", x - 0.6, y0 + 0.8, floor - 0.3, x + 0.6, y1 - 1.6, cat - 0.15, name=f"ab_div{k}")
        box("PGrating", x - 0.8, y0 + 0.8, cat - 0.15, x + 0.8, y1 - 1.6, cat, name=f"ab_cat{k}")
        for side in (-1, 1):
            rail((x + side * 0.8, y0 + 0.8), (x + side * 0.8, y1 - 1.6), cat, clip_top=cat + CLIP_TOP,
                 name=f"ab_cat{k}_rail")
    # the gantry's railing over the lanes, the perimeter walls' no-entry clips, steps up
    rail((x0 + 0.8, y1 - 1.6), (x1 - 0.8, y1 - 1.6), cat, clip_top=cat + CLIP_TOP, name="ab_gantry_rail")
    for a, b in (((x0 + 0.8, y0 + 0.8), (x1 - 0.8, y0 + 0.8)), ((x0 + 0.8, y0 + 0.8), (x0 + 0.8, y1 - 1.6)),
                 ((x1 - 0.8, y0 + 0.8), (x1 - 0.8, y1 - 1.6))):
        seg_box("PConcrete", a, b, top, top + CLIP_TOP, 0.1, name="ab_noentry", kind="player_clip", visual=False)
    ramp("ab_steps_sw", x0 - 2.6, y0 + 4.0, x0, y0 + 5.6, Y, top, "+x", mat="PConcrete")
    ramp("ab_steps_ne", x1, y1 - 1.6, x1 + 3.6, y1, Y, cat, "-x", mat="PConcrete")
    # the gantry's kit: a penstock wheel per lane by the railing, the air header along the north edge and its drop
    # pipes into the lanes
    K.pipe("PPanelBlue", [(x0 + 0.5, y1 - 0.35, cat + 0.45), (x1 - 0.5, y1 - 0.35, cat + 0.45)], 0.2, flanges=False)
    for k in range(4):
        xc = x0 + lane * (k + 0.5)
        box("PPanelBlue", xc - 0.18, y1 - 1.45, cat, xc + 0.18, y1 - 1.1, cat + 0.85, name="ab_penstock")
        K.tube("PGalv", [(xc, y1 - 1.27, cat + 0.85), (xc, y1 - 1.27, cat + 1.25)], 0.04, 6)
        pts = [(xc + 0.28 * math.cos(a), y1 - 1.27 + 0.28 * math.sin(a), cat + 1.0) for a in np.linspace(0, 2 * math.pi, 15)]
        K.tube("PYellow", pts, 0.022, 5)
        for dx in (-lane * 0.25, lane * 0.25):
            K.pipe("PGalv", [(xc + dx, y1 - 0.35, cat + 0.45), (xc + dx, y1 - 0.35, cat + 2.3),
                             (xc + dx, y1 - 2.0, cat + 2.3), (xc + dx, y1 - 2.0, floor + 0.6)], 0.09, flanges=False)
    # weathering: moss and grime on the outer walls, streaks below the copings, weeds along the foot
    for (a, b, nrm) in (((x0, y0), (x1, y0), (0, -1)), ((x1, y0), (x1, y1), (1, 0)), ((x0, y0), (x0, y1), (-1, 0))):
        K.wall_grime(a, b, nrm, Y - 0.3, 1.0, cell="grime1")
        K.wall_streaks(a, b, nrm, top, rng, every=4.0, h=(0.8, 1.2))
        K.weeds_along([a, b], 1.2, rng, g.T.z, h=(0.3, 0.8), p=0.8)


# ------------------------------------------------------------------ digesters, boiler, gas holder, blower house
def egg_profile(base, height, rmax, n=14):
    """The egg (bottom tip at base, top at base + height), as (z, r) bottom to top."""
    out = []
    for i in range(n + 1):
        th = math.pi * i / n
        z = base + (1 - math.cos(th)) / 2 * height
        r = rmax * math.sin(th) * (1 + 0.12 * math.sin(2 * th))
        out.append((z, max(r, 0.15)))
    return out


def egg_radius(profile, z):
    zs = [p[0] for p in profile]
    rs = [p[1] for p in profile]
    return float(np.interp(z, zs, rs))


def egg_dressing(sid, cx, cy, prof, gallery):
    """An egg's fittings (visual): insulation straps and a clad band, a caged ladder from the gallery up the shell
    to the vent, a manway, a side nozzle and the sludge pipe out of the bottom tip into the ground, rust below
    them."""
    rng = np.random.default_rng(53 if sid == "DG1" else 59)
    for z0, h in ((Y + 5.6, 0.1), (Y + 8.2, 0.1), (Y + 15.6, 0.1), (Y + 17.6, 0.1)):
        rr = egg_radius(prof, z0 + h / 2) + 0.03
        K.band("PGalv", cx, cy, z0, z0 + h, rr, 40)
    za, zb = Y + 9.4, Y + 11.2                             # the clad band below the gallery
    K.cone_band("PGalv", cx, cy, (za, egg_radius(prof, za) + 0.06), (zb, egg_radius(prof, zb) + 0.06), 40)
    # the caged ladder from the gallery up the north-west of the shell to the vent
    a = math.radians(135.0 if sid == "DG1" else 225.0)
    u = np.array([math.cos(a), math.sin(a)])
    t = np.array([-u[1], u[0]])
    zs = np.linspace(gallery + 0.1, Y + 20.6, 26)
    rails = {-1: [], 1: []}
    for z in zs:
        rr = egg_radius(prof, z) + 0.28
        for sd in (-1, 1):
            q = np.array([cx, cy]) + u * rr + t * 0.22 * sd
            rails[sd].append((q[0], q[1], z))
    for sd in (-1, 1):
        K.tube("PSteel", rails[sd], 0.025, 5)
    for i in range(0, len(zs), 1):
        K.tube("PSteel", [rails[-1][i], rails[1][i]], 0.016, 4)
    for i in range(2, len(zs) - 1, 3):                   # the cage hoops
        z = zs[i]
        rr = egg_radius(prof, z) + 0.28
        c0 = np.array([cx, cy]) + u * (rr + 0.38)
        hoop = [(c0[0] + math.cos(b) * 0.38 * u[0] + math.sin(b) * 0.38 * t[0],
                 c0[1] + math.cos(b) * 0.38 * u[1] + math.sin(b) * 0.38 * t[1], z)
                for b in np.linspace(-math.pi * 0.95, math.pi * 0.95, 11)]
        K.tube("PSteel", hoop, 0.015, 4)
    # the manway on the lower shell (south-east), bolted
    am = math.radians(-40.0)
    zm = Y + 6.6
    rm = egg_radius(prof, zm)
    um = np.array([math.cos(am), math.sin(am)])
    c0 = np.array([cx, cy]) + um * (rm - 0.1)
    c1 = np.array([cx, cy]) + um * (rm + 0.35)
    K.tube("PEgg", [(c0[0], c0[1], zm), (c1[0], c1[1], zm)], 0.45, 16)
    K.tube("PGalv", [(c1[0], c1[1], zm), (c1[0] + um[0] * 0.08, c1[1] + um[1] * 0.08, zm)], 0.56, 16, cap=True)
    for k in range(10):
        b = 2 * math.pi * k / 10
        q = c1 + um * 0.09 + np.array([-um[1], um[0]]) * 0.48 * math.cos(b)
        K.palette_box("chrome", (q[0], q[1], zm + 0.48 * math.sin(b) - 0.02), (0.05, 0.05, 0.05), am)
    K.wall_decal("rust1", (c1[0] + um[0] * 0.1, c1[1] + um[1] * 0.1, zm - 0.5), um, 0.8, 1.6)
    # a side nozzle with an elbow down to a valve on the plinth, the sludge main from the bottom tip
    an = math.radians(200.0 if sid == "DG1" else 160.0)
    zn = Y + 4.6
    rn = egg_radius(prof, zn)
    un = np.array([math.cos(an), math.sin(an)])
    q0 = np.array([cx, cy]) + un * (rn - 0.2)
    q1 = np.array([cx, cy]) + un * (rn + 1.0)
    K.pipe("PGalv", [(q0[0], q0[1], zn), (q1[0], q1[1], zn), (q1[0], q1[1], Y + 1.0)], 0.22)
    K.pipe("PGalv", [(cx, cy, Y + 2.7), (cx, cy, Y + 1.5), (cx - 6.2, cy, Y + 1.5), (cx - 6.2, cy, Y - 0.4)], 0.3)
    seg_box("PGalv", (cx - 5.6, cy), (cx - 1.0, cy), Y + 1.2, Y + 1.8, 0.6, name=f"{sid}_sludge_main", visual=False)
    for k in range(3):
        a2 = rng.uniform(0, 2 * math.pi)
        z2 = Y + rng.uniform(3.5, 5.0)
        r2 = egg_radius(prof, z2) + 0.01
        K.wall_decal("rust3", (cx + r2 * math.cos(a2), cy + r2 * math.sin(a2), z2), (math.cos(a2), math.sin(a2)),
                     1.4, 1.8)


def digesters():
    tw = S["DG_T"]["at"]
    gallery = Y + 12.0
    for sid in ("DG1", "DG2"):
        cx, cy, r = S[sid]["at"]
        prof = egg_profile(Y + 2.5, 19.0, r - 1.6, n=28)
        # the egg: one curved, non-walkable shell (players slide off it; no flat top to stand on), its painted
        # stainless plates mapped once round it (the two eggs turned differently)
        lathe("PEgg", cx, cy, prof, n=40, walkable=False, name=f"{sid}_shell", unit_uv=True,
              u0=0.0 if sid == "DG1" else 0.37)
        egg_dressing(sid, cx, cy, prof, gallery)
        cyl("PConcrete", cx, cy, 5.2, Y - 0.3, Y + 1.0, 20, name=f"{sid}_base")
        K.ring_decal("grime0", cx, cy, 5.2, Y - 0.3, Y + 0.7, inward=False, seg_len=2.0)
        legs = []
        for k in range(6):
            a = 2 * math.pi * k / 6 + 0.3
            p0 = (cx + 4.6 * math.cos(a), cy + 4.6 * math.sin(a), Y + 1.0)
            p1 = (cx + 3.8 * math.cos(a), cy + 3.8 * math.sin(a), Y + 5.6)
            pts = [(p[0] + dx, p[1] + dy, p[2]) for p in (p0, p1) for dx in (-0.2, 0.2) for dy in (-0.2, 0.2)]
            g.emit_hull("PSteel", pts, name=f"{sid}_leg")
            box("PSteel", p0[0] - 0.35, p0[1] - 0.35, Y + 1.0, p0[0] + 0.35, p0[1] + 0.35, Y + 1.08, collide=False)
            legs.append((p0, p1))
        for k in range(6):                                 # X bracing between neighbouring legs
            (a0, a1), (b0, b1) = legs[k], legs[(k + 1) % 6]
            for t0, t1 in ((0.15, 0.85), (0.85, 0.15)):
                qa = np.array(a0) + (np.array(a1) - np.array(a0)) * t0
                qb = np.array(b0) + (np.array(b1) - np.array(b0)) * t1
                K.tube("PSteel", [qa, qb], 0.05, 6)
        cyl("PSteel", cx, cy, 0.3, Y + 21.1, Y + 23.5, 8, name=f"{sid}_vent", walkable=False)
        K.tube("PGalv", [(cx, cy, Y + 23.5), (cx, cy, Y + 23.7)], 0.45, 12, cap=True)
        # the gallery ring at +12 (grating), railed, joined to the stair tower
        ri = egg_radius(prof, gallery) + 0.05
        ring_wall(f"{sid}_gallery", cx, cy, ri, ri + 1.4, gallery - 0.15, gallery, "PGrating", n=28)
        n = 28
        for k in range(n):
            a0, a1 = 2 * math.pi * k / n, 2 * math.pi * (k + 1) / n
            pa = (cx + (ri + 1.4) * math.cos(a0), cy + (ri + 1.4) * math.sin(a0))
            pb = (cx + (ri + 1.4) * math.cos(a1), cy + (ri + 1.4) * math.sin(a1))
            mid_y = (pa[1] + pb[1]) / 2
            if tw[1] - 0.5 < mid_y < tw[3] + 0.5 and tw[0] - 1 < (pa[0] + pb[0]) / 2 < tw[2] + 1:
                continue                                       # open toward the tower
            rail(pa, pb, gallery, name=f"{sid}_gallery_rail")
    # the stair tower between the eggs to the gallery (the flight above has collapsed), the pipe bridge over
    x0, y0, x1, y1 = tw
    for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        box("PSteel", px - 0.12, py - 0.12, Y - 0.2, px + 0.12, py + 0.12, gallery + 1.1, name="dg_tower_post",
            walkable=False)
    switchback("dg_tower", x0, y0, x1, y1, Y, gallery, 6)
    box("PSteel", x0, y0, gallery - 0.15, x1, y1, gallery, name="dg_tower_top")
    box("PSteel", x0 + 2.0, y0 - 2.8, gallery - 0.15, x1 - 2.0, y0, gallery - 0.005, name="dg_bridge_s")
    box("PSteel", x0 + 2.0, y1, gallery - 0.15, x1 - 2.0, y1 + 2.8, gallery - 0.005, name="dg_bridge_n")
    pts = [(x0 + 1.0, y0 + 1.4, gallery + 0.2), (x0 + 2.2, y0 + 1.4, gallery + 0.2), (x0 + 1.0, y0 + 4.0, gallery + 1.8),
           (x0 + 2.2, y0 + 4.0, gallery + 1.8), (x0 + 1.0, y0 + 1.4, gallery + 0.35), (x0 + 2.2, y0 + 1.4, gallery + 0.35)]
    g.emit_hull("PSteel", pts, collide=False)                  # the broken stub of the next flight
    rail((x0, y0), (x0, y1), gallery, name="dg_tower_rail")
    rail((x1, y0), (x1, y1), gallery, name="dg_tower_rail")
    # the gas main between the egg tops: two pipes on a frame standing on the stair tower's posts
    for xx, zz, rr in ((876.4, Y + 18.6, 0.28), (877.6, Y + 18.3, 0.2)):
        y_a = S["DG2"]["at"][1] + egg_radius(egg_profile(Y + 2.5, 19.0, S["DG2"]["at"][2] - 1.6, n=28), zz) - 0.3
        y_b = S["DG1"]["at"][1] - egg_radius(egg_profile(Y + 2.5, 19.0, S["DG1"]["at"][2] - 1.6, n=28), zz) + 0.3
        K.pipe("PGalv", [(xx, y_a, zz), (xx, y_b, zz)], rr)
    for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        K.tube("PSteel", [(px, py, gallery + 1.1), (px, py, Y + 18.0)], 0.1, 6)
    for py in (y0, y1):
        g.beam("PSteel", (x0, py, Y + 17.85), (x1, py, Y + 17.85), 0.2, 0.2, collide=False)
    g.beam("PSteel", (877.0, y0, Y + 17.85), (877.0, y1, Y + 17.85), 0.2, 0.2, collide=False)


def boiler_house():
    x0, y0, x1, y1 = S["BH"]["at"]
    rng = np.random.default_rng(17)
    t = 0.3
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="bh_floor")
    walls = loop_walls(x0, y0, x1, y1)
    ops = dict(north=[(8.0, 9.4, Y + 0.15, Y + 2.5)], west=[(6.0, 7.4, Y + 0.15, Y + 2.5), (2.0, 4.0, Y + 3.0, Y + 4.5)],
               south=[(4.0, 6.0, Y + 3.0, Y + 4.5)], east=[(5.0, 7.0, Y + 3.0, Y + 4.5)])
    rust = []
    for side, (a, b) in walls.items():
        wall(f"bh_{side}", a, b, Y - 0.3, Y + 6.4, t, "PBrick", ops[side], glass="Glass", rng=rng,
             dress=dict(floors=[Y + 0.15], sill="PConcrete", glazing=(3, 3), leaf="PSteel"))
        strip("PConcreteStain", a, b, t, 0.06, Y - 0.3, Y + 0.6, [(o[0] - 0.1, o[1] + 0.1) for o in ops[side]
                                                                 if o[2] < Y + 0.5])
        strip("PBrick", a, b, t, 0.09, Y + 5.7, Y + 6.0)
        strip("PConcrete", a, b, t, 0.1, Y + 6.3, Y + 6.45)
        rust += [(a, b, o[0], o[1], o[2]) for o in ops[side] if o[2] > Y + 1.0]
    box("PConcrete", x0, y0, Y + 6.0, x1, y1, Y + 6.3, name="bh_roof")
    for k, by in enumerate((300.0, 305.5)):
        pts = []
        for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
            for bx in (848.5, 856.0):
                pts.append((bx, by + 1.1 * math.cos(a), Y + 1.4 + 1.1 * math.sin(a)))
        g.emit_hull("PPanelBlue", pts, name=f"bh_boiler{k}")
        K.pipe("PGalv", [(856.0, by, Y + 1.8), (857.5, by, Y + 1.8), (857.5, by, Y + 4.6), (858.5, 297.6 + 0.0 * k,
                                                                                                Y + 4.6)], 0.16)
    cyl("PBrick", 858.5, 297.6, 0.75, Y, Y + 14.0, 12, name="bh_chimney", walkable=False)
    K.band("PConcrete", 858.5, 297.6, Y + 13.6, Y + 14.0, 0.84, 12)
    K.disc("PWinFrame", 858.5, 297.6, Y + 14.0, 0.84, 12)
    K.ring_decal("soot1", 858.5, 297.6, 0.78, Y + 11.4, Y + 13.6, inward=False, seg_len=0.8)
    weather_walls(walls, t, Y - 0.3, Y + 6.3, rng, rust_sills=rust, grime_proud=0.062)
    corner_downpipes(x0, y0, x1, y1, Y + 6.3, Y, t, proud=0.07)
    K.sign((x0 + 8.0, y1 + t / 2), (0, 1), 0.9, 0.9, Y + 2.7, 2)


def gas_holder():
    cx, cy, r = S["GHD"]["at"]
    prof = [(Y - 0.2, r), (Y + 2.5, r), (Y + 3.6, r * 0.93), (Y + 4.6, r * 0.75), (Y + 5.4, r * 0.48),
            (Y + 6.0, r * 0.12)]
    lathe("PConcreteStain", cx, cy, prof, n=24, walkable=False, name="gas_holder")


def blower_house():
    x0, y0, x1, y1 = S["BL"]["at"]
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="bl_floor")
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    for side, (a, b) in walls.items():
        doors = dict(west=[(6.0, 8.0, Y + 0.15, Y + 2.6)], east=[(6.0, 8.0, Y + 0.15, Y + 2.6)]).get(side, [])
        wall(f"bl_{side}_plinth", a, b, Y - 0.3, Y + 1.0, 0.3, "PConcrete", doors)
        wall(f"bl_{side}", a, b, Y + 1.0, Y + 5.0, 0.08, "PSheet",
             [(d[0], d[1], Y + 1.0, d[3]) for d in doors])
    box("PSheet", x0 - 0.2, y0 - 0.2, Y + 5.0, x1 + 0.2, y1 + 0.2, Y + 5.2, name="bl_roof")
    for k, bx in enumerate((825.0, 830.0, 835.0)):
        box("PPanelBlue", bx, 322.0, Y + 0.15, bx + 2.5, 323.6, Y + 1.8, name=f"bl_blower{k}")
        K.pipe("PGalv", [(bx + 1.25, 323.6, Y + 1.2), (bx + 1.25, 325.0, Y + 1.2), (bx + 1.25, 325.0, Y + 4.4),
                         (bx + 1.25, y1 + 1.5, Y + 4.4)], 0.22)
    rng = np.random.default_rng(19)
    for xx in (825.5, 829.5, 833.5, 837.5):                 # intake louvres in the sheet walls
        K.louvre((xx, y0 - 0.04), (0, -1), 1.6, 1.2, Y + 2.4)
        K.louvre((xx, y1 + 0.04), (0, 1), 1.6, 1.2, Y + 2.4)
    weather_walls(walls, 0.3, Y - 0.3, Y + 5.0, rng, grime="grime1", grime_proud=0.0)
    corner_downpipes(x0, y0, x1, y1, Y + 5.0, Y, 0.3, proud=0.05)
    for side, (a, b) in walls.items():
        doors = dict(west=[(6.0, 8.0, Y + 0.15, Y + 2.6)], east=[(6.0, 8.0, Y + 0.15, Y + 2.6)]).get(side, [])
        for o in doors:
            K.frame_opening(a, (np.asarray(b) - np.asarray(a)), outward(a, b), 0.3, o[0], o[1], o[2], o[3], True, rng)
            K.door_leaf(a, (np.asarray(b) - np.asarray(a)), outward(a, b), 0.3, o[0], o[1], o[2], o[3], rng,
                        mat="PSheet")


# ------------------------------------------------------------------ beds, sheds, store, outfall, racks
def drying_beds():
    for k, (x0, y0, x1, y1) in enumerate(S["BEDS"]["at"]):
        for side, (a, b) in enumerate((((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x0, y1), (x0, y0)))):
            seg_box("PConcreteStain", a, b, Y - 0.3, Y + 0.8, 0.3, name=f"bed{k}_w{side}")
        # the north wall with a 3 m gap (the loader's way in)
        mx = (x0 + x1) / 2
        seg_box("PConcreteStain", (x0, y1), (mx - 1.5, y1), Y - 0.3, Y + 0.8, 0.3, name=f"bed{k}_n")
        seg_box("PConcreteStain", (mx + 1.5, y1), (x1, y1), Y - 0.3, Y + 0.8, 0.3, name=f"bed{k}_n")
        box("Dirt", x0 + 0.15, y0 + 0.15, Y + 0.01, x1 - 0.15, y1 - 0.15, Y + 0.06, collide=False)
        # dried, cracked sludge; the older beds grown over with weeds, rain standing in the low corners
        rng = np.random.default_rng(71 + k)
        for _ in range(10):
            K.ground_decal("crack", (rng.uniform(x0 + 2, x1 - 2), rng.uniform(y0 + 2, y1 - 2)), Y + 0.065,
                           rng.uniform(3.0, 5.0), rng.uniform(3.0, 5.0), rng.uniform(0, 3.1))
        for _ in range(2):
            K.ground_decal("puddle", (rng.uniform(x0 + 2, x1 - 2), rng.uniform(y0 + 2, y1 - 2)), Y + 0.07,
                           rng.uniform(2.0, 4.0), rng.uniform(1.5, 3.0), rng.uniform(0, 3.1), mat="PPuddle")
        if k in (0, 2, 3, 5):
            K.weeds_patch((x0 + x1) / 2, (y0 + y1) / 2, 9.0, [140, 0, 60, 220, 0, 90][k], rng,
                          lambda x, y: Y + 0.06, h=(0.3, 1.0))
        K.weeds_along([(x0, y0 - 0.3), (x1, y0 - 0.3)], 0.9, rng, g.T.z, h=(0.3, 0.8), p=0.8)


def shed(name, x0, y0, x1, y1, h, doors, mat="PSheet"):
    """A steel-framed shed: a concrete kerb, sheet walls (bullets pass), columns, a sheet roof; framed doors, a
    roller shutter box over a wide opening, louvres, gutters and downpipes, weathering."""
    rng = np.random.default_rng(int(abs(x0 * 7 + y0 * 13)) % 9973)
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name=f"{name}_floor")
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    for side, (a, b) in walls.items():
        ops = doors.get(side, [])
        wall(f"{name}_{side}_kerb", a, b, Y - 0.3, Y + 0.45, 0.3, "PConcrete", [(o[0], o[1], o[2], o[3]) for o in ops])
        wall(f"{name}_{side}", a, b, Y + 0.45, Y + h, 0.08, mat, [(o[0], o[1], max(o[2], Y + 0.45), o[3]) for o in ops])
        L = float(np.hypot(b[0] - a[0], b[1] - a[1]))
        d = (np.asarray(b) - np.asarray(a)) / L
        for s in np.arange(0.0, L + 0.01, 6.0):
            p = np.asarray(a) + d * s
            box("PSteel", p[0] - 0.15, p[1] - 0.15, Y + 0.15, p[0] + 0.15, p[1] + 0.15, Y + h, name=f"{name}_col")
        n = outward(a, b)
        for o in ops:
            big = o[1] - o[0] > 3.0
            K.frame_opening(a, d, n, 0.3, o[0], o[1], o[2], o[3], True, rng, fw=0.12 if big else 0.07)
            if big:                                        # a roller shutter, rolled up into its box
                c = np.asarray(a) + d * ((o[0] + o[1]) / 2) + n * 0.25
                g.emit_box("PGalv", (c[0], c[1], o[3] + 0.05), (o[1] - o[0] + 0.3, 0.45, 0.45), math.atan2(d[1], d[0]),
                           collide=False)
            elif rng.random() < 0.7:
                K.door_leaf(a, d, n, 0.3, o[0], o[1], o[2], o[3], rng, mat="PSheet")
        for s in np.arange(3.0, L - 2.0, 9.0):
            if not any(o[0] - 1.0 < s < o[1] + 1.0 for o in ops):
                q = np.asarray(a) + d * s + n * 0.04
                K.louvre(q, n, 1.2, 0.9, Y + h - 1.4)
    box(mat, x0 - 0.3, y0 - 0.3, Y + h, x1 + 0.3, y1 + 0.3, Y + h + 0.2, name=f"{name}_roof")
    for xx in (x0 - 0.3, x1 + 0.3):
        K.tube("PGalv", [(xx, y0 - 0.3, Y + h - 0.05), (xx, y1 + 0.3, Y + h - 0.05)], 0.08, 8)
    corner_downpipes(x0, y0, x1, y1, Y + h, Y, 0.3, proud=0.2)
    weather_walls(walls, 0.3, Y - 0.3, Y + h, rng, grime="grime0", grime_proud=0.0)


def press_shed_and_workshop():
    x0, y0, x1, y1 = S["PS"]["at"]
    F = Y + 0.15
    shed("ps", x0, y0, x1, y1, 7.0, dict(north=[(7.0, 13.0, F, F + 4.5)], south=[(4.0, 5.4, F, F + 2.4)],
                                         east=[(26.0, 27.4, F, F + 2.4)]))
    P = Y + 2.5
    box("PSteel", 862.5, 200.0, P - 0.2, 870.5, 226.0, P, name="ps_platform")
    for py in (200.5, 213.0, 225.5):
        for px in (863.0, 870.0):
            box("PSteel", px - 0.12, py - 0.12, F, px + 0.12, py + 0.12, P - 0.2, name="ps_platform_col")
    rail((862.5, 200.0), (862.5, 219.0), P, name="ps_platform_rail")
    ramp("ps_stair", 861.0, 219.0, 862.5, 226.0, F, P, "+y")
    for k, py in enumerate((203.0, 213.0)):
        box("PPanelBlue", 864.0, py, P, 869.0, py + 2.4, P + 1.8, name=f"ps_press{k}")
    x0, y0, x1, y1 = S["WS"]["at"]
    shed("ws", x0, y0, x1, y1, 6.0, dict(east=[(10.0, 16.0, F, F + 1.2), (23.0, 24.4, F, F + 2.4)],
                                         north=[(7.0, 8.4, F, F + 2.4)]))
    M = Y + 3.0
    box("PSteel", x0 + 0.2, y0 + 0.2, M - 0.15, x1 - 0.2, y0 + 6.0, M, name="ws_mezz")
    rail((x0 + 0.2, y0 + 6.0), (x1 - 5.0, y0 + 6.0), M, name="ws_mezz_rail")
    ramp("ws_stair", x1 - 2.0, y0 + 6.0, x1 - 0.4, y0 + 13.0, M, F, "+y")
    for bx in (874.0, 879.0):
        box("PWoodDesk", bx, 225.0, F, bx + 3.0, 226.0, F + 0.9, name="ws_bench")
    # the half-open roller door (a crouch gap under it)
    box("PSheet", x1 - 0.05, y0 + 10.0, F + 1.2, x1 + 0.1, y0 + 16.0, F + 4.5, name="ws_roller")


def chemical_store():
    x0, y0, x1, y1 = S["CS"]["at"]
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="cs_floor")
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    ops = dict(north=[(6.0, 7.4, Y + 0.15, Y + 2.4)], south=[(3.0, 7.0, Y + 0.15, Y + 3.0)], east=[], west=[])
    rng = np.random.default_rng(29)
    for side, (a, b) in walls.items():
        wall(f"cs_{side}", a, b, Y - 0.3, Y + 4.5, 0.25, "PConcrete", ops[side], rng=rng,
             dress=dict(floors=[Y + 0.15], leaf="PPanelBlue", leaf_p=0.5))
    box("PConcrete", x0, y0, Y + 4.3, x1, y1, Y + 4.55, name="cs_roof")
    weather_walls(walls, 0.25, Y - 0.3, Y + 4.55, rng, moss="north")
    K.sign((739.0, y0 - 0.125), (0, -1), 0.9, 0.9, Y + 3.2, 2)
    K.sign((744.6, y0 - 0.125), (0, -1), 0.9, 0.9, Y + 3.2, 2)
    corner_downpipes(x0, y0, x1, y1, Y + 4.5, Y, 0.25)
    for bx in (737.6, 739.0, 744.6, 746.0):
        prop("ibc_tank", bx, 263.05, Y + 0.15, front=(0, -1))
    box("PConcrete", x0 + 0.5, 261.8, Y + 0.15, x1 - 0.5, 262.0, Y + 0.45, name="cs_bund")


def outfall():
    P = [tuple(p) for p in S["OF"]["at"]]
    d0 = Y - 1.3
    for a, b in zip(P[:-1], P[1:]):
        for side in (-1, 1):
            off = np.array([0.0, side * 0.9])
            seg_box("PConcrete", np.array(a) + off, np.array(b) + off, d0 - 0.3, Y + 0.05, 0.2, name="of_wall")
        box("PConcreteDark", min(a[0], b[0]), 271.2, d0 - 0.3, max(a[0], b[0]), 272.8, d0, name="of_floor")
        # the terrain has a hole along the channel (terrain.py): cap its edges outside the walls at yard level
        for ya, yb in ((269.9, 271.0), (273.0, 274.1)):
            box("PSlab", min(a[0], b[0]), ya, Y - 0.25, max(a[0], b[0]), yb, Y + 0.03, name="of_cap")
    box("PSteel", 689.5, 270.8, Y - 0.05, 696.5, 273.2, Y + 0.06, name="of_plate")
    box("PConcrete", 641.0, 269.5, d0 - 1.5, 643.0, 274.5, Y + 0.4, name="of_headwall_a")
    for bx in np.arange(643.2, 645.0, 0.3):
        box("PSteel", bx, 271.1, d0, bx + 0.05, 272.9, Y - 0.1, collide=False)


def pipe_racks():
    """The pipe racks: steel portal frames carrying flanged pipes and a cable tray (overhead, visual), the old
    rack between the boiler house and the digesters likewise."""
    for x in (686.5, 693.25, 700.0):
        box("PSteel", x - 0.15, 344.5, Y, x + 0.15, 345.5, Y + 5.2, name="pr1_col")
        g.beam("PSteel", (x, 343.9, Y + 4.35), (x, 346.1, Y + 4.35), 0.2, 0.2, collide=False)
    K.pipe("PPanelBlue", [(684.0, 344.6, Y + 4.82), (703.0, 344.6, Y + 4.82)], 0.26)
    K.pipe("PGalv", [(684.0, 345.45, Y + 4.74), (703.0, 345.45, Y + 4.74)], 0.18)
    box("PGalv", 684.0, 343.95, Y + 4.55, 703.0, 344.2, Y + 4.62, collide=False)
    for y in (299.0, 323.0):
        for x in (860.6, 865.0, 869.2):
            box("PSteel", x - 0.1, y - 0.1, Y, x + 0.1, y + 0.1, Y + 2.6, name="pr3_col")
        K.pipe("PGalv", [(860.0, y, Y + 2.85), (869.5, y, Y + 2.85)], 0.24)


def road_edges(r):
    """A road's polyline (open) and its mitred half-width offsets (left normals) per point."""
    P = np.asarray(r["pts"], float)
    closed = np.allclose(P[0], P[-1])
    if closed:
        P = P[:-1]
    n_pts = len(P)
    left = []
    for i in range(n_pts):
        prev = P[i - 1] if (closed or i > 0) else None
        nxt = P[(i + 1) % n_pts] if (closed or i < n_pts - 1) else None
        dirs = []
        if prev is not None:
            dirs.append((P[i] - prev) / np.linalg.norm(P[i] - prev))
        if nxt is not None:
            dirs.append((nxt - P[i]) / np.linalg.norm(nxt - P[i]))
        nrm = [np.array([-dd[1], dd[0]]) for dd in dirs]
        m = sum(nrm) / len(nrm)
        m = m / np.linalg.norm(m)
        scale = 1.0 / max(float(m @ nrm[0]), 0.3)
        left.append(m * scale)
    idx = list(range(n_pts)) + ([0] if closed else [])
    return P, left, idx


def flat_quad(mat, q, z, rep_=None):
    """A flat, upward quad (four 2D corners, counter-clockwise from above) at height z."""
    rep_ = rep_ or g.mat_uv_scale(mat)
    V = np.array([(x, y, z) for x, y in q])
    g.B.add(mat, V, [(0, 1, 2, 3)], np.array([(x / rep_, y / rep_) for x, y in q]),
            normals=np.tile([0, 0, 1.0], (4, 1)))


def roads():
    """The ring road, the gate apron and the weir yard road: patched asphalt ribbons on the gravel pad (visual; the
    terrain is the floor), mitred at the joints so no two pieces overlap, with kerbs along their edges (visual)."""
    for ri, r in enumerate(PLAN["roads"]):
        P, left, idx = road_edges(r)
        w = r["width"] / 2
        V, F, UV = [], [], []
        for k in range(len(idx) - 1):
            i, j = idx[k], idx[k + 1]
            q = [P[i] - left[i] * w, P[j] - left[j] * w, P[j] + left[j] * w, P[i] + left[i] * w]
            base = len(V)
            V += [(x, y, Y + 0.03 + 0.004 * ri) for x, y in q]       # ribbons that meet never share a plane
            UV += [(x / g.mat_uv_scale("PAsphalt"), y / g.mat_uv_scale("PAsphalt")) for x, y in q]
            F.append((base, base + 1, base + 2, base + 3))
            for sd in (-1, 1):                             # kerbs: low concrete strips on both edges
                a = P[i] + left[i] * sd * (w + 0.08)
                b = P[j] + left[j] * sd * (w + 0.08)
                seg_box("Kerb", a, b, Y - 0.05, Y + 0.1 + 0.002 * (k % 2), 0.16, collide=False)
        V = np.array(V)
        g.B.add("PAsphalt", V, F, np.array(UV), normals=np.tile([0, 0, 1.0], (len(V), 1)))


def ground(rng):
    """The plant's ground (area 6 of the art pass), all visual on the gravel pad: concrete yards with expansion
    joints round the buildings, coarse gravel strips along the fence and round the tanks, covered channels between
    the tanks, weeds in the joints, cracks, kerbs and fence, patches and cracks in the asphalt, puddles and oil,
    drive marks from the gates."""
    z_yard = Y + 0.014
    yards = [(816.0, 346.0, 874.0, 385.0),            # the control building's yard
             (646.0, 331.0, 654.0, 371.0),            # round the pump house (never over its hatch)
             (684.0, 331.0, 692.0, 371.0),
             (654.0, 359.0, 684.0, 371.0),
             (646.0, 326.0, 692.0, 331.0),
             (641.0, 314.0, 693.0, 326.0),            # the weir yard
             (842.0, 288.0, 889.5, 337.0),            # the digesters, boiler house and gas holder
             (818.0, 315.0, 842.0, 339.0),            # the blower house
             (848.0, 188.0, 889.5, 247.0),            # the press shed and workshop yard
             (731.0, 253.0, 753.0, 269.3)]            # the chemical store
    for k, (x0, y0, x1, y1) in enumerate(yards):
        flat_quad("PYard", [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z_yard + 0.002 * k)
        # weeds in the expansion joints (every 4 m, where the texture has them) and along the yard's edges
        for xx in np.arange(math.ceil(x0 / 4.0) * 4.0, x1, 4.0):
            for yy in np.arange(y0 + rng.uniform(0, 3), y1, rng.uniform(3.0, 7.0)):
                if rng.random() < 0.45:
                    K.tuft(xx + rng.normal(0, 0.05), yy, z_yard, rng.uniform(0.15, 0.4),
                           ["grass", "grass2", "clover", "moss", "dry"][rng.integers(0, 5)], rng.uniform(0, 3))
        for yy in np.arange(math.ceil(y0 / 4.0) * 4.0, y1, 4.0):
            for xx in np.arange(x0 + rng.uniform(0, 3), x1, rng.uniform(3.0, 7.0)):
                if rng.random() < 0.45:
                    K.tuft(xx, yy + rng.normal(0, 0.05), z_yard, rng.uniform(0.15, 0.4),
                           ["grass", "grass3", "clover", "rosette"][rng.integers(0, 4)], rng.uniform(0, 3))
        K.weeds_along([(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)], 0.9, rng, g.T.z, h=(0.3, 0.8), p=0.85)
        for _ in range(int((x1 - x0) * (y1 - y0) / 220)):
            c = (rng.uniform(x0 + 1.5, x1 - 1.5), rng.uniform(y0 + 1.5, y1 - 1.5))
            K.ground_decal(["crack", "crack", "oil", "litter"][rng.integers(0, 4)], c, z_yard + 0.03,
                           rng.uniform(1.6, 3.2), rng.uniform(1.6, 3.2), rng.uniform(0, 3.1))
        for _ in range(int((x1 - x0) * (y1 - y0) / 500) + 1):
            c = (rng.uniform(x0 + 2, x1 - 2), rng.uniform(y0 + 2, y1 - 2))
            K.ground_decal("puddle", c, z_yard + 0.032, rng.uniform(1.4, 3.4), rng.uniform(1.2, 2.6),
                           rng.uniform(0, 3.1), mat="PPuddle")
    # the roads: asphalt patches and cracks, weeds along the kerbs, puddles
    for ri, r in enumerate(PLAN["roads"]):
        P, left, idx = road_edges(r)
        w = r["width"] / 2
        zr = Y + 0.03 + 0.004 * ri + 0.012
        for k in range(len(idx) - 1):
            a, b = P[idx[k]], P[idx[k + 1]]
            L = float(np.linalg.norm(b - a))
            d = (b - a) / L
            nrm = np.array([-d[1], d[0]])
            yaw = math.atan2(d[1], d[0])
            for s_ in np.arange(rng.uniform(2, 10), L - 2, rng.uniform(9, 16)):
                c = a + d * s_ + nrm * rng.uniform(-w + 1.2, w - 1.2)
                kind = ["patch", "patch", "crack", "crack", "oil"][rng.integers(0, 5)]
                K.ground_decal(kind, c, zr + 0.002 * (int(s_) % 3), rng.uniform(1.4, 3.0), rng.uniform(1.4, 3.6),
                               yaw + rng.normal(0, 0.1))
            for s_ in np.arange(rng.uniform(5, 30), L - 3, rng.uniform(25, 45)):
                c = a + d * s_ + nrm * rng.uniform(-w + 1.5, w - 1.5)
                K.ground_decal("puddle", c, zr + 0.008, rng.uniform(1.6, 3.6), rng.uniform(1.2, 2.4),
                               rng.uniform(0, 3.1), mat="PPuddle")
            for sd in (-1, 1):
                K.weeds_along([a + nrm * sd * (w + 0.3), b + nrm * sd * (w + 0.3)], 0.8, rng, g.T.z, h=(0.25, 0.7),
                              p=0.7)
    # coarse gravel along the fence (inside) and round the tanks, weeds in it
    poly = np.asarray(next(q for q in g.L["pois"] if q["id"] == "PLANT")["poly"], float)
    poly = np.vstack([poly, poly[:1]])
    pts, _ = g.resample(poly, 4.0)
    cen = poly[:-1].mean(0)
    for a, b in zip(pts[:-1], pts[1:]):
        d = K.unit([b[0] - a[0], b[1] - a[1], 0.0])[:2]
        nrm = np.array([-d[1], d[0]])
        if np.dot(nrm, cen - (a + b) / 2) < 0:
            nrm = -nrm
        q = [a + nrm * 0.4, b + nrm * 0.4, b + nrm * 3.0, a + nrm * 3.0]
        if np.cross(q[1] - q[0], q[3] - q[0]) < 0:
            q = [q[1], q[0], q[3], q[2]]
        zz = max(g.T.z(*a), g.T.z(*b)) + 0.012
        if abs(zz - Y) < 0.3:
            flat_quad("PGravel", [tuple(v) for v in q], zz)
        K.weeds_along([a + nrm * 0.8, b + nrm * 0.8], 0.7, rng, g.T.z, h=(0.3, 1.0), p=0.85,
                      kinds=["grass", "grass2", "grass3", "dry", "dry2", "seed", "seed2", "thistle", "rosette2"])
    for sid in ("P1", "P2", "S1", "S2"):
        cx, cy, r = S[sid]["at"]
        annulus("PGravel", cx, cy, r - 0.05, r + 1.6, Y + 0.01, 48, uv_scale=2.0)
    # covered channels between the clarifiers and the basin: a concrete strip with grating covers
    for P in ([(733.5, 361.0), (751.0, 361.0)], [(733.5, 296.0), (745.0, 296.0), (745.0, 330.0), (751.0, 330.0)],
              [(785.0, 318.5), (785.0, 303.0), (790.0, 296.0)]):
        for a, b in zip(P[:-1], P[1:]):
            seg_box("PConcrete", a, b, Y - 0.1, Y + 0.05, 1.3, collide=False)
            a2, b2 = np.asarray(a, float), np.asarray(b, float)
            L = float(np.linalg.norm(b2 - a2))
            d = (b2 - a2) / L
            for s_ in np.arange(1.0, L - 0.8, 2.4):
                c = a2 + d * s_
                g.emit_box("PGrating", (c[0], c[1], Y + 0.05), (1.0, 0.9, 0.015), math.atan2(d[1], d[0]),
                           collide=False)
    # drive marks: from the north gate down the apron and west along the ring, from the east gate into the
    # workshop yard, from the weir gate along the weir yard road
    zt = lambda x, y: Y + 0.05                                       # noqa: E731
    K.track_decal("tyres", [(857.5, 401.0), (857.5, 389.5), (845.0, 388.6), (828.0, 388.2), (806.0, 387.6)], 3.6, zt)
    K.track_decal("tyres", [(855.0, 388.0), (852.0, 384.5), (852.0, 382.6)], 3.6, zt)
    K.track_decal("tyres", [(905.0, 251.0), (891.0, 250.4), (878.0, 249.6), (872.0, 242.0), (872.5, 232.0)], 3.6, zt)
    K.track_decal("tyres", [(640.0, 316.6), (652.0, 321.7), (668.0, 322.0), (690.0, 322.0)], 3.6, zt)


def vehicles(rng):
    g.vehicle(np.array([800.0, 248.5]), 0.0, rng, "plant_tanker", kind="lorry")
    prop("suv_car_slate", 846.5, 391.8, Y, yaw=97.0)
    prop("burnt_car", 884.0, 236.5, Y, yaw=8.0)
    box("PYellow", 860.0, 231.5, Y, 862.6, 232.7, Y + 2.1, name="plant_forklift")
    prop("skip", 866.5, 232.2, Y, yaw=4.0)


def breach_panels(poly):
    """The breaches' palisade panels (catalog palisade_fence_panel, their own collision): B1 three panels down
    flat, B3 one bent in by a fallen poplar, B4 two flattened by a runaway skip, B5 two cut and folded back."""
    P = np.asarray(poly, float)
    for gt in PLAN["gates"]:
        if gt["kind"] != "breach" or gt["id"] == "B2":
            continue
        c = np.array(gt["at"], float)
        i = int(np.argmin(np.linalg.norm(P[:-1] - c, axis=1) + np.linalg.norm(P[1:] - c, axis=1)
                          - np.linalg.norm(P[1:] - P[:-1], axis=1)))
        d = K.unit([*(P[i + 1] - P[i]), 0.0])[:2]
        n_in = np.array([-d[1], d[0]])
        if np.dot(n_in, P[:-1].mean(0) - c) < 0:
            n_in = -n_in
        yaw = math.degrees(math.atan2(d[1], d[0]))
        z = float(g.T.z(*c))
        # tilt about the panel's x by +90 lays it down toward its local -y, i.e. world (sin yaw, -cos yaw)
        fall = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw))])
        flat_in = 90.0 if np.dot(fall, n_in) > 0 else -90.0
        w = gt["w"]
        if gt["id"] == "B1":
            for k, sx in enumerate((-2.6, 0.2, 2.9)):
                q = c + d * sx + (n_in if k != 1 else -n_in) * 0.15
                prop("palisade_fence_panel", q[0], q[1], z + 0.02, yaw=yaw + (k - 1) * 6.0,
                     tilt=(flat_in if k != 1 else -flat_in, 0.0))
        elif gt["id"] == "B3":
            q = c + d * 0.3
            prop("palisade_fence_panel", q[0], q[1], z, yaw=yaw, tilt=(flat_in * 0.6, 0.0))
        elif gt["id"] == "B4":
            for sx in (-1.4, 1.5):
                q = c + d * sx + n_in * 0.1
                prop("palisade_fence_panel", q[0], q[1], z + 0.02, yaw=yaw + sx * 4.0, tilt=(flat_in, 0.0))
            q = c + n_in * 4.2 + d * 0.8
            prop("skip", q[0], q[1], z, yaw=yaw + 25.0)
        elif gt["id"] == "B5":
            for sgn in (-1, 1):                         # each swung 70 deg inward about the gap's edge
                hinge = c + d * sgn * (w / 2 + 0.05)
                dirv = K.unit([*(math.cos(math.radians(70.0)) * (-sgn * d) + math.sin(math.radians(70.0)) * n_in),
                               0.0])[:2]
                q = hinge + dirv * 1.45
                prop("palisade_fence_panel", q[0], q[1], z, yaw=math.degrees(math.atan2(dirv[1], dirv[0])))


def dress_plant(rng):
    """The plant's catalog dressing outside the control building (area 7 of the art pass)."""
    yy = Y
    # the pump house: valves on its discharge main, a ground pipe run on toward the clarifiers, a control
    # cabinet, a cable drum, pallets and drums by the roller door, pendant lamps under the trusses, lanterns
    prop("pipe_valve", 688.0, 337.0, yy, front=(0, 1))
    prop("pipe_run_6m", 691.2 + 3.0, 335.1, yy, yaw=0.0)
    prop("pipe_run_6m", 697.4 + 3.0, 335.1, yy, yaw=0.0)
    prop("pipe_elbow", 704.4, 335.1, yy, yaw=0.0)
    prop("control_cabinet", 689.4, 352.8, yy, front=(1, 0))
    prop("control_cabinet", 689.4, 354.0, yy, front=(1, 0))
    prop("cable_drum", 667.5, 328.0, yy, yaw=28.0)
    for k in range(3):
        prop("timber_pallet", 650.6, 351.6, yy + 0.17 * k, yaw=90.0 + rng.normal(0, 4))
    prop("pallet_empty", 650.6, 353.4, yy, yaw=95.0)
    for k, (dx, dy) in enumerate(((0.0, 0.0), (0.7, 0.2), (0.25, 0.75))):
        prop("oil_drum", 651.0 + dx, 337.0 + dy, yy, yaw=rng.uniform(0, 360))
    for x in (662.0, 676.0):
        for y in (339.0, 343.0, 355.0):
            prop("pendant_cage", x, y, Y + 7.3 - 0.45, front=(0, -1))
    prop("wall_lantern", 666.5, 359.0 + 0.2, Y + 2.7, front=(0, 1))
    prop("wall_lantern", 684.0 + 0.2, 347.0, Y + 2.7, front=(1, 0))
    prop("wall_lantern", 654.0 - 0.2, 341.6, Y + 4.6, front=(-1, 0))
    prop("control_cabinet", 651.6, 323.6, yy, front=(1, 0))                       # by the gate house
    # the clarifiers: cabinets by their steps, valves on the channels to the basin
    prop("control_cabinet", 734.6, 364.4, yy, front=(0, -1))
    prop("control_cabinet", 734.6, 289.6, yy, front=(0, 1))
    prop("control_cabinet", 792.6, 296.4, yy, front=(0, -1))
    prop("pipe_valve", 749.0, 327.6, yy, front=(-1, 0))
    prop("pipe_valve", 731.5, 358.2, yy, front=(0, 1))
    # the basin: cones by the collapse on the gantry, loose railings in the mud of lane 4
    for k in range(3):
        prop("traffic_cone", 800.2 + 0.7 * k, 374.4, Y + 1.5, yaw=rng.uniform(0, 360))
    prop("traffic_cone", 801.9, 373.8, Y + 1.5, yaw=20.0, tilt=(90.0, 0.0))
    prop("railing_2m", 806.0, 343.0, Y - 3.3 + 0.08, yaw=62.0, tilt=(88.0, 0.0))
    prop("railing_2m", 809.5, 349.0, Y - 3.3 + 0.08, yaw=-20.0, tilt=(-86.0, 0.0))
    # the control building's yard: the standby generator and its fuel tank, bins, bollards, a hydrant
    prop("generator_standby", 878.6, 366.0, yy, yaw=90.0)
    prop("fuel_tank_bunded", 878.4, 375.4, yy, yaw=90.0)
    prop("drum_cluster", 876.0, 357.0, yy, yaw=0.0)
    for k in range(3):
        prop("wheelie_bin", 843.2 + 0.75 * k, 349.6, yy, front=(0, -1), tilt=(90.0, 0.0) if k == 2 else None)
    for x in (855.2, 856.4, 857.6, 858.8):
        prop("bollard_steel", x, 385.3, yy)
    prop("bin_bag_heap", 840.8, 349.3, yy, yaw=10.0)
    # the digesters and the boiler house: gas bottles, drums, a ground pipe run, valves on the sludge mains
    for k in range(4):
        prop("gas_bottle", 845.3, 300.0 + 0.36 * k, yy, yaw=rng.uniform(0, 360))
    prop("drum_cluster", 862.0, 313.6, yy, yaw=180.0)
    prop("pipe_run_6m", 864.6, 311.0, yy, yaw=0.0)
    prop("pipe_valve", 870.0, 323.4, yy, front=(-1, 0))
    prop("pipe_valve", 870.0, 298.6, yy, front=(-1, 0))
    # the workshop and press shed yard: pallets and bags, drums, tyres, scrap, a site generator, a light tower,
    # lamps in the sheds, jerry cans on the bench
    for k in range(4):
        prop("pallet_empty", 851.0, 222.0, yy + 0.17 * k, yaw=rng.normal(0, 5))
    for k in range(2):
        prop("timber_pallet", 851.0, 225.6, yy + 0.17 * k, yaw=rng.normal(0, 5))
    prop("cement_bag_pallet", 850.8, 210.0, yy, yaw=8.0)
    prop("cement_bag_pallet", 850.6, 211.4, yy, yaw=-4.0)
    prop("wood_crate", 852.0, 230.6, yy, yaw=12.0)
    prop("drum_cluster", 889.4, 205.0, yy, yaw=90.0)
    prop("oil_drum", 870.4, 231.2, yy, yaw=40.0)
    prop("oil_drum", 869.7, 231.6, yy, yaw=10.0, tilt=(90.0, 0.0))
    prop("tyre_stack", 889.8, 216.5, yy, yaw=90.0)
    prop("scrap_heap", 893.0, 192.5, yy, yaw=30.0)
    prop("generator_site", 851.6, 201.0, yy, yaw=0.0)
    prop("light_tower", 846.0, 243.0, yy, yaw=35.0)
    prop("jerry_cans", 875.4, 225.5, Y + 1.05, yaw=0.0)
    for x, y, h in ((862.5, 205.0, 7.0), (862.5, 220.0, 7.0), (879.5, 205.0, 6.0), (879.5, 220.0, 6.0)):
        prop("pendant_cage", x, y, Y + h, front=(0, -1))
    # the chemical store's yard
    prop("drum_cluster", 733.6, 259.0, yy, yaw=90.0)
    prop("ibc_tank", 750.4, 258.6, yy, yaw=90.0)
    prop("ibc_tank", 750.4, 259.9, yy, yaw=92.0)
    # street lamps along the ring road and hydrants by it
    for x, y, yawd in ((735.0, 390.6, -90.0), (790.0, 391.6, -90.0), (895.0, 300.0, 180.0), (895.0, 360.0, 180.0),
                       (800.0, 246.0, 90.0), (720.0, 246.0, 90.0), (689.0, 300.0, 0.0)):
        prop("street_lamp", x, y, g.T.z(x, y), yaw=yawd)
    for x, y in ((826.0, 390.6), (895.2, 330.0), (760.0, 246.0)):
        prop("fire_hydrant", x, y, g.T.z(x, y))


# ------------------------------------------------------------------ the fence
def fence():
    poly = np.asarray(next(p for p in g.L["pois"] if p["id"] == "PLANT")["poly"], float)
    poly = np.vstack([poly, poly[:1]])
    gaps = [(np.array(gt["at"], float), gt["w"], gt["id"]) for gt in PLAN["gates"] if gt["id"] != "B2"]
    culvert = np.array(next(gt["at"] for gt in PLAN["gates"] if gt["id"] == "B2"), float)
    pts, _ = g.resample(poly, 2.5)
    rng = np.random.default_rng(23)
    for a, b in zip(pts[:-1], pts[1:]):
        mid = (a + b) / 2
        hit = [gp for gp in gaps if np.linalg.norm(mid - gp[0]) < gp[1] / 2 + 0.2]
        if hit:
            gid = hit[0][2]
            continue
        za, zb = g.T.z(*a), g.T.z(*b)
        near_culvert = np.linalg.norm(mid - culvert) < 2.0
        base = Y if near_culvert else min(za, zb)
        top = max(za, zb) if not near_culvert else Y
        # posts, rails, pales (see-through: bullets and sight pass), a player clip to the top (jetpacks hop it)
        box("PFence", a[0] - 0.05, a[1] - 0.05, za - 0.3, a[0] + 0.05, a[1] + 0.05, za + 2.5, collide=False)
        for zz in (0.3, 2.15):
            g.beam("PFence", (a[0], a[1], za + zz), (b[0], b[1], zb + zz), 0.05, 0.07, collide=False)
        L = float(np.linalg.norm(b - a))
        d = (b - a) / L
        for s in np.arange(0.12, L, 0.22):
            p = a + d * s
            z = za + (zb - za) * s / L
            z0 = Y + 0.05 if near_culvert else z           # over the culvert the pales stop at the yard
            g.emit_box("PFence", (p[0], p[1], z0), (0.07, 0.02, z + 2.4 - z0), math.atan2(d[1], d[0]), collide=False)
        lo = Y + 0.05 if near_culvert else base - 0.3
        seg_box("PFence", a, b, lo, top + 2.5, 0.12, name="plant_fence", kind="player_clip", visual=False)
    breach_panels(poly)
    # the gate leaves: K7 slid aside, GW swung open, GE jammed half across its opening
    for gt in PLAN["gates"]:
        if gt["kind"] != "gate":
            continue
        c = np.array(gt["at"], float)
        z = g.T.z(*c)
        if gt["id"] == "GE":
            box("PFence", c[0] - 0.06, c[1] - 3.0, z, c[0] + 0.06, c[1] + 1.4, z + 2.4, name="ge_leaf",
                kind="player_clip")
        elif gt["id"] == "K7":
            box("PFence", c[0] + 4.2, c[1] - 0.3, z, c[0] + 12.0, c[1] - 0.18, z + 2.4, collide=False)
        else:
            box("PFence", c[0] + 0.4, c[1] + 3.0, z, c[0] + 0.52, c[1] + 4.6, z + 2.0, collide=False)


# ------------------------------------------------------------------ the weir crossing's cover pieces
class Frame:
    """A piece's local frame on the deck: x along the span (d), y across toward the piece's railing (out), z up
    from the deck top."""

    def __init__(self, p, d, out, z):
        self.p, self.d, self.o, self.z = np.asarray(p, float), K.unit(d), K.unit(out), z
        self.yaw = math.atan2(self.d[1], self.d[0])

    def __call__(self, x, y, z=0.0):
        q = self.p + self.d * x + self.o * y
        return (float(q[0]), float(q[1]), self.z + z)

    def xy(self, x, y):
        q = self.p + self.d * x + self.o * y
        return (float(q[0]), float(q[1]))


def handwheel(Fr, x, y, z, r, axis="y", mat="PYellow"):
    """A handwheel in the local frame: rim, four spokes and a hub, its axle along the local axis."""
    pts = []
    for k in range(17):
        a = 2 * math.pi * k / 16
        if axis == "y":
            pts.append(Fr(x + r * math.cos(a), y, z + r * math.sin(a)))
        else:
            pts.append(Fr(x + r * math.cos(a), y + r * math.sin(a), z))
    K.tube(mat, pts, 0.025, 6)
    for k in range(4):
        a = math.pi / 4 + math.pi / 2 * k
        q = (x + r * math.cos(a), y, z + r * math.sin(a)) if axis == "y" else (x + r * math.cos(a), y + r * math.sin(a), z)
        K.tube(mat, [Fr(x, y, z), Fr(*q)], 0.015, 5)
    K.palette_tube("black", [Fr(x, y - 0.06, z), Fr(x, y + 0.06, z)] if axis == "y" else
                   [Fr(x, y, z - 0.06), Fr(x, y, z + 0.06)], 0.05, 8)


def gearbox_housing(Fr, lx, ly, h, nm, rng):
    """A sluice-gate gearbox on its plinth: the painted cast housing with a bolted lid, a geared motor, the
    handwheel toward the walkway, the gate stem rising out of the top in its threaded cover tube."""
    K.chamfer_box("PConcrete", Fr(0, 0), (lx, ly, 0.3), Fr.yaw, 0.03, collide=False)
    K.chamfer_box("PPanelBlue", Fr(0, 0.05, 0.3), (lx - 0.2, ly - 0.25, 0.85), Fr.yaw, 0.06, collide=False)
    K.chamfer_box("PPanelBlue", Fr(0, 0.05, 1.15), (lx - 0.35, ly - 0.4, 0.12), Fr.yaw, 0.03, collide=False)
    for k in range(6):                                       # the lid's bolts
        K.palette_box("chrome", Fr(-0.5 + 0.2 * k, -ly / 2 + 0.28, 1.27), (0.04, 0.04, 0.03), Fr.yaw)
    K.tube("PYellow", [Fr(0.1, 0.1, 1.27), Fr(0.1, 0.1, 1.5)], 0.26, 14, cap=True)
    K.tube("PGalv", [Fr(0.1, 0.1, 1.5), Fr(0.1, 0.1, h + 0.25)], 0.075, 10, cap=True)
    K.tube("PGalv", [Fr(0.1, 0.1, h + 0.25), Fr(0.1, 0.1, h + 0.45)], 0.04, 6)
    K.tube("PPanelBlue", [Fr(-lx / 2 + 0.15, 0.15, 0.75), Fr(-lx / 2 - 0.25, 0.15, 0.75)], 0.2, 12, cap=True)
    handwheel(Fr, 0.1, -ly / 2 + 0.05, 0.85, 0.32, axis="y")
    K.palette_box("hazard", Fr(0.35, -ly / 2 + 0.12, 0.95), (0.25, 0.01, 0.18), Fr.yaw)
    K.wall_decal("rust1", Fr(-0.3, -ly / 2 + 0.115, 1.12), -Fr.o, 0.5, 0.7)
    g.emit_hull("PPanelBlue", [Fr(sx * lx / 2, sy * ly / 2, z) for sx in (-1, 1) for sy in (-1, 1) for z in (0.0, h)],
                name=nm, visual=False)


def sandbags(Fr, lx, ly, h, nm, rng):
    """A sandbag wall: courses of filled bags in bond, two deep, stepping in toward the top."""
    bag_l, bag_w, bag_h = 0.58, 0.36, 0.17
    courses = int(round(h / bag_h))
    for c in range(courses):
        n = 3 if c < courses - 2 else 2
        x0 = -n * bag_l / 2 + (0.12 if c % 2 else -0.06)                 # each course in bond on the last
        for k in range(n):
            for row in ((-0.2, 0.2) if c < courses - 1 else (0.0,)):
                cx = x0 + bag_l * (k + 0.5) + rng.normal(0, 0.02)
                cy = row + rng.normal(0, 0.015)
                z0 = c * bag_h
                yaw = rng.normal(0, 0.06)
                pts = []
                for i in range(10):
                    a = 2 * math.pi * i / 10
                    ex, ey = math.cos(a) * bag_l / 2, math.sin(a) * bag_w / 2
                    ex *= 1.0 if abs(math.cos(a)) < 0.9 else 0.92
                    rx = ex * math.cos(yaw) - ey * math.sin(yaw)
                    ry = ex * math.sin(yaw) + ey * math.cos(yaw)
                    pts.append(Fr(cx + rx, cy + ry, z0 + 0.01))
                    pts.append(Fr(cx + rx * 0.85, cy + ry * 0.8, z0 + bag_h))
                pts.append(Fr(cx, cy, z0 + bag_h + 0.035))
                g.emit_hull("PSandbag", pts, collide=False)
    g.emit_hull("PSandbag", [Fr(sx * lx / 2 * (1.0 if z == 0 else 0.7), sy * ly / 2, z) for sx in (-1, 1)
                             for sy in (-1, 1) for z in (0.0, h)], name=nm, visual=False)


def booth(Fr, lx, ly, h, nm, rng):
    """The weir's control booth: steel lower panels, windows all round (one smashed) in dark frames, a door to
    the walkway, the roof with an overhang, a small AC unit, a sign blank; a control panel and a stool inside."""
    K.chamfer_box("PConcrete", Fr(0, 0), (lx + 0.1, ly + 0.1, 0.12), Fr.yaw, 0.02, collide=False)
    t = 0.05
    for (ax, ay, bx, by, inward) in ((-lx / 2, -ly / 2, lx / 2, -ly / 2, 1), (lx / 2, -ly / 2, lx / 2, ly / 2, 1),
                                     (lx / 2, ly / 2, -lx / 2, ly / 2, 1), (-lx / 2, ly / 2, -lx / 2, -ly / 2, 1)):
        a2, b2 = Fr.xy(ax, ay), Fr.xy(bx, by)
        seg_box("PPanelBlue", a2, b2, Fr.z + 0.12, Fr.z + 1.0, t, collide=False)
        seg_box("PPanelBlue", a2, b2, Fr.z + 2.0, Fr.z + h - 0.15, t, collide=False)
        seg_box("Glass", a2, b2, Fr.z + 1.0, Fr.z + 2.0, 0.01, collide=False)
    for sx in (-1, 1):
        for sy in (-1, 1):
            g.emit_box("PWinFrame", Fr(sx * (lx / 2 - 0.03), sy * (ly / 2 - 0.03)), (0.08, 0.08, h - 0.15), Fr.yaw,
                       collide=False)
    for z in (1.0, 2.0):
        for a2, b2 in ((Fr.xy(-lx / 2, -ly / 2 - 0.03), Fr.xy(lx / 2, -ly / 2 - 0.03)),
                       (Fr.xy(-lx / 2, ly / 2 + 0.03), Fr.xy(lx / 2, ly / 2 + 0.03))):
            seg_box("PWinFrame", a2, b2, Fr.z + z - 0.03, Fr.z + z + 0.03, 0.04, collide=False)
    # the door on the walkway side (inner, -y), ajar
    hinge = Fr.xy(-0.3, -ly / 2 - 0.03)
    dv = np.array(Fr.xy(0.25, -ly / 2 - 0.5)) - np.array(hinge)
    c = np.array(hinge) + dv / 2
    g.emit_box("PPanelBlue", (c[0], c[1], Fr.z + 0.13), (float(np.linalg.norm(dv)), 0.04, 1.95),
               math.atan2(dv[1], dv[0]), collide=False)
    K.chamfer_box("PRoof", Fr(0, 0, h - 0.15), (lx + 0.35, ly + 0.35, 0.15), Fr.yaw, 0.02, collide=False)
    K.palette_box("grey", Fr(lx / 2 + 0.12, 0.2, 1.5), (0.22, 0.55, 0.4), Fr.yaw)
    sgn = Fr(0, -ly / 2 - 0.2, h - 0.15)
    K.sign(sgn[:2], -Fr.o, 1.0, 0.3, Fr.z + h - 0.48, 0)
    K.chamfer_box("PConsole", Fr(0.1, ly / 2 - 0.3, 0.12), (lx - 0.4, 0.45, 0.9), Fr.yaw, 0.02, collide=False)
    K.palette_box("black", Fr(-0.4, -0.1, 0.12), (0.3, 0.3, 0.5), Fr.yaw)
    g.emit_hull("PPanelBlue", [Fr(sx * lx / 2, sy * ly / 2, z) for sx in (-1, 1) for sy in (-1, 1) for z in (0.0, h)],
                name=nm, visual=False)


def cart(Fr, lx, ly, h, nm, rng):
    """A stalled maintenance cart: a yellow chassis on four wheels, a bench seat, the steering column, a canopy
    on posts, a cargo bed with a toolbox and a coil of hose, lamps."""
    wz, wr = 0.27, 0.27
    for sx in (-0.72, 0.72):
        for sy in (-0.48, 0.48):
            K.palette_tube("rubber", [Fr(sx, sy - 0.11, wz), Fr(sx, sy + 0.11, wz)], wr, 14)
            sg = 1.0 if sy > 0 else -1.0
            K.palette_tube("chrome", [Fr(sx, sy + 0.1 * sg, wz), Fr(sx, sy + 0.125 * sg, wz)], 0.12, 10)
    K.chamfer_box("PYellow", Fr(0, 0, 0.32), (lx, ly - 0.15, 0.36), Fr.yaw, 0.05, collide=False)
    K.chamfer_box("PYellow", Fr(lx / 2 - 0.3, 0, 0.68), (0.55, ly - 0.2, 0.3), Fr.yaw, 0.08, collide=False)  # bonnet
    K.palette_box("white", Fr(lx / 2 + 0.005, -0.38, 0.78), (0.03, 0.14, 0.1), Fr.yaw)
    K.palette_box("white", Fr(lx / 2 + 0.005, 0.38, 0.78), (0.03, 0.14, 0.1), Fr.yaw)
    K.chamfer_box("PWinFrame", Fr(0.05, 0, 0.68), (0.5, ly - 0.25, 0.22), Fr.yaw, 0.04, collide=False)       # seat
    K.chamfer_box("PWinFrame", Fr(-0.16, 0, 0.9), (0.1, ly - 0.25, 0.42), Fr.yaw, 0.03, collide=False)
    K.palette_tube("black", [Fr(0.62, 0.2, 0.9), Fr(0.48, 0.2, 1.22)], 0.025, 6)
    K.palette_tube("black", [Fr(0.48 + 0.15 * math.cos(a), 0.2 + 0.15 * math.sin(a), 1.22) for a in
                             np.linspace(0, 2 * math.pi, 13)], 0.015, 5)
    for sx in (-0.28, 0.82):
        for sy in (-0.52, 0.52):
            K.tube("PGalv", [Fr(sx, sy, 0.68), Fr(sx, sy, h - 0.06)], 0.025, 6)
    K.chamfer_box("PYellow", Fr(0.27, 0, h - 0.07), (1.3, ly - 0.1, 0.07), Fr.yaw, 0.02, collide=False)
    # the cargo bed: floor, low sides, a toolbox, a coiled hose
    g.emit_box("PSteel", Fr(-0.75, 0, 0.68), (0.85, ly - 0.2, 0.05), Fr.yaw, collide=False)
    for sy in (-1, 1):
        g.emit_box("PSteel", Fr(-0.75, sy * (ly / 2 - 0.12), 0.73), (0.85, 0.04, 0.22), Fr.yaw, collide=False)
    g.emit_box("PSteel", Fr(-1.16, 0, 0.73), (0.04, ly - 0.2, 0.22), Fr.yaw, collide=False)
    K.palette_box("red", Fr(-0.85, -0.15, 0.73), (0.5, 0.26, 0.24), Fr.yaw)
    hose = [Fr(-0.55 + 0.18 * math.cos(a), 0.22 + 0.18 * math.sin(a), 0.76 + 0.012 * a) for a in np.linspace(0, 6 * math.pi, 40)]
    K.palette_tube("green", hose, 0.022, 5)
    K.wall_decal("rust1", Fr(-lx / 2 + 0.1, -ly / 2 + 0.07, 0.66), -Fr.o, 0.6, 0.3)
    g.emit_hull("PYellow", [Fr(sx * lx / 2, sy * (ly / 2 - 0.05), z) for sx in (-1, 1) for sy in (-1, 1)
                            for z in (0.0, h)], name=nm, visual=False, phys="sheet_metal")


def debris(Fr, lx, ly, h, nm, rng):
    """A debris pile: broken concrete, two slabs of buckled grating, an I-beam propped across them, rebar."""
    for k in range(7):
        cx, cy = rng.uniform(-lx / 2 + 0.25, lx / 2 - 0.25), rng.uniform(-ly / 2 + 0.25, ly / 2 - 0.25)
        r = rng.uniform(0.18, 0.35)
        pts = [Fr(cx + r * rng.uniform(0.6, 1.0) * math.cos(a), cy + r * rng.uniform(0.6, 1.0) * math.sin(a),
                  rng.uniform(0.0, 0.05) if i % 2 == 0 else rng.uniform(0.15, 0.45))
               for i, a in enumerate(np.linspace(0, 2 * math.pi, 9, endpoint=False))]
        g.emit_hull("PConcreteStain", pts, collide=False)
    for (x0, x1, z0, z1, yy) in ((-0.75, 0.35, 0.05, 0.62, 0.1), (-0.1, 0.8, 0.5, 0.08, -0.15)):
        pts = []
        for x, z in ((x0, z0), (x1, z1)):
            for y in (yy - 0.45, yy + 0.45):
                pts += [Fr(x, y, z), Fr(x, y, z + 0.04)]
        g.emit_hull("PGrating", pts, collide=False)
    # the I-beam: web and two flanges, propped from the deck up onto the pile
    a3, b3 = (-0.8, -0.3, 0.06), (0.75, 0.35, 0.78)
    for dz, w, hh in ((0.0, 0.18, 0.025), (0.1, 0.02, 0.18), (0.255, 0.18, 0.025)):
        g.beam("PSteel", Fr(a3[0], a3[1], a3[2] + dz), Fr(b3[0], b3[1], b3[2] + dz), w, hh, collide=False)
    for k in range(5):
        x, y = rng.uniform(-0.5, 0.5), rng.uniform(-0.4, 0.4)
        K.tube("PSteel", [Fr(x, y, 0.2), Fr(x + rng.normal(0, 0.3), y + rng.normal(0, 0.2), 0.55 + rng.uniform(0, 0.4))],
               0.012, 5)
    K.ground_decal("crack", Fr.xy(0.0, 0.0), Fr.z + 0.006, 2.4, 2.4, Fr.yaw)
    g.emit_hull("PConcreteDark", [Fr(sx * lx / 2, sy * ly / 2, 0.0) for sx in (-1, 1) for sy in (-1, 1)] +
                [Fr(sx * lx / 4, sy * ly / 4, h) for sx in (-1, 1) for sy in (-1, 1)], name=nm, visual=False)


# ------------------------------------------------------------------ the weir crossing
def weir_deck(module, top):
    """The 3.2 m service deck over the weir (replacing the 1.4 m catwalk) with its seven cover pieces, alternating
    sides, and the gate hoist frames on the upstream pier line. Returns (deck centre, half width) for the clips."""
    global g
    g = module
    K.g = module
    a, b, d, nn, yaw, L_ = g.span_frame("C3", 0.0)
    off = PLAN["weir"]["catwalk_offset"]
    W = PLAN["weir"]["deck_w"]
    # the deck: the span runs west to east; "upstream" is north (+nn when nn points north)
    up = nn if nn[1] > 0 else -nn
    mid = (a + b) / 2
    cw = mid + up * off
    global WEIR
    WEIR = (cw, top, up, d)
    obox("PConcrete", cw, L_ + 1.0, W, top - 0.35, 0.35, yaw, name="c3_deck")
    for side in (-1, 1):
        p = cw + up * side * (W / 2 - 0.05)
        rail(p - d * (L_ / 2 + 0.5), p + d * (L_ / 2 + 0.5), top, mat="PSteel", name=f"c3_rail{side}")
    rng = np.random.default_rng(31)
    for k, c in enumerate(PLAN["weir"]["cover"]):
        lx, ly, h = c["size"]
        side = up * c["side"]
        p = a + d * c["s"] + up * off + side * (W / 2 - ly / 2 - 0.12)
        what = c["what"]
        nm = f"c3_cover{k + 1}"
        Fr = Frame(p, d, side, top)
        if "gearbox" in what:
            gearbox_housing(Fr, lx, ly, h, nm, rng)
        elif "sandbag" in what:
            sandbags(Fr, lx, ly, h, nm, rng)
        elif "cable drum" in what:
            # the catalog's cable drum (its own collision) with a railing panel toppled flat beside it
            q = Fr(0.0, 0.08)
            prop("cable_drum", q[0], q[1], top, yaw=math.degrees(Fr.yaw))
            q = Fr(1.75, -0.3)
            prop("railing_2m", q[0], q[1], top + 0.02, yaw=math.degrees(Fr.yaw),
                 tilt=(-80.0 if np.cross(np.append(d, 0), np.append(side, 0))[2] > 0 else 80.0, 0.0))
            K.ground_decal("oil", Fr.xy(-0.4, 0.3), top + 0.004, 1.2, 1.0, Fr.yaw)
        elif "kiosk" in what:
            booth(Fr, lx, ly, h, nm, rng)
        elif "cart" in what:
            cart(Fr, lx, ly, h, nm, rng)
        else:
            debris(Fr, lx, ly, h, nm, rng)
    # the deck's weathering: puddles in the low spots, grime along the kerbs, oil, weeds in the joints
    for s_ in (8.5, 22.0, 37.5, 45.0):
        q = a + d * s_ + up * off + up * rng.uniform(-0.5, 0.5)
        K.ground_decal("puddle", q, top + 0.006, 1.4, 2.2, yaw + rng.uniform(-0.3, 0.3), mat="PPuddle")
    for s_ in np.arange(3.0, L_ - 2.0, 7.3):
        for sd in (-1, 1):
            q = a + d * s_ + up * off + up * sd * (W / 2 - 0.25)
            K.tuft(q[0], q[1], top, rng.uniform(0.2, 0.4), ["grass", "grass3", "dry", "clover"][rng.integers(0, 4)],
                   rng.uniform(0, 3.0))
    # the gate hoist frames over the gates, upstream: open steel frames (posts solid, bullets pass the opening)
    for k in range(7):
        gp = a + d * (5.0 + k * 6.6) + up * 1.2
        for s2 in (-2.0, 2.0):
            q = gp + d * s2
            obox("PSteel", q, 0.3, 0.3, top - 0.4, 3.4, yaw, name=f"c3_hoist{k}", walkable=False)
        obox("PSteel", gp, 4.3, 0.3, top + 3.0, 0.35, yaw, collide=False)
        obox("PPanelBlue", gp + d * 1.2, 0.9, 0.6, top + 3.35, 0.6, yaw, collide=False)
        K.tube("PPanelBlue", [(*(gp + d * 0.75 + up * 0.0), top + 3.65), (*(gp + d * 0.35), top + 3.65)], 0.18, 10,
               cap=True)
        K.tube("PGalv", [(*(gp - d * 0.6), top + 2.0), (*(gp - d * 0.6), top + 3.35)], 0.05, 8)
        K.wall_decal("rust2", (*(gp + up * 0.16), top + 3.0), up, 3.0, 1.6)
    return cw, W / 2


# ------------------------------------------------------------------ loot and props
def loot():
    """Loot spots (placements.ron loot_spots) and the catalog containers placed with them (instances)."""
    tables = dict(L1="plant_common", L2="plant_tools", L3="plant_valuable")
    spots, props = [], []
    special = {"server": "plant_server", "lab": "plant_medical", "chemical": "plant_medical", "supervisor": "plant_safe"}
    catalog_words = ["weapon_case", "metal_crate", "ammo_crate", "ammo_box", "garage_cabinet", "gang_box", "toolbox",
                     "backpack", "duffel_bag", "workbench"]
    # the containers that were new when the plan was written (PLAN.md), now in the catalog: (word in the plan's
    # line, catalog id, position and front in the furnished rooms, or None to keep the plan's spot)
    new = [("medical cabinet", "first_aid_cabinet", (845.9, 360.0, 0.15 + 1.2), (-1, 0)),
           ("steel lockers", "locker_bank", (857.3, 369.6, 0.15), (0, -1)),
           ("reception desk", "office_desk_l", (852.4, 376.0, 0.15), (0, -1)),
           ("filing cabinets", "filing_cabinet_4", (845.5, 376.0, 3.65), (-1, 0)),
           ("server racks", "server_rack_open", (851.2, 375.2, 3.65), (0, 1)),
           ("console drawers", "control_cabinet", (851.4, 367.0, 7.15), (-1, 0)),
           ("floor safe", "floor_safe", (858.9, 352.2, 7.15), (0, 1)),
           ("first-aid cabinet", "first_aid_cabinet", (747.8, 263.0, 0.15 + 1.2), (-1, 0))]
    z_of = dict(CB={"1F": 3.65, "2F": 7.15, "roof": 10.65}, PH={"basement": -3.2, "mezzanine": 3.5},
                DG_T={"gallery": 12.0}, P2={"": 1.5}, AB={"": 1.5})
    for k, l in enumerate(PLAN["loot"]):
        where, at, what, tier = l["where"], l["at"], l["what"], l["tier"]
        weir_z = None
        if at is None:          # the weir kiosk (W4, mid-span, downstream side)
            cw, top, up, d = WEIR
            a = np.array(g.CROSS["C3"]["a"])
            at = list(a + d * 25.2 + up * PLAN["weir"]["catwalk_offset"] - up * 0.2)
            weir_z = top
        dz = 0.15
        for key, h in z_of.get(where, {}).items():
            if key in what or key == "":
                dz = h
        if where == "CB":
            if what.startswith("1F"):
                dz = 3.65
            elif what.startswith("2F"):
                dz = 7.15
            elif what.startswith("roof"):
                dz = 10.65
        pos = [round(float(at[0]), 2), round(float(at[1]), 2), round(weir_z if weir_z is not None else Y + dz, 2)]
        table = next((v for k2, v in special.items() if k2 in what), tables.get(tier[:2], "plant_tools"))
        found = [w for w in catalog_words if w in what]
        locked = "server" in what
        yaw = 0.0
        nw = next((n_ for n_ in new if n_[0] in what), None)
        if nw is not None:
            found = [nw[1]]
            if nw[2] is not None:
                pos = [nw[2][0], nw[2][1], round(Y + nw[2][2], 2)]
                yaw = math.degrees(math.atan2(nw[3][0], -nw[3][1]))
        spot = dict(id=f"plant_loot_{k:02d}", position=pos, loot_table=table, tier=tier[:2],
                    container_id=None, locked=locked, note=what)
        if found:
            cid = f"plant_{found[0]}_{k:02d}"
            props.append(dict(id=cid, prop_id=found[0], position=pos, yaw_deg=yaw, lootable=True, locked=locked))
            spot["container_id"] = cid
        spots.append(spot)
    return spots, props


# ------------------------------------------------------------------ entry point
def build(module):
    global g, Y
    g = module
    K.g = module
    poly = np.asarray(next(p for p in g.L["pois"] if p["id"] == "PLANT")["poly"], float)
    Y = float(g.T.z(780.0, 300.0))
    rng = np.random.default_rng(7)
    roads()
    ground(np.random.default_rng(61))
    control_building()
    tx0, ty0, tx1, ty1 = S["CB_T"]["at"]
    stair_tower("cb_tower", tx0, ty0, tx1, ty1, [Y + 0.15, Y + 3.65, Y + 7.15, Y + 10.65], Y + 13.65,
                clad=(((tx0, ty1), (tx0, ty0)), ((tx0, ty0), (tx1 - 0.2, ty0))))
    pump_house()
    screen_annex()
    gate_house()
    for sid in ("P1", "P2", "S1", "S2"):
        clarifier(sid, rng)
    aeration_basin()
    digesters()
    boiler_house()
    gas_holder()
    blower_house()
    drying_beds()
    press_shed_and_workshop()
    chemical_store()
    outfall()
    pipe_racks()
    vehicles(rng)
    fence()
    dress_plant(np.random.default_rng(67))
    g.REPORT["plant_yard_z"] = round(Y, 3)
    return poly
