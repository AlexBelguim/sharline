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

HERE = os.path.dirname(os.path.abspath(__file__))
PLAN = json.load(open(os.path.join(HERE, "..", "sites", "treatment_plant", "plan.json"), encoding="utf-8"))
S = {s["id"]: s for s in PLAN["structures"]}
CLIP_TOP = 6.5            # no-entry clips reach this far above a tank rim or catwalk (above a jet from there)

g = None                  # the build_map_data module (set by build)
Y = 0.0                   # the yard level
WEIR = None               # (deck centre, deck top, upstream unit vector, span direction) once weir_deck has run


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


def wall(name, a, b, z0, z1, t, mat, openings=(), glass=None, phys=None, rng=None):
    """A straight wall from a to b with rectangular openings (s0, s1, zb, zt): s along the wall from a, z absolute.
    The solid part is cut into a grid of pieces between the openings' edges, none overlapping another. `glass`
    fills window openings (zb above the floor) with panes, some of them broken out."""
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
            seg_box(mat, a + d * sa, a + d * sb, za, zc, t, name=f"{name}_{k}", phys=phys)
            k += 1
    if glass:
        for s0, s1, zb, zt in ops:
            if zb > z0 + 0.4 and (rng is None or rng.random() > 0.35):
                seg_box(glass, a + d * s0, a + d * s1, zb, zt, 0.02, name=f"{name}_pane_{k}", phys="glass")
                k += 1


def rail(a, b, z, h=1.1, mat="PYellow", clip_top=None, name="rail"):
    """A railing along a-b at deck height z: posts, a top and a mid rail (bullets pass), and a player clip to the
    rail's top (or up to `clip_top` over water: no entry)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    if L < 0.1:
        return
    d = (b - a) / L
    n = max(1, int(L / 1.6))
    for i in range(n + 1):
        p = a + d * (L * i / n)
        box(mat, p[0] - 0.03, p[1] - 0.03, z, p[0] + 0.03, p[1] + 0.03, z + h, collide=False)
    for zz in (h - 0.05, h * 0.5):
        g.beam(mat, (a[0], a[1], z + zz), (b[0], b[1], z + zz), 0.05, 0.05, collide=False)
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


def lathe(mat, cx, cy, profile, n=28, walkable=True, name=None, collide=True):
    """A surface of revolution (profile [(z, r)] bottom to top), smooth-shaded; its collision is the convex hull
    of the profile (`walkable` False: players slide off it)."""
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
        box("PTile", x0 + 0.3, y0 + 0.3, f + 0.001, x1 - 0.3, y1 - 0.3, f + 0.01, collide=False)
    box("PTile", x0 + 0.3, y0 + 0.3, F[0] + 0.001, x1 - 0.3, y1 - 0.3, F[0] + 0.01, collide=False)
    # outer walls with ribbon windows; doors: north (main), east, south, the stair tower (west, every floor)
    t = 0.3
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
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
        wall(f"cb_{side}", a, b, Y - 0.4, R + 1.1, t, "PPanel", ops, glass="Glass", rng=rng)
    # the roof: parapet gap at the stair tower, a stair bulkhead over the core, HVAC boxes
    cx0, cy0, cx1, cy1 = core
    wall("cb_bulk_w", (cx0, cy0), (cx0, cy1), R, R + 2.8, 0.25, "PConcrete", [(4.0, 5.2, R, R + 2.4)])
    wall("cb_bulk_e", (cx1, cy0), (cx1, cy1), R, R + 2.8, 0.25, "PConcrete")
    wall("cb_bulk_s", (cx0, cy0), (cx1, cy0), R, R + 2.8, 0.25, "PConcrete")
    wall("cb_bulk_n", (cx0, cy1), (cx1, cy1), R, R + 2.8, 0.25, "PConcrete")
    box("PRoof", cx0 - 0.2, cy0 - 0.2, R + 2.8, cx1 + 0.2, cy1 + 0.2, R + 3.0, name="cb_bulk_roof")
    for hx, hy in ((835.0, 372.0), (842.0, 358.0), (852.0, 374.0)):
        box("PPanelBlue", hx - 1.5, hy - 1.0, R, hx + 1.5, hy + 1.0, R + 1.6, name="cb_hvac")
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
    gf, f1, f2 = pz
    wall("cb_p0a", (846, y0), (846, y1), *gf, 0.12, P, [(5.0, 6.0, gf[0], gf[0] + 2.2), (21.0, 22.0, gf[0], gf[0] + 2.2)])
    wall("cb_p0b", (x0, 366), (846, 366), *gf, 0.12, P, [(8.0, 9.0, gf[0], gf[0] + 2.2)])
    wall("cb_p0c", (846, 370), (860, 370), *gf, 0.12, P, [(5.0, 6.2, gf[0], gf[0] + 2.2)])
    wall("cb_p1a", (x0, 362), (860, 362), *f1, 0.12, P,
         [(4.0, 5.0, f1[0], f1[0] + 2.2), (14.0, 15.0, f1[0], f1[0] + 2.2), (25.0, 26.0, f1[0], f1[0] + 2.2)])
    wall("cb_p1b", (838, y0), (838, 362), *f1, 0.12, P)
    wall("cb_p1c", (849, y0), (849, 362), *f1, 0.12, P)
    wall("cb_p1d", (846, 362), (846, y1), *f1, 0.12, P, [(3.0, 4.0, f1[0], f1[0] + 2.2)])
    wall("cb_p1e", (846, 370), (860, 370), *f1, 0.12, P, [(9.0, 10.2, f1[0], f1[0] + 2.2)])
    wall("cb_p2a", (852, y0), (852, y1), *f2, 0.12, P, [(14.0, 15.2, f2[0], f2[0] + 2.2)])
    wall("cb_p2b", (852, 362), (860, 362), *f2, 0.12, P, [(3.0, 4.2, f2[0], f2[0] + 2.2)])
    # furniture (cover): lab benches, lockers, desks, server racks, the control desk and mimic panel
    for bx in (831.0, 836.0, 841.0):
        box("PSteel", bx, 371, F[0], bx + 3.0, 372.0, F[0] + 0.95, name="cb_bench")
    box("PPanelBlue", 849.0, 351.4, F[0], 857.0, 352.0, F[0] + 1.9, name="cb_lockers")
    for dx in (830.0, 840.5, 851.0):
        box("PWoodDesk", dx, 354.0, F[1], dx + 1.8, 354.9, F[1] + 0.75, name="cb_desk")
    for rx in (850.0, 852.0):
        box("MetalDark", rx, 378.0, F[1], rx + 0.7, 379.1, F[1] + 2.0, name="cb_rack")
    for k in range(3):
        a = math.radians(-20 + 20 * k)
        c = (838.0 + 3.0 * math.sin(a), 366.0 - 3.0 * math.cos(a) + 3.0)
        obox("PPanelBlue", c, 2.4, 0.9, F[2], 1.0, a, name="cb_console")
    box("PPanelBlue", 828.35, 357.0, F[2] + 1.0, 828.45, 377.0, F[2] + 2.8, collide=False)


def stair_tower(name, x0, y0, x1, y1, levels, top):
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


# ------------------------------------------------------------------ pump house, screen annex, gate house
def pump_house():
    x0, y0, x1, y1 = S["PH"]["at"]
    rng = np.random.default_rng(9)
    F = Y + 0.15
    R = Y + 7.3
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
    box("PConcreteDark", 661.0, by0, Y - 0.3, bx1, by1, Y - 0.3 + 0.01, collide=False)
    ramp("ph_wet_stair", hatch[0], hatch[1], hatch[2], hatch[3], BF, F, "+y", mat="PSteel")
    for p in ((664.0, 339.0), (668.0, 343.0)):                 # pipes down into the well
        cyl("PPanelBlue", p[0], p[1], 0.35, BF, F + 0.8, 10, name="ph_pipe")
    rail((hatch[2] + 0.05, hatch[1]), (hatch[2] + 0.05, hatch[3]), F, name="ph_hatch_rail")
    rail((hatch[0], hatch[1] - 0.05), (hatch[2], hatch[1] - 0.05), F, name="ph_hatch_rail")
    # brick walls: west roller door, east and north doors, tall windows high up
    t = 0.4
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    for side, (a, b) in walls.items():
        L = float(np.hypot(b[0] - a[0], b[1] - a[1]))
        ops = [(s, s + 1.6, Y + 3.8, Y + 6.2) for s in np.arange(2.5, L - 2.5, 4.0)]
        if side == "west":
            ops = [o for o in ops if o[1] < 15.0 or o[0] > 19.0] + [(15.0, 19.0, F, F + 4.5)]
        if side == "east":
            ops += [(14.0, 15.2, F, F + 2.4)]
        if side == "north":
            ops += [(17.0, 18.2, F, F + 2.4)]
        if side == "east":
            ops += [(17.0, 19.0, R - 0.3, R + 1.0)]                # the external stair reaches the roof here
        wall(f"ph_{side}", a, b, Y - 0.4, R + 1.0, t, "PBrick", ops, glass="Glass", rng=rng)
    box("PConcrete", x0, y0, R - 0.3, x1, y1, R, name="ph_roof")
    box("PRoof", x0 + 0.4, y0 + 0.4, R + 0.001, x1 - 0.4, y1 - 0.4, R + 0.02, collide=False)
    # pumps on plinths along the south half
    for k, px in enumerate((664.0, 669.0, 674.0, 679.0)):
        box("PConcrete", px - 1.2, 334.0, F, px + 1.2, 337.6, F + 0.5, name=f"ph_plinth{k}")
        g.emit_prism("PPanelBlue", g.circle(px, 335.8, 0.75, 12), F + 0.5, F + 1.9, name=f"ph_pump{k}")
        box("PPanelBlue", px - 0.5, 336.6, F + 0.5, px + 0.5, 337.5, F + 1.5, name=f"ph_motor{k}")
    # the mezzanine on the north wall, its stair, the stair on to the roof hatch
    MZ = Y + 3.5
    box("PSteel", x0 + 0.4, 352.0, MZ - 0.15, x1 - 0.4, y1 - 0.4, MZ, name="ph_mezz")
    for px in np.arange(x0 + 3.0, x1 - 1.0, 6.0):
        box("PSteel", px - 0.12, 351.9, F, px + 0.12, 352.15, MZ - 0.15, name="ph_mezz_col")
    rail((x0 + 0.4, 352.0), (678.6, 352.0), MZ, name="ph_mezz_rail")
    ramp("ph_mezz_stair", 680.0, 344.0, 681.4, 352.0, F, MZ, "+y")
    ramp("ph_roof_stair", 656.0, 353.0, 664.0, 354.4, MZ, R, "+x")
    box("PSteel", 664.0, 352.6, R - 0.15, 666.0, 354.8, R, name="ph_roof_hatch_land")
    # the crane beam (yellow)
    g.beam("PYellow", (x0 + 0.5, 345.0, Y + 6.0), (x1 - 0.5, 345.0, Y + 6.0), 0.35, 0.5, collide=False)
    # the outside stair up the east wall to the roof
    ramp("ph_ext_stair1", 684.6, 333.0, 686.0, 341.0, Y, Y + 3.65, "+y")
    box("PSteel", 684.6, 341.0, Y + 3.5, 687.4, 342.4, Y + 3.65, name="ph_ext_land")
    ramp("ph_ext_stair2", 686.0, 342.4, 687.4, 350.4, Y + 3.65, R, "+y")
    box("PSteel", 684.4, 349.0, R - 0.15, 687.4, 351.0, R, name="ph_ext_top")
    rail((687.4, 333.0), (687.4, 351.0), Y + 3.65, mat="PSteel", name="ph_ext_rail")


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
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="gh_floor")
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    ops = dict(south=[(3.0, 4.2, Y + 0.15, Y + 2.4)], west=[(2.5, 5.5, Y + 1.0, Y + 2.2)],
               north=[(3.0, 6.0, Y + 1.0, Y + 2.2)], east=[])
    for side, (a, b) in walls.items():
        wall(f"gh_{side}", a, b, Y - 0.3, Y + 4.0, 0.3, "PBrick", ops[side], glass="Glass", rng=rng)
    box("PConcrete", x0, y0, Y + 3.6, x1, y1, Y + 3.8, name="gh_roof")
    box("PPanelBlue", x0 + 0.4, y1 - 1.2, Y + 0.15, x0 + 3.0, y1 - 0.4, Y + 1.4, name="gh_controls")


# ------------------------------------------------------------------ tanks and basin
def clarifier(sid, rng):
    cx, cy, r = S[sid]["at"]
    rim = Y + 1.5
    ring_wall(f"{sid}_rim", cx, cy, r - 0.6, r, Y - 0.3, rim, "PConcreteStain", n=40)
    water(g.circle(cx, cy, r - 0.6, 40), Y + 0.9)
    # the bridge across (east-west), its drive housing, the steps up at both ends
    box("PSteel", cx - r, cy - 0.8, rim - 0.15, cx + r, cy + 0.8, rim, name=f"{sid}_bridge")
    cyl("PConcreteDark", cx, cy, 1.5, Y + 0.6, rim - 0.15, 12, name=f"{sid}_drive")
    box("PPanelBlue", cx - 0.6, cy + 0.15, rim, cx + 0.6, cy + 0.75, rim + 0.9, name=f"{sid}_motor")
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


def aeration_basin():
    x0, y0, x1, y1 = S["AB"]["at"]
    floor = Y - 3.3
    top = Y + 1.0
    cat = Y + 1.5
    for name, a, b in (("s", (x0, y0 + 0.4), (x1, y0 + 0.4)), ("e", (x1 - 0.4, y0), (x1 - 0.4, y1 - 1.6)),
                       ("w", (x0 + 0.4, y0), (x0 + 0.4, y1 - 1.6))):
        seg_box("PConcreteStain", a, b, floor - 0.3, top, 0.8, name=f"ab_wall_{name}")
    # the north wall is the gantry: wider, at catwalk height
    box("PConcreteStain", x0, y1 - 1.6, floor - 0.3, x1, y1, cat - 0.15, name="ab_wall_n")
    box("PSteel", x0, y1 - 1.6, cat - 0.15, x1, y1, cat, name="ab_gantry")
    lane = (x1 - x0) / 4
    for k in range(4):
        xa, xb = x0 + lane * k + (0.8 if k == 0 else 0.6), x0 + lane * (k + 1) - (0.8 if k == 3 else 0.6)
        water([(xa, y0 + 0.8), (xb, y0 + 0.8), (xb, y1 - 1.6), (xa, y1 - 1.6)], floor + 0.3)
    for k in range(1, 4):
        x = x0 + lane * k
        if k == 3:   # the collapsed section: the wall broken down below the waterline between y 339 and 347
            box("PConcreteStain", x - 0.6, y0 + 0.8, floor - 0.3, x + 0.6, 339.0, cat - 0.15, name=f"ab_div{k}a")
            box("PConcreteStain", x - 0.6, 347.0, floor - 0.3, x + 0.6, y1 - 1.6, cat - 0.15, name=f"ab_div{k}b")
            box("PConcreteStain", x - 0.6, 339.0, floor - 0.3, x + 0.6, 347.0, floor + 0.8, name=f"ab_div{k}c")
            for ya, yb in ((y0 + 0.8, 339.0), (347.0, y1 - 1.6)):
                box("PSteel", x - 0.8, ya, cat - 0.15, x + 0.8, yb, cat, name=f"ab_cat{k}")
                for side in (-1, 1):
                    rail((x + side * 0.8, ya), (x + side * 0.8, yb), cat, clip_top=cat + CLIP_TOP,
                         name=f"ab_cat{k}_rail")
            for yy in (339.0, 347.0):          # the ends of the broken catwalk: no step into the gap
                rail((x - 0.8, yy), (x + 0.8, yy), cat, clip_top=cat + CLIP_TOP, name=f"ab_cat{k}_end")
            # the fallen catwalk, slumped into lane 4 (visual)
            pts = [(x + 0.3, 340.0, cat - 0.2), (x + 0.3, 346.0, cat - 0.2), (x + 0.3, 340.0, cat - 0.05),
                   (x + 0.3, 346.0, cat - 0.05), (x + 5.0, 340.5, floor + 0.2), (x + 5.0, 345.5, floor + 0.2),
                   (x + 5.0, 340.5, floor + 0.35), (x + 5.0, 345.5, floor + 0.35)]
            g.emit_hull("PSteel", pts, collide=False)
            g.beam("PYellow", (x + 0.8, 340.2, cat + 0.8), (x + 4.5, 340.6, floor + 1.2), 0.05, 0.05, collide=False)
            continue
        box("PConcreteStain", x - 0.6, y0 + 0.8, floor - 0.3, x + 0.6, y1 - 1.6, cat - 0.15, name=f"ab_div{k}")
        box("PSteel", x - 0.8, y0 + 0.8, cat - 0.15, x + 0.8, y1 - 1.6, cat, name=f"ab_cat{k}")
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


def digesters():
    tw = S["DG_T"]["at"]
    gallery = Y + 12.0
    for sid in ("DG1", "DG2"):
        cx, cy, r = S[sid]["at"]
        prof = egg_profile(Y + 2.5, 19.0, r - 1.6)
        # the egg: one curved, non-walkable shell (players slide off it; no flat top to stand on)
        lathe("PEgg", cx, cy, prof, walkable=False, name=f"{sid}_shell")
        cyl("PConcrete", cx, cy, 5.2, Y - 0.3, Y + 1.0, 20, name=f"{sid}_base")
        for k in range(6):
            a = 2 * math.pi * k / 6 + 0.3
            p0 = (cx + 4.6 * math.cos(a), cy + 4.6 * math.sin(a), Y + 1.0)
            p1 = (cx + 3.8 * math.cos(a), cy + 3.8 * math.sin(a), Y + 5.6)
            pts = [(p[0] + dx, p[1] + dy, p[2]) for p in (p0, p1) for dx in (-0.2, 0.2) for dy in (-0.2, 0.2)]
            g.emit_hull("PSteel", pts, name=f"{sid}_leg")
        cyl("PSteel", cx, cy, 0.3, Y + 21.1, Y + 23.5, 8, name=f"{sid}_vent", walkable=False)
        # the gallery ring at +12, railed, joined to the stair tower
        ri = egg_radius(prof, gallery) + 0.05
        ring_wall(f"{sid}_gallery", cx, cy, ri, ri + 1.4, gallery - 0.15, gallery, "PSteel", n=28)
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
    for zz in (Y + 18.5, Y + 17.8):
        g.emit_prism("PSteel", [(876.6, 300.5), (877.4, 300.5), (877.4, 321.5), (876.6, 321.5)], zz, zz + 0.6,
                     collide=False)


def boiler_house():
    x0, y0, x1, y1 = S["BH"]["at"]
    rng = np.random.default_rng(17)
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, Y + 0.15, name="bh_floor")
    walls = dict(south=((x0, y0), (x1, y0)), east=((x1, y0), (x1, y1)), north=((x1, y1), (x0, y1)),
                 west=((x0, y1), (x0, y0)))
    ops = dict(north=[(8.0, 9.4, Y + 0.15, Y + 2.5)], west=[(6.0, 7.4, Y + 0.15, Y + 2.5), (2.0, 4.0, Y + 3.0, Y + 4.5)],
               south=[(4.0, 6.0, Y + 3.0, Y + 4.5)], east=[(5.0, 7.0, Y + 3.0, Y + 4.5)])
    for side, (a, b) in walls.items():
        wall(f"bh_{side}", a, b, Y - 0.3, Y + 6.4, 0.3, "PBrick", ops[side], glass="Glass", rng=rng)
    box("PConcrete", x0, y0, Y + 6.0, x1, y1, Y + 6.3, name="bh_roof")
    for k, by in enumerate((300.0, 305.5)):
        pts = []
        for a in np.linspace(0, 2 * math.pi, 12, endpoint=False):
            for bx in (848.5, 856.0):
                pts.append((bx, by + 1.1 * math.cos(a), Y + 1.4 + 1.1 * math.sin(a)))
        g.emit_hull("PPanelBlue", pts, name=f"bh_boiler{k}")
    cyl("PBrick", 858.5, 297.6, 0.75, Y, Y + 14.0, 12, name="bh_chimney", walkable=False)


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


def shed(name, x0, y0, x1, y1, h, doors, mat="PSheet"):
    """A steel-framed shed: a concrete kerb, sheet walls (bullets pass), columns, a sheet roof."""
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
    box(mat, x0 - 0.3, y0 - 0.3, Y + h, x1 + 0.3, y1 + 0.3, Y + h + 0.2, name=f"{name}_roof")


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
    for side, (a, b) in walls.items():
        wall(f"cs_{side}", a, b, Y - 0.3, Y + 4.5, 0.25, "PConcrete", ops[side])
    box("PConcrete", x0, y0, Y + 4.3, x1, y1, Y + 4.55, name="cs_roof")
    for k, (bx, by) in enumerate(((737.0, 262.5), (738.4, 262.5), (744.0, 262.5), (745.4, 262.5))):
        box("PPlastic", bx, by, Y + 0.15, bx + 1.2, by + 1.0, Y + 1.3, name=f"cs_ibc{k}")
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
    for x in (686.5, 700.0):
        box("PSteel", x - 0.15, 344.5, Y, x + 0.15, 345.5, Y + 5.2, name="pr1_col")
    for zz in (Y + 4.6, Y + 5.2):
        g.emit_prism("PPanelBlue", [(684.0, 344.7), (703.0, 344.7), (703.0, 345.3), (684.0, 345.3)], zz - 0.5, zz,
                     name="pr1_pipe")
    for y in (299.0, 323.0):
        g.emit_prism("PPanelBlue", [(860.0, y - 0.3), (869.5, y - 0.3), (869.5, y + 0.3), (860.0, y + 0.3)],
                     Y + 2.6, Y + 3.2, name="pr3_pipe")


def roads():
    """The ring road and the yards: concrete ribbons on the gravel pad (visual; the terrain is the floor), mitred at
    the joints so no two pieces overlap."""
    for ri, r in enumerate(PLAN["roads"]):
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
            left.append(m * r["width"] / 2 * scale)
        idx = list(range(n_pts)) + ([0] if closed else [])
        V, F, UV = [], [], []
        for k in range(len(idx) - 1):
            i, j = idx[k], idx[k + 1]
            q = [P[i] - left[i], P[j] - left[j], P[j] + left[j], P[i] + left[i]]
            base = len(V)
            V += [(x, y, Y + 0.03 + 0.004 * ri) for x, y in q]       # ribbons that meet never share a plane
            UV += [(x / g.mat_uv_scale("PSlab"), y / g.mat_uv_scale("PSlab")) for x, y in q]
            F.append((base, base + 1, base + 2, base + 3))
        V = np.array(V)
        g.B.add("PSlab", V, F, np.array(UV), normals=np.tile([0, 0, 1.0], (len(V), 1)))


def vehicles(rng):
    g.vehicle(np.array([800.0, 248.5]), 0.0, rng, "plant_tanker", kind="lorry")
    g.vehicle(np.array([849.0, 392.0]), 0.0, rng, "plant_van", kind="van")
    g.vehicle(np.array([884.0, 236.5]), math.pi / 2, rng, "plant_pickup", kind="car")
    box("PYellow", 860.0, 231.5, Y, 862.6, 232.7, Y + 2.1, name="plant_forklift")
    box("MetalDark", 864.5, 231.0, Y, 868.5, 233.4, Y + 1.6, name="plant_skip")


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
            if gid.startswith("B") and rng.random() < 0.7:     # a fallen panel lying by the breach
                d = (b - a) / np.linalg.norm(b - a)
                n = np.array([-d[1], d[0]])
                c = mid + n * rng.uniform(-1.6, 1.6)
                pts3 = [(p[0], p[1], g.T.z(*p) + dz) for p in (c - d * 1.2 - n * 1.1, c + d * 1.2 - n * 1.1,
                                                              c + d * 1.2 + n * 1.1, c - d * 1.2 + n * 1.1)
                        for dz in (0.02, 0.1)]
                g.emit_hull("PFence", pts3, collide=False)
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


# ------------------------------------------------------------------ the weir crossing
def weir_deck(module, top):
    """The 3.2 m service deck over the weir (replacing the 1.4 m catwalk) with its seven cover pieces, alternating
    sides, and the gate hoist frames on the upstream pier line. Returns (deck centre, half width) for the clips."""
    global g
    g = module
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
        if "gearbox" in what:
            obox("PPanelBlue", p, lx, ly, top, h - 0.4, yaw, name=nm)
            obox("PYellow", p, lx * 0.6, ly * 0.8, top + h - 0.4, 0.4, yaw, name=nm + "_top")
        elif "sandbag" in what:
            for row in range(3):
                obox("PSandbag", p, lx - row * 0.2, ly, top + row * 0.33, 0.33, yaw, name=nm)
        elif "cable drum" in what:
            pts = []
            for a2 in np.linspace(0, 2 * math.pi, 14, endpoint=False):
                for s2 in (-0.55, 0.55):
                    q = p + side / np.linalg.norm(side) * s2
                    pts.append((q[0] + d[0] * 0.65 * math.cos(a2), q[1] + d[1] * 0.65 * math.cos(a2),
                                top + 0.65 + 0.65 * math.sin(a2)))
            g.emit_hull("PWoodDesk", pts, name=nm)
            q = p - d * 1.3
            obox("PSteel", q, 1.6, 0.05, top, 1.1, yaw + 0.25, name=nm + "_panel", collide=False)
        elif "kiosk" in what:
            obox("PPanelBlue", p, lx, ly, top, h, yaw, name=nm)
            obox("PRoof", p, lx + 0.2, ly + 0.2, top + h, 0.12, yaw, collide=False)
        elif "cart" in what:
            obox("PYellow", p, lx, ly, top + 0.3, 0.8, yaw, name=nm)
            obox("PSteel", p - d * 0.5, 0.9, ly * 0.9, top + 1.1, 0.5, yaw, name=nm + "_cab")
            for wx in (-0.75, 0.75):
                for wy in (-0.5, 0.5):
                    q = p + d * wx + up * wy * c["side"]
                    obox("MetalDark", q, 0.45, 0.2, top, 0.45, yaw, collide=False)
        else:   # debris pile
            pts = [(p[0] + rng.uniform(-lx / 2, lx / 2) * d[0] + rng.uniform(-ly / 2, ly / 2) * up[0],
                    p[1] + rng.uniform(-lx / 2, lx / 2) * d[1] + rng.uniform(-ly / 2, ly / 2) * up[1],
                    top + rng.uniform(0.0, h) * (1.0 if i > 5 else 0.0)) for i in range(16)]
            pts += [(p[0], p[1], top + h)]
            g.emit_hull("PConcreteDark", pts, name=nm)
    # the gate hoist frames over the gates, upstream: open steel frames (posts solid, bullets pass the opening)
    for k in range(7):
        gp = a + d * (5.0 + k * 6.6) + up * 1.2
        for s2 in (-2.0, 2.0):
            q = gp + d * s2
            obox("PSteel", q, 0.3, 0.3, top - 0.4, 3.4, yaw, name=f"c3_hoist{k}", walkable=False)
        obox("PSteel", gp, 4.3, 0.3, top + 3.0, 0.35, yaw, collide=False)
        obox("PPanelBlue", gp + d * 1.2, 0.9, 0.6, top + 3.35, 0.6, yaw, collide=False)
    return cw, W / 2


# ------------------------------------------------------------------ loot and props
def loot():
    """Loot spots (placements.ron loot_spots) and the catalog containers placed with them (instances)."""
    tables = dict(L1="plant_common", L2="plant_tools", L3="plant_valuable")
    spots, props = [], []
    special = {"server": "plant_server", "lab": "plant_medical", "chemical": "plant_medical", "supervisor": "plant_safe"}
    catalog_words = ["weapon_case", "metal_crate", "ammo_crate", "ammo_box", "garage_cabinet", "gang_box", "toolbox",
                     "backpack", "duffel_bag", "workbench"]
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
        spot = dict(id=f"plant_loot_{k:02d}", position=pos, loot_table=table, tier=tier[:2],
                    container_id=None, locked=locked, note=what)
        if found:
            cid = f"plant_{found[0]}_{k:02d}"
            props.append(dict(id=cid, prop_id=found[0], position=pos, yaw_deg=0.0, lootable=True, locked=locked))
            spot["container_id"] = cid
        spots.append(spot)
    return spots, props


# ------------------------------------------------------------------ entry point
def build(module):
    global g, Y
    g = module
    poly = np.asarray(next(p for p in g.L["pois"] if p["id"] == "PLANT")["poly"], float)
    Y = float(g.T.z(780.0, 300.0))
    rng = np.random.default_rng(7)
    roads()
    control_building()
    stair_tower("cb_tower", *S["CB_T"]["at"], [Y + 0.15, Y + 3.65, Y + 7.15, Y + 10.65], Y + 13.65)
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
    g.REPORT["plant_yard_z"] = round(Y, 3)
    return poly
