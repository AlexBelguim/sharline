"""The container park (recycling park, L2 with an L3 e-waste shed) as procedural architecture, for
build_map_data.py (phase B of ../sites/container_park/PLAN.md; site data in ../sites/container_park/plan.json).

build(g) is called with the build_map_data module after plant.build() and emits through its shape emitters and the
plant's primitives (plant.box, plant.rail, plant.ramp, ...; they are generic) and the art kit (plant_kit.py):

- the one-way ring deck at +2.5: earth fill behind retaining walls on its outer 9 m, a slab on columns over the
  covered bays on its inner 6 m round the open courtyard, the up-ramp (south-west) and the down-ramp (south-east),
  the underpass under the south deck, kerbs, railings, markings, the courtyard stair;
- the e-waste shed (three clad walls, open south, mono-pitch roof: a walkable perch), its racks and stacks;
- the compactor below the east deck edge (non-walkable), the hook-lift lorry in the north service lane;
- the 2.0 m weld-mesh fence (a player clip a mantle clears; bullets pass) with its gates and the north breach;
- the ground: asphalt yard and lanes, concrete courtyard, gravel margins, weeds, puddles, tyre marks;
- the catalog props (the 16 roll-off skips, the gate's guard hut, boom barrier and hazmat cage, the banks, the site
  office, cars, junk, the bays' and the shed's contents, lights) and the loot spots, as placements instances.

Heights are relative to the park's pad (Y, about +1.2). Prop and loot ids start with "cp_".
"""
import json
import math
import os

import numpy as np

import plant as PL
import plant_kit as K

HERE = os.path.dirname(os.path.abspath(__file__))
PLAN = json.load(open(os.path.join(HERE, "..", "sites", "container_park", "plan.json"), encoding="utf-8"))
S = {s["id"]: s for s in PLAN["structures"]}
CATALOG = os.path.join(HERE, "..", "..", "..", "..", "game", "assets", "props")

g = None                  # the build_map_data module (set by build)
Y = 0.0                   # the pad
DECK = PLAN["deck"]       # 2.5
CLEAR = PLAN["clear"]     # 2.15
OUT = PLAN["ring_out"]    # 814 607 900 662
INN = PLAN["ring_in"]     # 829 622 885 647
FIL = (INN[0] - 6.0, INN[1] - 6.0, INN[2] + 6.0, INN[3] + 6.0)   # the bays' back wall: the fill's inner edge
TUN = S["TUN"]["at"]      # 852 607 862 622
PROPS = []                # catalog dressing (placements instances)
LOOT_PROPS = []           # the loot containers


# ------------------------------------------------------------------ helpers
def hedge_gaps(a, d, length):
    """Gaps (s along the hedge, width) for the park's gates and breach where a hedgerow runs along its fence."""
    out = []
    for gt in PLAN["gates"]:
        p = np.asarray(gt["at"], float) - np.asarray(a, float)
        s = float(p @ d)
        off = abs(float(p @ np.array([-d[1], d[0]])))
        if -2.0 < s < length + 2.0 and off < 5.0:
            out.append((s, gt["w"] + 2.0))
    return out


def owns(x, y):
    """Whether a layout greybox at (x, y) is this site's (the park and its gate area outside the fence)."""
    x0, y0, x1, y1 = PLAN["site"]
    return x0 <= x <= x1 and y0 - 12.0 <= y <= y1
def prop(pid, x, y, z, front=None, yaw=None, tilt=None, scale=1.0, lootable=False, locked=False, name=None,
         to=None):
    """A catalog prop (bottom centre at x, y, z; its front, -Y in the prop, turned to `front`, or `yaw` degrees)."""
    if yaw is None:
        fx, fy = front if front is not None else (0.0, -1.0)
        yaw = math.degrees(math.atan2(fx, -fy))
    lst = LOOT_PROPS if lootable else PROPS
    n = sum(1 for q in PROPS + LOOT_PROPS if q["prop_id"] == pid)
    rec = dict(id=name or f"cp_{pid}_d{n:02d}", prop_id=pid,
               position=[round(float(x), 3), round(float(y), 3), round(float(z), 3)], yaw_deg=round(float(yaw), 1),
               lootable=lootable, locked=locked)
    if tilt is not None:
        rec["tilt_deg"] = [float(tilt[0]), float(tilt[1])]
    if scale != 1.0:
        rec["scale"] = float(scale)
    (to if to is not None else lst).append(rec)
    return rec


def fill_top(pid):
    """The highest point of a skip's fill (its soil volumes), or its floor, in the prop's frame."""
    path = os.path.join(CATALOG, "junk", pid, "collision.json")
    d = json.load(open(path, encoding="utf-8"))
    fills = [v["aabb"]["max"][2] for v in d["volumes"] if v["phys"] == "soil"]
    floors = [v["aabb"]["max"][2] for v in d["volumes"] if v["aabb"]["max"][2] < 0.5]
    return max(fills) if fills else (max(floors) if floors else 0.2)


def recycle_sign(p, n_out, w, h, z0, which):
    """A pictogram signboard (recycle_signs: 4 x 2 cells: glass, paper, wood, garden / metal, rubble, electronics,
    hazardous) on a face or a railing, its back plate behind it."""
    n = K.unit([n_out[0], n_out[1]])
    d = np.array([-n[1], n[0]])
    c = np.asarray(p, float) + n * 0.03
    r, cc = divmod(which, 4)
    rr = np.array([d[0], d[1], 0.0])
    base = np.array([c[0], c[1], z0])
    P = [base - rr * w / 2, base + rr * w / 2, base + rr * w / 2 + K.UP * h, base - rr * w / 2 + K.UP * h]
    i = 0.01

    def uv(u, v):
        return ((cc + i + (1 - 2 * i) * u) / 4.0, 1.0 - (r + 1 - (i + (1 - 2 * i) * v)) / 2.0)

    K.quad("PSignR", P, [uv(0, 0), uv(1, 0), uv(1, 1), uv(0, 1)], (n[0], n[1], 0.0))
    back = np.asarray(p, float) + n * 0.012
    g.emit_box("PWinFrame", (back[0], back[1], z0 - 0.02), (w + 0.04, 0.025, h + 0.04), math.atan2(d[1], d[0]),
               collide=False)


def slope_rail(a, b, za, zb, h=1.1, mat="PGalv", name="cp_ramp_rail"):
    """A railing along a slope (a ramp's edge), posts every 1.6 m, and its sloped player clip."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    n = max(1, int(L / 1.6))
    for i in range(n + 1):
        t = i / n
        p = a + (b - a) * t
        z = za + (zb - za) * t
        K.tube(mat, [(p[0], p[1], z), (p[0], p[1], z + h)], 0.024, 6)
    for zz in (h - 0.025, h * 0.5):
        K.tube(mat, [(a[0], a[1], za + zz), (b[0], b[1], zb + zz)], 0.022, 6)
    d = (b - a) / L
    nn = np.array([-d[1], d[0]]) * 0.04
    pts = [(q[0] + s * nn[0], q[1] + s * nn[1], z + dz) for q, z in ((a, za), (b, zb)) for s in (-1, 1)
           for dz in (0.0, h)]
    g.emit_hull("PGalv", pts, name=name, kind="player_clip", visual=False)


def white_line(a, b, z, w=0.12, color="white"):
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    c = (a + b) / 2
    K.palette_box(color, (c[0], c[1], z), (L, w, 0.004), math.atan2(b[1] - a[1], b[0] - a[0]))


def arrow(c, ang, z, size=2.4):
    """A painted one-way arrow on the deck (white): a shaft and a head."""
    d = np.array([math.cos(ang), math.sin(ang)])
    n = np.array([-d[1], d[0]])
    c = np.asarray(c, float)
    white_line(c - d * size * 0.5, c + d * size * 0.35, z, 0.22)
    tip = c + d * size * 0.5
    for s in (-1, 1):
        white_line(tip, tip - d * size * 0.3 + n * s * size * 0.22, z + 0.001, 0.2)


# ------------------------------------------------------------------ the ring deck
def deck(rng):
    D, Sl = Y + DECK, Y + CLEAR
    ox0, oy0, ox1, oy1 = OUT
    ix0, iy0, ix1, iy1 = INN
    fx0, fy0, fx1, fy1 = FIL
    tx0, ty0, tx1, ty1 = TUN
    # the earth fill (solid, walkable top) and the slab on columns over the bays and the underpass
    fills = [(ox0, fy1, ox1, oy1), (ox0, fy0, fx0, fy1), (fx1, fy0, ox1, fy1), (ox0, oy0, tx0, fy0), (tx1, oy0, ox1, fy0)]
    for k, (a0, b0, a1, b1) in enumerate(fills):
        PL.box("PYard", a0, b0, Y - 0.3, a1, b1, D, name=f"cp_deck_fill{k}")
    slabs = [(fx0, iy1, fx1, fy1), (fx0, fy0, tx0, iy0), (tx1, fy0, fx1, iy0), (fx0, iy0, ix0, iy1),
             (ix1, iy0, fx1, iy1), (tx0, oy0, tx1, iy0)]
    for k, (a0, b0, a1, b1) in enumerate(slabs):
        PL.box("PYard", a0, b0, Sl, a1, b1, D, name=f"cp_deck_slab{k}")
    # columns along the courtyard's edges (and at the underpass mouth), a downstand beam over them
    cols = []
    for x in np.linspace(ix0 + 0.25, ix1 - 0.25, 10):
        cols += [(x, iy1 + 0.25), (x, iy0 - 0.25)]
    for y in np.linspace(iy0 + 0.25, iy1 - 0.25, 5)[1:-1]:
        cols += [(ix0 + 0.25, y), (ix1 - 0.25, y)]
    for x in (tx0 + 0.25, tx1 - 0.25):
        cols.append((x, iy0 - 0.25))
    for k, (x, y) in enumerate(sorted(set((round(a, 2), round(b, 2)) for a, b in cols))):
        if tx0 + 0.5 < x < tx1 - 0.5 and y < iy0:
            continue
        PL.box("PConcrete", x - 0.25, y - 0.25, Y, x + 0.25, y + 0.25, Sl, name=f"cp_col{k}")
        if y < iy0 + 1:                                 # hazard bands on the columns by the underpass traffic
            K.palette_box("hazard", (x, y - 0.26, Y + 0.05), (0.5, 0.01, 0.6), 0.0)
    # the retaining walls' facing (outside) and the bays' back walls (inside): printed concrete, proud of the fill
    outer = [((ox1, oy1), (ox0, oy1)), ((ox0, oy1), (ox0, oy0)), ((ox1, oy0), (ox1, oy1)),
             ((ix0, oy0), (tx0, oy0)), ((tx1, oy0), (ix1, oy0))]
    for a, b in outer:
        PL.strip("PConcreteStain", a, b, 0.0, 0.06, Y - 0.3, D - 0.02)
    # (each runs so that its right-hand side faces into the bays or the underpass)
    inner = [((fx0, fy1), (fx1, fy1)), ((fx0, fy0), (fx0, fy1)), ((fx1, fy1), (fx1, fy0)), ((tx0, fy0), (fx0, fy0)),
             ((fx1, fy0), (tx1, fy0)), ((tx0, oy0), (tx0, fy0)), ((tx1, fy0), (tx1, oy0))]
    for a, b in inner:
        PL.strip("PConcreteStain", a, b, 0.0, 0.04, Y, Sl - 0.01)
    for a, b in outer:                           # a precast coping and pilasters every 6 m on the retaining walls
        PL.strip("PConcrete", a, b, 0.12, 0.1, D - 0.35, D + 0.0)
        a2, b2 = np.asarray(a, float), np.asarray(b, float)
        L = float(np.linalg.norm(b2 - a2))
        d = (b2 - a2) / L
        nrm = PL.outward(a, b)
        for s_ in np.arange(3.0, L - 1.0, 6.0):
            c = a2 + d * s_ + nrm * 0.14
            g.emit_box("PConcreteStain", (c[0], c[1], Y - 0.3), (0.5, 0.16, D - 0.35 - (Y - 0.3)),
                       math.atan2(d[1], d[0]), collide=False)
    walls = {f"o{k}": (a, b) for k, (a, b) in enumerate(outer)}
    PL.weather_walls(walls, 0.12, Y - 0.3, D, rng, moss="o0", grime_proud=0.0)
    for a, b in inner:
        n_in = PL.outward(a, b)
        K.wall_grime(np.asarray(a, float) + n_in * 0.05, np.asarray(b, float) + n_in * 0.05, n_in, Y, 0.7,
                     cell="grime0")
    # the ramps: sloped slabs on wedge walls, railed both sides
    for name, (x0, y0, x1, y1) in (("w", S["RAMP_W"]["at"]), ("e", S["RAMP_E"]["at"])):
        PL.ramp(f"cp_ramp_{name}", x0, y0, x1, y1, Y, D, "+y", mat="PYard", steps=False)
        pts = [(x, y, z) for x in (x0, x1) for y, z in ((y0, Y + 0.02), (y1, D))] + \
              [(x, y, Y - 0.3) for x in (x0, x1) for y in (y0, y1)]
        g.emit_hull("PYard", pts, collide=False)
        for xs, sgn in ((x0, -1), (x1, 1)):
            pts = [(xs + sgn * dx, y, z) for dx in (0.0, 0.3) for y, z in ((y0 - 0.5, Y + 0.15), (y1, D + 0.15))] + \
                  [(xs + sgn * dx, y, Y - 0.3) for dx in (0.0, 0.3) for y in (y0 - 0.5, y1)]
            g.emit_hull("PConcreteStain", pts, name=f"cp_ramp_{name}_wall")
            slope_rail((xs + sgn * 0.15, y0 - 0.3), (xs + sgn * 0.15, y1), Y + 0.17, D + 0.15,
                       name=f"cp_ramp_{name}_rail")
        for y in np.arange(y0 + 2.0, y1 - 1.0, 3.0):                      # anti-skid grooves
            z = Y + (y - y0) / (y1 - y0) * DECK
            white_line((x0 + 1.0, y), (x1 - 1.0, y), z + 0.012, 0.1, "grey")
    # kerbs and railings round both edges of the deck (a gap at the courtyard stair's landing)
    edges_out = [((ox0, oy1 - 0.15), (ox1, oy1 - 0.15)), ((ox0 + 0.15, oy0), (ox0 + 0.15, oy1)),
                 ((ox1 - 0.15, oy0), (ox1 - 0.15, oy1)), ((ix0, oy0 + 0.15), (ix1, oy0 + 0.15))]
    edges_in = [((ix0, iy1 + 0.15), (ix1, iy1 + 0.15)), ((ix0, iy0 - 0.15), (ix1, iy0 - 0.15)),
                ((ix0 - 0.15, iy0), (ix0 - 0.15, iy1)), ((ix1 + 0.15, iy0), (ix1 + 0.15, 642.9)),
                ((ix1 + 0.15, 644.7), (ix1 + 0.15, iy1))]
    for k, (a, b) in enumerate(edges_out + edges_in):
        PL.seg_box("PConcrete", a, b, D, D + 0.12, 0.3, collide=False)
        PL.rail(a, b, D + 0.12, mat="PGalv", name=f"cp_rail{k}")
    # markings: one-way arrows, a yellow edge line, a stop line at each skip
    for c, ang in (((821.5, 630.0), math.pi / 2), ((821.5, 645.0), math.pi / 2), ((840.0, 657.5), 0.0),
                   ((870.0, 657.5), 0.0), ((893.0, 645.0), -math.pi / 2), ((893.0, 625.0), -math.pi / 2)):
        arrow(c, ang, D + 0.004)
    for a, b in (((ox0 + 1.0, oy1 - 0.9), (ox1 - 1.0, oy1 - 0.9)), ((ox0 + 0.9, oy0 + 1.0), (ox0 + 0.9, oy1 - 1.0)),
                 ((ox1 - 0.9, oy0 + 1.0), (ox1 - 0.9, oy1 - 1.0))):
        white_line(a, b, D + 0.003, 0.12, "hazard")
    for sk in PLAN["skips"]:
        x, y = sk["at"]
        if sk["yaw"] == 0:
            white_line((x - 2.6, oy1 - 2.6), (x + 2.6, oy1 - 2.6), D + 0.003, 0.2)
        else:
            xe = ox0 + 2.6 if x < 850 else ox1 - 2.6
            white_line((xe, y - 2.6), (xe, y + 2.6), D + 0.003, 0.2)
    # the underpass: hazard stripes on the portals, a clearance board, its walls' grime
    for y in (oy0 - 0.01, iy0 + 0.01):
        K.palette_box("hazard", ((tx0 + tx1) / 2, y, Sl - 0.3), (tx1 - tx0, 0.02, 0.3), 0.0)
    K.sign(((tx0 + tx1) / 2 + 3.0, oy0), (0, -1), 0.5, 0.5, Sl + 0.0, 2)
    # weathering on the deck: cracks, oil, puddles, litter at the skip edge
    for _ in range(26):
        side = rng.integers(0, 4)
        if side == 0:
            c = (rng.uniform(ox0 + 2, ox1 - 2), rng.uniform(fy1 + 1, oy1 - 1))
        elif side == 1:
            c = (rng.uniform(ox0 + 1, fx0 + 5), rng.uniform(oy0 + 2, oy1 - 2))
        elif side == 2:
            c = (rng.uniform(fx1 - 5, ox1 - 1), rng.uniform(oy0 + 2, oy1 - 2))
        else:
            c = (rng.uniform(ix0, ix1), rng.uniform(oy0 + 1, iy0 - 1))
        kind = ["crack", "crack", "oil", "litter", "crack"][rng.integers(0, 5)]
        K.ground_decal(kind, c, D + 0.02, rng.uniform(1.4, 3.0), rng.uniform(1.4, 3.0), rng.uniform(0, 3.1))
    for c in ((835.0, 657.0), (880.0, 656.0), (818.0, 625.0), (896.0, 640.0), (842.0, 612.0)):
        K.ground_decal("puddle", c, D + 0.024, rng.uniform(1.6, 2.8), rng.uniform(1.2, 2.0), rng.uniform(0, 3.1),
                       mat="PPuddle")
    edge = [(ox0 + 0.35, oy1 - 0.35), (ox1 - 0.35, oy1 - 0.35)]
    K.weeds_along(edge, 1.1, rng, lambda x, y: D + 0.12, h=(0.2, 0.45), p=0.6, jitter=0.05)
    for a, b in (((ox0 + 0.35, oy0 + 1), (ox0 + 0.35, oy1 - 1)), ((ox1 - 0.35, oy0 + 1), (ox1 - 0.35, oy1 - 1))):
        K.weeds_along([a, b], 1.2, rng, lambda x, y: D + 0.12, h=(0.2, 0.45), p=0.55, jitter=0.05)


# ------------------------------------------------------------------ the courtyard stair
def stair():
    D = Y + DECK
    PL.ramp("cp_stair", 882.6, 639.3, 884.6, 643.0, Y, D, "+y", mat="PSteel")
    PL.box("PGrating", 882.6, 643.0, D - 0.15, 885.0, 644.6, D, name="cp_stair_land")
    slope_rail((882.5, 639.3), (882.5, 643.0), Y, D, mat="PYellow", name="cp_stair_rail")
    PL.rail((882.5, 643.0), (882.5, 644.6), D, mat="PYellow", name="cp_stair_rail_top")
    PL.rail((882.6, 644.7), (885.0, 644.7), D, mat="PYellow", name="cp_stair_rail_top")
    for x, y in ((882.6, 643.0), (882.6, 644.6), (884.9, 643.0)):
        K.tube("PSteel", [(x, y, Y), (x, y, D - 0.15)], 0.05, 6)


# ------------------------------------------------------------------ the e-waste shed
def ewaste_shed(rng):
    x0, y0, x1, y1 = S["EW"]["at"]                # 843 630 871 640, open to the south
    zf, zb = Y + 4.5, Y + 4.0                     # the roof's front (south) and back eaves

    def zr(y):
        return zf + (zb - zf) * (y - y0) / (y1 - y0)

    for x in np.arange(x0, x1 + 0.01, 4.0):       # the frame: posts front and back, rafters
        for y in (y0, y1):
            PL.box("PSteel", x - 0.1, y - 0.1, Y, x + 0.1, y + 0.1, zr(y) - 0.12, name="cp_ew_post")
        g.beam("PSteel", (x, y0, zr(y0) - 0.32), (x, y1, zr(y1) - 0.32), 0.12, 0.2, collide=False)
    g.beam("PSteel", (x0, y0, zf - 0.42), (x1, y0, zf - 0.42), 0.15, 0.3, collide=False)
    # the clad walls: back (north) and the two ends, a concrete upstand at their foot (sheet: bullets pass)
    PL.seg_box("PConcrete", (x0, y1), (x1, y1), Y - 0.2, Y + 0.4, 0.2, name="cp_ew_kerb")
    PL.seg_box("PSheet", (x0, y1 + 0.12), (x1, y1 + 0.12), Y + 0.4, zb - 0.1, 0.06, name="cp_ew_back",
               phys="sheet_metal")
    for x in (x0 - 0.12, x1 + 0.12):
        PL.seg_box("PConcrete", (x, y0 + 0.5), (x, y1), Y - 0.2, Y + 0.4, 0.2, name="cp_ew_kerb")
        pts = [(x + dx, y, z) for dx in (-0.03, 0.03) for y, z in ((y0 + 0.5, Y + 0.4), (y1, Y + 0.4),
                                                                  (y1, zb - 0.1), (y0 + 0.5, zr(y0 + 0.5) - 0.1))]
        g.emit_hull("PSheet", pts, name="cp_ew_end", phys="sheet_metal")
    # the roof: a sheet slab, walkable (the pit's perch), a gutter along its front
    pts = [(x, y, zr(y) + dz) for x in (x0 - 0.35, x1 + 0.35) for y in (y0 - 0.5, y1 + 0.4) for dz in (-0.12, 0.0)]
    g.emit_hull("PRoofSheet", pts, name="cp_ew_roof")
    K.tube("PGalv", [(x0 - 0.35, y0 - 0.55, zf - 0.15), (x1 + 0.35, y0 - 0.55, zf - 0.15)], 0.08, 8)
    K.downpipe(x1 + 0.35, y0 - 0.45, zf - 0.15, Y, (1, 0))
    recycle_sign(((x0 + x1) / 2, y0 - 0.5), (0, -1), 1.0, 1.0, zf - 1.4, 6)
    PL.weather_walls({"b": ((x1, y1 + 0.15), (x0, y1 + 0.15))}, 0.0, Y + 0.4, zb - 0.1, rng, grime="grime1",
                     grime_proud=0.0)
    # the racks along the back wall, stacked with old electronics (cover), cable pallets and stacks in front
    for k in range(5):
        rx = x0 + 1.0 + k * 5.4
        PL.box("PSteel", rx, y1 - 1.0, Y, rx + 4.6, y1 - 0.1, Y + 2.4, name="cp_ew_rack", visual=False)
        for xx in (rx, rx + 2.3, rx + 4.6):
            for yy in (y1 - 1.0, y1 - 0.1):
                K.tube("PSteel", [(xx, yy, Y), (xx, yy, Y + 2.4)], 0.035, 6)
        for z in (Y + 0.15, Y + 0.95, Y + 1.75):
            PL.box("PSteel", rx, y1 - 1.0, z - 0.04, rx + 4.6, y1 - 0.1, z, collide=False)
            for j in range(int(rng.integers(2, 5))):
                w = rng.uniform(0.6, 1.4)
                sx = rx + rng.uniform(0.0, 4.6 - w)
                PL.box("PStack", sx, y1 - 0.95, z, sx + w, y1 - 0.2, z + rng.uniform(0.45, 0.72), collide=False)
    for k, (cx, cy, h) in enumerate(((849.0, 633.5, 1.5), (853.0, 632.6, 1.1), (861.5, 633.2, 1.6),
                                     (865.0, 632.8, 0.9))):
        prop("pallet_empty", cx, cy, Y, yaw=rng.uniform(-8, 8))
        PL.box("PStack", cx - 0.55, cy - 0.38, Y + 0.17, cx + 0.55, cy + 0.38, Y + 0.17 + h, name=f"cp_ew_stack{k}")
    for cx, cy in ((857.0, 633.0), (869.0, 632.0)):
        prop("pallet_empty", cx, cy, Y, yaw=90.0)
        for j in range(5):
            r0 = 0.45 - 0.07 * j
            pts = [(cx + r0 * math.cos(a), cy + r0 * 0.7 * math.sin(a), Y + 0.25 + 0.06 * j + 0.03 * math.sin(3 * a))
                   for a in np.linspace(0, 2 * math.pi * 3, 36)]
            K.palette_tube(["black", "grey", "orange"][j % 3], pts, 0.025, 5)
    for k, (cx, cy) in enumerate(((845.6, 636.0), (846.4, 635.4), (850.8, 636.4), (859.2, 635.6), (862.8, 636.2),
                                  (868.4, 635.5))):
        prop("tv_old", cx, cy, Y, yaw=rng.uniform(150, 210))
    for cx, cy in ((854.4, 636.0), (855.3, 635.7), (865.6, 636.4)):
        prop("office_pc", cx, cy, Y, yaw=rng.uniform(160, 200))
    for cx, cy in ((852.0, 636.3), (870.0, 636.8)):
        prop("ewaste_cage", cx, cy, Y, front=(0, -1))
    for x in (849.0, 857.0, 865.0):
        prop("pendant_cage", x, 635.0, zr(635.0) - 0.45, front=(0, -1))
    forklift((875.0, 633.5), math.pi, rng)
    K.ground_decal("oil", (874.0, 633.0), Y + 0.03, 2.0, 1.6, 0.4)


def forklift(c, ang, rng):
    """A small yellow forklift (kit): body, counterweight, overhead guard, mast and forks, seat, wheels."""
    d = np.array([math.cos(ang), math.sin(ang)])
    n = np.array([-d[1], d[0]])
    yaw = math.atan2(d[1], d[0])

    def P(a, b, z=0.0):
        q = np.asarray(c, float) + d * a + n * b
        return (q[0], q[1], Y + z)

    K.chamfer_box("PYellow", P(0.0, 0.0, 0.25), (1.9, 1.05, 0.75), yaw, 0.08, collide=False)
    K.chamfer_box("PWinFrame", P(-0.85, 0.0, 0.3), (0.45, 1.0, 0.8), yaw, 0.1, collide=False)
    for a in (-0.7, 0.55):
        for b in (-0.55, 0.55):
            K.palette_tube("rubber", [P(a, b - 0.09, 0.3), P(a, b + 0.09, 0.3)], 0.3, 10)
    for a, b in ((-0.6, -0.48), (-0.6, 0.48), (0.45, -0.48), (0.45, 0.48)):
        K.tube("PWinFrame", [P(a, b, 0.95), P(a, b, 2.05)], 0.03, 6)
    g.emit_box("PWinFrame", P(-0.07, 0.0, 2.02), (1.1, 1.0, 0.06), yaw, collide=False)
    K.chamfer_box("PWinFrame", P(-0.25, 0.0, 1.0), (0.45, 0.5, 0.15), yaw, 0.04, collide=False)
    for b in (-0.3, 0.3):
        g.emit_box("PSteel", P(1.05, b, 0.1), (0.1, 0.12, 2.3), yaw, collide=False)
        g.emit_box("PSteel", P(1.65, b, 0.08), (1.1, 0.12, 0.05), yaw, collide=False)
    g.emit_box("PSteel", P(1.08, 0.0, 0.45), (0.06, 0.9, 0.5), yaw, collide=False)
    K.palette_box("lamp_red", P(-1.08, 0.4, 0.9), (0.04, 0.12, 0.08), yaw)
    g.emit_hull("PYellow", [P(a, b, z) for a in (-1.1, 1.1) for b in (-0.55, 0.55) for z in (0.0, 2.08)],
                name="cp_forklift", visual=False, phys="metal_heavy")


# ------------------------------------------------------------------ the compactor and the skip lorry
def compactor(rng):
    x0, y0, x1, y1 = S["CMP"]["at"]               # 900.3 608.5 908 620 (the unit stands along the wall)
    D = Y + DECK
    ux0, ux1 = 900.35, 903.0
    # the ram unit with its hopper at deck level (its hood the top: non-walkable), the closed container
    K.chamfer_box("PPanelBlue", (ux0 + (ux1 - ux0) / 2, 610.5, Y), (ux1 - ux0, 3.4, 2.3), 0.0, 0.06, collide=False)
    hop = [(x, y, z) for y in (608.9, 612.1) for x, z in ((ux0, D + 0.05), (ux0, D + 0.75), (ux1, Y + 2.3),
                                                          (ux1, Y + 3.2), (ux0 + 0.6, Y + 3.2))]
    g.emit_hull("PPanelBlue", hop, name="cp_compactor_unit", walkable=False)
    g.emit_hull("PPanelBlue", [(x, y, z) for x in (ux0, ux1) for y in (608.8, 612.2) for z in (Y, Y + 2.3)],
                name="cp_compactor_unit", visual=False, walkable=False)
    K.palette_box("hazard", (ux0 + (ux1 - ux0) / 2, 608.79, Y + 1.6), (ux1 - ux0, 0.01, 0.35), 0.0)
    K.palette_box("hazard", (ux1 + 0.005, 610.5, Y + 1.6), (0.01, 3.2, 0.35), 0.0)
    K.chamfer_box("PSteel", (ux0 + (ux1 - ux0) / 2, 616.2, Y + 0.25), (ux1 - ux0 - 0.1, 7.9, 2.15), 0.0, 0.08,
                  name="cp_compactor_box", walkable=False)
    for y in np.arange(613.0, 620.0, 1.0):
        g.emit_box("PSteel", (ux1 + 0.02, y, Y + 0.3), (0.06, 0.1, 2.0), 0.0, collide=False)
    for x in (ux0 + 0.4, ux1 - 0.4):
        g.beam("PSteel", (x, 612.3, Y + 0.05), (x, 620.1, Y + 0.05), 0.2, 0.2, collide=False)
    K.wall_decal("rust3", (ux1 + 0.06, 616.0, Y + 2.3), (1, 0), 3.0, 1.8)
    # the hydraulic pack, its hoses, the control cabinet (loot) by the unit
    K.chamfer_box("PPanelBlue", (904.1, 610.0, Y), (1.2, 1.6, 1.2), 0.0, 0.05, name="cp_compactor_pack")
    for k in range(3):
        K.palette_tube("black", K.fillet([(903.5, 609.6 + 0.3 * k, Y + 0.9), (903.3, 609.6 + 0.3 * k, Y + 1.4),
                                          (ux1, 609.6 + 0.3 * k, Y + 1.5)], 0.2), 0.025, 5)
    K.ground_decal("oil", (904.5, 612.0), Y + 0.03, 2.2, 1.8, 0.2)
    recycle_sign((ux0 - 0.05, 610.5), (-1, 0), 0.6, 0.6, D + 0.9, 1)


def skip_lorry(c, ang, rng, skip_kind="rolloff_skip_metal"):
    """A stalled hook-lift lorry (kit cab and chassis) carrying a catalog roll-off skip."""
    d = np.array([math.cos(ang), math.sin(ang)])
    n = np.array([-d[1], d[0]])
    yaw = math.atan2(d[1], d[0])

    def P(a, b, z=0.0):
        q = np.asarray(c, float) + d * a + n * b
        return (q[0], q[1], Y + z)

    K.chamfer_box("PYellow", P(3.6, 0.0, 0.8), (2.0, 2.45, 2.2), yaw, 0.15, collide=False)        # the cab
    K.chamfer_box("PWinFrame", P(3.6, 0.0, 0.5), (2.2, 2.5, 0.35), yaw, 0.08, collide=False)
    for b in (-1.0, 1.0):
        K.palette_box("white", P(4.62, b * 0.85, 0.72), (0.04, 0.3, 0.16), yaw)
    q0, q1 = np.array(P(4.61, -1.05, 1.75)), np.array(P(4.61, 1.05, 1.75))
    Q = [q0, q1, q1 + [0, 0, 0.9], q0 + [0, 0, 0.9]]
    if np.dot(np.cross(Q[1] - Q[0], Q[3] - Q[0]), [d[0], d[1], 0.0]) < 0:
        Q = [Q[1], Q[0], Q[3], Q[2]]
    K.quad("Glass", Q, np.zeros((4, 2)), (d[0], d[1], 0.0))                                      # the windscreen
    for b in (-0.5, 0.5):
        g.beam("PSteel", P(-3.4, b, 0.75), P(2.6, b, 0.75), 0.2, 0.3, collide=False)
    for a in (3.5, -1.2, -2.6):
        for b in (-1.05, 1.05):
            K.palette_tube("rubber", [P(a, b - 0.17 * np.sign(b), 0.52), P(a, b + 0.17 * np.sign(b), 0.52)], 0.52, 12)
            K.palette_tube("chrome", [P(a, b + 0.18 * np.sign(b), 0.52), P(a, b + 0.2 * np.sign(b), 0.52)], 0.25, 8)
    g.beam("PSteel", P(2.2, 0.0, 1.05), P(2.6, 0.0, 3.0), 0.35, 0.35, collide=False)                 # the hook arm
    g.emit_hull("PYellow", [P(a, b, z) for a in (2.55, 4.7) for b in (-1.25, 1.25) for z in (0.0, 3.0)],
                name="cp_lorry_cab", visual=False, phys="sheet_metal")
    g.emit_hull("PSteel", [P(a, b, z) for a in (-3.6, 2.6) for b in (-1.1, 1.1) for z in (0.0, 1.05)],
                name="cp_lorry_chassis", visual=False, phys="metal_heavy")
    sk = P(-0.5, 0.0, 1.05)
    prop(skip_kind, sk[0], sk[1], sk[2], yaw=math.degrees(yaw))


# ------------------------------------------------------------------ the fence and its gates
def fence(rng):
    """2.0 m weld-mesh panels on posts every 2.5 m round the site, gaps for the gates and the north breach; a player
    clip to its top (a mantle clears it; bullets pass)."""
    x0, y0, x1, y1 = PLAN["site"]
    poly = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
    gaps = [(np.array(gt["at"], float), gt["w"], gt["id"]) for gt in PLAN["gates"]]
    pts, _ = g.resample(np.array(poly, float), 2.5)
    H = 2.0
    for a, b in zip(pts[:-1], pts[1:]):
        mid = (a + b) / 2
        if any(np.linalg.norm(mid - gp) < gw / 2 + 0.3 for gp, gw, _ in gaps):
            continue
        za, zb = float(g.T.z(*a)), float(g.T.z(*b))
        for p, z in ((a, za), (b, zb)):
            K.tube("PGalv", [(p[0], p[1], z - 0.3), (p[0], p[1], z + H + 0.1)], 0.04, 6)
        L = float(np.linalg.norm(b - a))
        d = (b - a) / L
        nrm = np.array([-d[1], d[0], 0.0])
        for zz in (0.08, H - 0.03):
            K.tube("PGalv", [(a[0], a[1], za + zz), (b[0], b[1], zb + zz)], 0.02, 5)
        Q = [np.array([a[0], a[1], za + 0.05]), np.array([b[0], b[1], zb + 0.05]), np.array([b[0], b[1], zb + H]),
             np.array([a[0], a[1], za + H])]
        uv = [(0.0, 0.05), (L, 0.05), (L, H), (0.0, H)]
        for sgn in (1, -1):                       # both windings (the mesh material culls back faces)
            Qs = Q if sgn > 0 else [Q[1], Q[0], Q[3], Q[2]]
            uvs = uv if sgn > 0 else [uv[1], uv[0], uv[3], uv[2]]
            if np.dot(np.cross(Qs[1] - Qs[0], Qs[3] - Qs[0]), nrm * sgn) < 0:
                Qs = [Qs[1], Qs[0], Qs[3], Qs[2]]
                uvs = [uvs[1], uvs[0], uvs[3], uvs[2]]
            K.quad("PMesh", Qs, uvs, nrm * sgn)
        PL.seg_box("PMesh", a, b, min(za, zb) - 0.3, max(za, zb) + H, 0.1, name="cp_fence", kind="player_clip",
                   visual=False)
        if rng.random() < 0.35:
            K.weeds_along([a, b], 0.6, rng, g.T.z, h=(0.3, 0.9), p=0.8,
                          kinds=["grass", "grass2", "dry", "seed", "thistle", "grass5"])
    # K9: the sliding gate rolled aside outside the fence (east), its runner; GW: the leaf swung in; GE: chained
    # double leaves, one pushed in; B1: two panels flat on the ground
    gate = {gt["id"]: gt for gt in PLAN["gates"]}
    k9 = np.array(gate["K9"]["at"])
    z = float(g.T.z(*k9))
    gx0 = k9[0] + gate["K9"]["w"] / 2 + 0.2
    for zz in (0.1, 1.0, 1.95):
        K.tube("PGalv", [(gx0, y0 - 0.35, z + zz), (gx0 + 10.0, y0 - 0.35, z + zz)], 0.04, 6)
    Q = [np.array([gx0, y0 - 0.35, z + 0.1]), np.array([gx0 + 10.0, y0 - 0.35, z + 0.1]),
         np.array([gx0 + 10.0, y0 - 0.35, z + 1.95]), np.array([gx0, y0 - 0.35, z + 1.95])]
    K.quad("PMesh", Q, [(0, 0), (10, 0), (10, 1.85), (0, 1.85)], (0, -1.0, 0))
    K.quad("PMesh", [Q[1], Q[0], Q[3], Q[2]], [(10, 0), (0, 0), (0, 1.85), (10, 1.85)], (0, 1.0, 0))
    for x in (gx0, gx0 + 10.0):
        K.palette_tube("rubber", [(x, y0 - 0.45, z + 0.1), (x, y0 - 0.25, z + 0.1)], 0.1, 8)
    for x in (k9[0] - gate["K9"]["w"] / 2, k9[0] + gate["K9"]["w"] / 2):
        K.tube("PGalv", [(x, y0, z - 0.3), (x, y0, z + 2.3)], 0.08, 8)
    gw = np.array(gate["GW"]["at"])
    zw = float(g.T.z(*gw))
    K.tube("PGalv", [(x0 + 0.05, gw[1] - 1.25, zw), (x0 + 0.05, gw[1] - 1.25, zw + 2.0)], 0.05, 6)
    leaf = [np.array([x0 + 0.05, gw[1] - 1.25, zw + 0.1]), np.array([x0 + 2.3, gw[1] - 0.6, zw + 0.1]),
            np.array([x0 + 2.3, gw[1] - 0.6, zw + 1.9]), np.array([x0 + 0.05, gw[1] - 1.25, zw + 1.9])]
    ln = K.unit(np.cross(leaf[1] - leaf[0], leaf[3] - leaf[0]))
    K.quad("PMesh", leaf, [(0, 0), (2.3, 0), (2.3, 1.8), (0, 1.8)], ln)
    K.quad("PMesh", [leaf[1], leaf[0], leaf[3], leaf[2]], [(2.3, 0), (0, 0), (0, 1.8), (2.3, 1.8)], -ln)
    K.tube("PGalv", [leaf[0], leaf[1], leaf[2], leaf[3], leaf[0]], 0.025, 5)
    ge = np.array(gate["GE"]["at"])
    ze = float(g.T.z(*ge))
    half = gate["GE"]["w"] / 2
    K.tube("PGalv", [(x1, ge[1] - half, ze + 0.1), (x1, ge[1], ze + 0.1), (x1, ge[1], ze + 1.95),
                     (x1, ge[1] - half, ze + 1.95), (x1, ge[1] - half, ze + 0.1)], 0.03, 5)
    for sgn in (1, -1):
        Q = [np.array([x1, ge[1] - half, ze + 0.1]), np.array([x1, ge[1], ze + 0.1]), np.array([x1, ge[1], ze + 1.95]),
             np.array([x1, ge[1] - half, ze + 1.95])]
        Q = Q if sgn > 0 else [Q[1], Q[0], Q[3], Q[2]]
        K.quad("PMesh", Q, [(0, 0), (half, 0), (half, 1.85), (0, 1.85)], (sgn * 1.0, 0, 0))
    PL.seg_box("PMesh", (x1, ge[1] - half), (x1, ge[1]), ze - 0.3, ze + 2.0, 0.1, name="cp_gate_e", kind="player_clip",
               visual=False)
    pushed = [np.array([x1, ge[1] + 0.1, ze + 0.1]), np.array([x1 - 2.2, ge[1] + 2.2, ze + 0.1]),
              np.array([x1 - 2.2, ge[1] + 2.2, ze + 1.95]), np.array([x1, ge[1] + 0.1, ze + 1.95])]
    pn = K.unit(np.cross(pushed[1] - pushed[0], pushed[3] - pushed[0]))
    K.quad("PMesh", pushed, [(0, 0), (3.0, 0), (3.0, 1.85), (0, 1.85)], pn)
    K.quad("PMesh", [pushed[1], pushed[0], pushed[3], pushed[2]], [(3.0, 0), (0, 0), (0, 1.85), (3.0, 1.85)], -pn)
    K.palette_tube("chrome", [(x1 + 0.05, ge[1] - 0.2, ze + 1.0 + 0.04 * math.sin(a)) for a in np.linspace(0, 6, 8)],
                   0.012, 4)
    b1 = np.array(gate["B1"]["at"])
    zb1 = float(g.T.z(*b1))
    for k, (dx, dy, ang) in enumerate(((-1.4, -1.2, 0.15), (1.3, 1.1, -0.2))):
        c = b1 + np.array([dx, dy])
        dd = np.array([math.cos(ang), math.sin(ang)])
        nn = np.array([-dd[1], dd[0]])
        Q = [np.array([*(c - dd * 1.25 - nn * 0.95), zb1 + 0.04]), np.array([*(c + dd * 1.25 - nn * 0.95), zb1 + 0.04]),
             np.array([*(c + dd * 1.25 + nn * 0.95), zb1 + 0.12]), np.array([*(c - dd * 1.25 + nn * 0.95), zb1 + 0.12])]
        qn = K.unit(np.cross(Q[1] - Q[0], Q[3] - Q[0]))
        K.quad("PMesh", Q, [(0, 0), (2.5, 0), (2.5, 1.9), (0, 1.9)], qn)
        K.quad("PMesh", [Q[1], Q[0], Q[3], Q[2]], [(2.5, 0), (0, 0), (0, 1.9), (2.5, 1.9)], -qn)
        K.tube("PGalv", [Q[0], Q[1], Q[2], Q[3], Q[0]], 0.025, 5)
    K.track_decal("tyres", [(b1[0] - 1.0, y1 + 6.0), (b1[0], y1 - 4.0), (b1[0] + 3.0, y1 - 7.0)], 3.6,
                  lambda x, y: g.T.z(x, y) + 0.04)


# ------------------------------------------------------------------ the ground
def ground(rng):
    """Asphalt for the south yard and the service lanes, concrete in the courtyard and the bays, gravel margins
    inside the fence, weeds, puddles, oil, tyre marks, kerbs (all visual; the terrain pad is the floor)."""
    x0, y0, x1, y1 = PLAN["site"]
    ox0, oy0, ox1, oy1 = OUT
    ix0, iy0, ix1, iy1 = INN
    fx0, fy0, fx1, fy1 = FIL
    za = Y + 0.02

    def flat(mat, q, z):
        rep_ = g.mat_uv_scale(mat)
        V = np.array([(x, y, z) for x, y in q])
        g.B.add(mat, V, [(0, 1, 2, 3)], np.array([(x / rep_, y / rep_) for x, y in q]),
                normals=np.tile([0, 0, 1.0], (4, 1)))

    asphalt = [(x0 + 1.5, y0 + 1.5, x1 - 1.5, oy0), (x0 + 1.5, oy0, ox0, y1 - 1.5), (ox1, oy0, x1 - 1.5, y1 - 1.5),
               (ox0, oy1, ox1, y1 - 1.5)]
    for k, (a0, b0, a1, b1) in enumerate(asphalt):
        flat("PAsphalt", [(a0, b0), (a1, b0), (a1, b1), (a0, b1)], za + 0.002 * k)
    flat("PYard", [(fx0, fy0), (fx1, fy0), (fx1, fy1), (fx0, fy1)], za + 0.01)
    flat("PYard", [(TUN[0], TUN[1]), (TUN[2], TUN[1]), (TUN[2], TUN[3]), (TUN[0], TUN[3])], za + 0.012)
    for a0, b0, a1, b1 in ((x0, y0, x1, y0 + 1.5), (x0, y1 - 1.5, x1, y1), (x0, y0 + 1.5, x0 + 1.5, y1 - 1.5),
                           (x1 - 1.5, y0 + 1.5, x1, y1 - 1.5)):
        flat("PGravel", [(a0, b0), (a1, b0), (a1, b1), (a0, b1)], za + 0.008)
    # the courtyard's joints with weeds, the yard's patches and cracks, puddles, oil, glass by the banks
    for xx in np.arange(math.ceil(fx0 / 4.0) * 4.0, fx1, 4.0):
        for yy in np.arange(fy0 + rng.uniform(0, 3), fy1, rng.uniform(3.0, 6.0)):
            if rng.random() < 0.4 and not (ix0 < xx < ix1 and iy0 < yy < iy1 and 843 < xx < 871 and 630 < yy < 640):
                K.tuft(xx, yy, za + 0.01, rng.uniform(0.15, 0.4), ["grass", "clover", "moss", "dry"][rng.integers(0, 4)],
                       rng.uniform(0, 3))
    for _ in range(36):
        k = rng.integers(0, len(asphalt))
        a0, b0, a1, b1 = asphalt[k]
        c = (rng.uniform(a0 + 1, a1 - 1), rng.uniform(b0 + 1, b1 - 1))
        K.ground_decal(["patch", "crack", "crack", "oil", "litter"][rng.integers(0, 5)], c, za + 0.03,
                       rng.uniform(1.4, 3.2), rng.uniform(1.4, 3.2), rng.uniform(0, 3.1))
    for _ in range(9):
        k = rng.integers(0, len(asphalt))
        a0, b0, a1, b1 = asphalt[k]
        c = (rng.uniform(a0 + 2, a1 - 2), rng.uniform(b0 + 2, b1 - 2))
        K.ground_decal("puddle", c, za + 0.035, rng.uniform(1.6, 3.6), rng.uniform(1.2, 2.6), rng.uniform(0, 3.1),
                       mat="PPuddle")
    for c in ((834.0, 594.0), (838.0, 599.6), (845.0, 594.4)):
        K.ground_decal("litter", c, za + 0.034, 2.2, 2.2, rng.uniform(0, 3))
    for _ in range(14):
        c = (rng.uniform(ix0 + 1, ix1 - 1), rng.uniform(iy0 + 1, 629.5))
        K.ground_decal(["crack", "oil", "litter"][rng.integers(0, 3)], c, za + 0.03, rng.uniform(1.5, 3.0),
                       rng.uniform(1.5, 3.0), rng.uniform(0, 3.1))
    K.ground_decal("puddle", (835.0, 640.0), za + 0.036, 3.0, 2.2, 0.4, mat="PPuddle")
    K.ground_decal("puddle", (878.0, 626.0), za + 0.036, 2.4, 1.8, 1.2, mat="PPuddle")
    # tyre marks: in at the gate, up the ramp, round the service lane, out through the underpass
    zt = lambda x, y: Y + 0.06                                       # noqa: E731
    K.track_decal("tyres", [(857.0, 584.0), (857.0, 590.0), (840.0, 591.0), (821.5, 591.5)], 3.6, zt)
    K.track_decal("tyres", [(857.0, 592.0), (857.0, 606.5)], 3.6, zt)
    K.track_decal("tyres", [(920.0, 642.0), (911.0, 642.0), (911.0, 670.5), (880.0, 670.5), (820.0, 670.5),
                            (804.0, 668.0), (804.0, 605.0)], 3.6, zt)
    K.track_decal("tyres", [(892.5, 592.0), (880.0, 589.5), (862.0, 589.0)], 3.6, zt)
    # weeds along the retaining walls' feet and the fence
    for a, b in (((ox0, oy1 + 3.0), (ox1, oy1 + 3.0)), ((ox0 - 3.0, oy0), (ox0 - 3.0, oy1)),
                 ((ox1 + 3.0, oy0 + 12), (ox1 + 3.0, oy1))):
        K.weeds_along([a, b], 1.4, rng, g.T.z, h=(0.25, 0.7), p=0.6)
    for a, b in (((x0 + 0.8, y0 + 0.8), (x1 - 0.8, y0 + 0.8)), ((x0 + 0.8, y1 - 0.8), (x1 - 0.8, y1 - 0.8)),
                 ((x0 + 0.8, y0 + 0.8), (x0 + 0.8, y1 - 0.8)), ((x1 - 0.8, y0 + 0.8), (x1 - 0.8, y1 - 0.8))):
        K.weeds_along([a, b], 0.8, rng, g.T.z, h=(0.3, 1.0), p=0.8,
                      kinds=["grass", "grass2", "grass3", "dry", "dry2", "seed", "thistle", "rosette2"])


# ------------------------------------------------------------------ dressing and loot
def dress(rng):
    """The catalog props: the skips, the gate, the banks, the office, cars and barriers on the deck, junk, the bays'
    and the courtyard's contents, lamps."""
    D = Y + DECK
    ix0, iy0, ix1, iy1 = INN
    fx0, fy0, fx1, fy1 = FIL
    for sk in PLAN["skips"]:
        x, y = sk["at"]
        prop(sk["kind"], x, y, Y, yaw=sk["yaw"] + (180.0 if rng.random() < 0.5 else 0.0), name=f"cp_skip_{sk['id']}")
    # signs on the railing by each skip
    picto = dict(rolloff_skip_rubble=5, rolloff_skip_wood=2, rolloff_skip_green=3, rolloff_skip_metal=4,
                 rolloff_skip=1)
    for sk in PLAN["skips"]:
        x, y = sk["at"]
        if sk["yaw"] == 0:
            recycle_sign((x, OUT[3] - 0.15), (0, -1), 0.55, 0.55, D + 1.2, picto[sk["kind"]])
        else:
            xe = OUT[0] + 0.15 if x < 850 else OUT[2] - 0.15
            recycle_sign((xe, y), (1, 0) if x < 850 else (-1, 0), 0.55, 0.55, D + 1.2, picto[sk["kind"]])
    # the gate
    for sid in ("GHUT", "BOOM", "HZ", "OFF"):
        x, y, yaw = S[sid]["at"]
        pid = dict(GHUT="guard_hut", BOOM="boom_barrier", HZ="hazmat_cage", OFF="site_office")[sid]
        prop(pid, x, y, Y, yaw=yaw, name=f"cp_{pid}")
    for k, x in enumerate((832.6, 835.4, 838.2)):
        prop("bottle_bank", x, 596.6, Y, yaw=rng.uniform(-10, 10))
    for x in (843.0, 846.0):
        prop("textile_bank", x, 596.4, Y, front=(0, -1))
    for x, y in ((860.0, 586.8), (853.8, 586.8)):
        prop("traffic_cone", x, y, float(g.T.z(x, y)), yaw=rng.uniform(0, 90))
    prop("traffic_cone", 854.6, 589.6, Y, yaw=40.0, tilt=(90.0, 0.0))
    for x, y in ((875.6, 589.4), (876.4, 589.8)):
        prop("gas_bottle", x, y, Y, yaw=rng.uniform(0, 360))
    prop("drum_cluster", 878.0, 590.6, Y, yaw=0.0)
    prop("wheelie_bin", 870.6, 590.0, Y, front=(-1, 0))
    prop("wheelie_bin", 870.6, 590.8, Y, front=(-1, 0))
    prop("portable_toilet", 905.0, 589.5, Y, front=(0, 1))
    prop("pickup_truck_slate", 911.0, 615.0, Y, yaw=4.0)
    # the deck: two abandoned cars, barriers where the lane turns, junk dumped at the skip edge, cones
    prop("estate_car_open", 872.0, 614.0, D, yaw=-90.0)
    prop("suv_car_open", 845.0, 657.2, D, yaw=-90.0 + 6.0)
    for x, y, yaw in ((818.6, 658.2, 45.0), (896.0, 658.4, -45.0), (818.0, 612.0, 0.0), (895.6, 611.8, 0.0),
                      (853.0, 610.0, 90.0), (861.0, 610.2, 90.0)):
        prop("concrete_barrier", x, y, D, yaw=yaw)
    prop("water_barrier", 892.0, 609.2, D, yaw=12.0)
    for x, y, pid in ((826.0, 660.0, "bin_bag_heap"), (861.0, 660.2, "flytip_pile"), (889.0, 660.0, "bin_bag_heap"),
                      (815.8, 632.0, "bin_bag_heap"), (898.2, 650.0, "tyre_stack")):
        prop(pid, x, y, D, yaw=rng.uniform(0, 360) if pid != "tyre_stack" else 90.0)
    for x in (840.4, 841.0, 868.2):
        prop("traffic_cone", x, 656.6, D, yaw=rng.uniform(0, 90))
    # the bays: pallets, cages, bins, drums, cabinets; strip lights on the soffit
    for x in np.arange(ix0 + 2.0, ix1 - 1.0, 6.2):
        prop("led_panel", x, iy1 + 3.0, Y + CLEAR, front=(1, 0))
        if not (TUN[0] - 1 < x < TUN[2] + 1):
            prop("led_panel", x, iy0 - 3.0, Y + CLEAR, front=(1, 0))
    for y in np.arange(iy0 + 3.0, iy1 - 2.0, 6.0):
        prop("led_panel", ix0 - 3.0, y, Y + CLEAR, front=(0, 1))
        prop("led_panel", ix1 + 3.0, y, Y + CLEAR, front=(0, 1))
    for y in (609.5, 613.5, 619.0):
        prop("led_panel", 857.0, y, Y + CLEAR, front=(1, 0))
    for k in range(4):
        prop("pallet_empty", 831.5, 651.5, Y + 0.17 * k, yaw=rng.normal(0, 4))
        prop("timber_pallet", 873.0, 651.8, Y + 0.17 * k, yaw=rng.normal(0, 4))
    for x in (834.0, 834.8, 835.6, 836.4):
        prop("wheelie_bin", x, 652.4, Y, front=(0, -1))
    for x, y in ((850.0, 651.6), (851.0, 651.8), (878.5, 651.2)):
        prop("oil_drum", x, y, Y, yaw=rng.uniform(0, 360))
    for x in (857.0, 858.0, 859.0):
        prop("ewaste_cage", x, 652.2, Y, front=(0, -1))
    prop("drum_cluster", 825.6, 641.0, Y, yaw=90.0)
    prop("cement_bag_pallet", 825.8, 627.0, Y, yaw=90.0)
    prop("jerry_cans", 888.6, 627.8, Y, yaw=90.0)
    prop("tyre_stack", 889.0, 645.0, Y, yaw=90.0)
    prop("scrap_heap", 866.0, 618.2, Y, yaw=20.0)
    for x, y, front in ((842.0, 652.3, (0, -1)), (866.0, 652.3, (0, -1)), (881.5, 652.3, (0, -1)),
                        (823.5, 645.5, (1, 0)), (890.5, 638.5, (-1, 0)), (830.0, 616.5, (0, 1)),
                        (888.0, 616.5, (0, 1))):
        prop("garage_shelving", x, y, Y, front=front)
    for x, y in ((824.6, 630.5), (847.5, 651.6), (886.0, 619.0)):
        prop("box_stack", x, y, Y, yaw=rng.uniform(-15, 15))
    prop("drum_cluster", 880.0, 617.6, Y, yaw=0.0)
    for x, y in ((862.6, 651.8), (863.2, 651.6), (889.5, 622.6)):
        prop("gas_bottle", x, y, Y, yaw=rng.uniform(0, 360))
    prop("wood_crate", 845.0, 618.6, Y, yaw=10.0)
    prop("pallet_empty", 840.0, 619.0, Y, yaw=0.0)
    # the courtyard: small skips, junk, a light tower
    for k, (x, y, yaw) in enumerate(((833.4, 625.6, 0.0), (838.0, 625.4, 0.0), (833.6, 643.0, 0.0))):
        prop("skip", x, y, Y, yaw=yaw)
    prop("bin_bag_heap", 842.0, 625.0, Y, yaw=30.0)
    prop("flytip_pile", 877.0, 642.0, Y, yaw=-20.0)
    prop("light_tower", 880.0, 625.6, Y, yaw=200.0)
    # lamps round the outside
    for x, y, yawd in ((805.0, 600.0, 0.0), (805.0, 640.0, 0.0), (840.0, 676.0, -90.0), (880.0, 676.0, -90.0),
                       (912.0, 630.0, 180.0), (912.0, 660.0, 180.0), (880.0, 589.5, 90.0)):
        prop("street_lamp", x, y, float(g.T.z(x, y)), yaw=yawd)
    prop("wall_lantern", 857.0 - 6.0, OUT[1] - 0.06, Y + 2.0, front=(0, -1))


def loot():
    """Loot spots (placements loot_spots) and the catalog containers with them (from plan.json)."""
    spots = []
    skip_at = {sk["id"]: sk for sk in PLAN["skips"]}
    contain = [("ewaste_cage", "ewaste_cage"), ("pc_tower", "pc_tower"), ("first_aid_cabinet", "first_aid_cabinet"),
               ("duffel_bag", "duffel_bag"), ("metal_crate", "metal_crate"), ("filing_cabinet_2", "filing_cabinet_2"),
               ("gang_box", "gang_box"), ("toolbox", "toolbox"), ("garage_cabinet", "garage_cabinet"),
               ("backpack", "backpack"), ("ammo_box", "ammo_box"), ("control_cabinet", "control_cabinet")]
    fronts = dict(EW=(0, -1), GHUT=(1, 0), BAYS=None, OFF=(0, 1), CMP=(1, 0), RING=(0, 1), BANKS=(0, -1), HZ=(0, -1),
                  SKIP=(0, -1))
    tables = dict(L1="cp_common", L2="cp_tools", L3="cp_electronics")
    for k, l in enumerate(PLAN["loot"]):
        where, at, what, tier = l["where"], l["at"], l["what"], l["tier"]
        z = Y
        if isinstance(at, str):                    # inside a skip: on its fill
            sk = skip_at[at]
            at = sk["at"]
            z = Y + fill_top(sk["kind"]) + 0.02
        elif where == "RING":
            at = (874.0, 614.0)                    # in the estate car's boot (its rear is east)
            z = Y + DECK + 0.6
        elif where == "CMP":
            at = (904.3, 612.6)                    # by the compactor's ram unit
        elif where == "GHUT" and "first-aid" in what:
            z = Y + 1.2
        pid = next(c for w, c in contain if w in what)
        front = fronts.get(where)
        if where == "BAYS":
            x, y = at
            front = (0, -1) if y > 640 else ((1, 0) if x < 840 else ((-1, 0) if x > 880 else (0, 1)))
        cid = f"cp_{pid}_{k:02d}"
        prop(pid, at[0], at[1], z, front=front, lootable=True, name=cid)
        spots.append(dict(id=f"cp_loot_{k:02d}", position=[round(float(at[0]), 2), round(float(at[1]), 2),
                                                            round(float(z), 2)],
                          loot_table=tables[tier], tier=tier, container_id=cid, locked=False, note=what))
    return spots, list(LOOT_PROPS)


def dressing():
    return list(PROPS)


# ------------------------------------------------------------------ entry point
def build(module):
    global g, Y
    g = module
    K.g = module
    PL.g = module
    Y = float(g.T.z(857.0, 634.0))
    rng = np.random.default_rng(83)
    ground(rng)
    deck(rng)
    stair()
    ewaste_shed(rng)
    compactor(rng)
    skip_lorry((866.0, 671.0), math.pi, rng)
    fence(rng)
    dress(rng)
    g.REPORT["container_park_pad_z"] = round(Y, 3)
