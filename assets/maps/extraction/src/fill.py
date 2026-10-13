"""The extraction fill (art/briefs/extraction_fill/PLAN.md; the user's answers in art/DIRECTION_LOG.md item 26) as
procedural architecture and catalog dressing, for build_map_data.py.

build(g) is called with the build_map_data module after the other sites and emits through its shape emitters, the
plant's primitives (plant.wall, plant.pitched_roof, plant.sandbags, ...) and the art kit (plant_kit.py). The ditches,
hedge-banks, yards and the pond are layout additions (fill_layout.py: the terrain and the hedgerow system build
them); the orchards and the pollard willows are vegetation (trees()).

Round 1 (fill_layout.ROUND = 1):
- zone 1, Bridgehead East: an abandoned evacuation checkpoint on the Old Road east of the Road Bridge (a barrier
  chicane, a queue of four abandoned vehicles, the checkpoint hut, a triage shelter, sandbags, a light tower) south of
  the container deck's scoped lane to the bridge, and an apiary orchard north of it (24 apple trees, the beehives
  moved in, a post-and-rail fence with a field gate);
- zone 2, Pylon Field: Line Farm, a small abandoned dairy yard: the field barn as a burnt steel portal frame with half
  its roof (a jetpack perch at 5-7 m), a three-bay silage clamp (2.4 m walls, open both ends), two feed silos, a muck
  heap, the yard's machinery, tyres and drums, a pickup;
- zone 3, South Fields: Dike Farm: a long brick farmhouse (ground floor enterable: kitchen, living room, a store;
  upstairs closed), a timber barn, a walled yard with a muck pad, a feed silo, an old pickup, a pond with willows, a
  12-tree orchard; the pollard-willow ditch and a hedge-bank;
- the mid-field cover pass M1-M13 (fill_layout: the hedges and ditches; here: bales, wrecks, a tractor, sandbags, a
  field gate, the pollard willows of M2).

Round 2:
- zone 4, Embankment Field: a squatters' camp in the lee of the highway embankment (the cattle shelter tarped into a
  longhouse in a cut through the field hedge, tents, a lean-to, barricades, fire barrels, string lights, a car on blocks, a caravan, two tarped
  stashes, the scrap watchtower: a 3.5 m platform);
- zone 5, West Fields: a market garden on the field lane (four polytunnels of torn film south of it: they hide, they
  do not stop bullets; the field barn as the packing shed, raised beds, tanks, a glasshouse, a caravan, a pickup);
- zone 6, SE Strip: Line Junction, a fenced switching station under the power line (transformers, a gantry, a kiosk
  with an L2 cabinet) and a broken sandbag line along the dike path with a stalled lorry;
- zone 7, Riverside Woods: a logging camp in a new clearing on the Forest Track (a forester's cabin, log stacks, a
  site cabin, a fuel tank, a workbench, a pickup; no high seat: the camp's watchtower is the one new perch);
- zone 8, the chapel crossroads (where the estate's West Gate footpath meets the Old Road): a lay-by and bus stop with
  a zebra crossing to the footpath, a farm-gate stall, signs, two stalled cars; and the bus stop by the estate link
  (the layout's greybox shelter as a catalog one, on its own lay-by).

Loot stays L1-L2 (tables fill_* in game/assets/data/loot.ron). Prop and loot ids start with "fill_". A prop the
catalog does not have yet would stand in with a TODO_PROP note (prop(..., todo=...)); the farm batch (beehives,
wrapped silage, the tractor and its bale trailer, the caravan) is in, so none does.
"""
import math

import numpy as np

import fill_layout as FL
import plant as PL
import plant_kit as K

g = None
PROPS = []                # catalog dressing (placements instances)
LOOT_PROPS = []           # the loot containers
SPOTS = []                # the loot spots
TREES = []                # (variant, x, y, scale, collide): the orchards and the willows
TODO = {}                 # prop instance id -> the catalog prop it stands in for


# ------------------------------------------------------------------ helpers
def Z(x, y):
    return float(g.T.z(x, y))


def rot(yaw_deg, lx, ly):
    a = math.radians(yaw_deg)
    return lx * math.cos(a) - ly * math.sin(a), lx * math.sin(a) + ly * math.cos(a)


def yaw_of(front):
    """The yaw (degrees) that turns a catalog prop's front (-Y) to `front`."""
    return math.degrees(math.atan2(front[0], -front[1]))


def local(x, y, yaw_deg, lx, ly):
    """A point in a prop's frame (x right, y back) placed at (x, y) turned by yaw_deg, in the map."""
    dx, dy = rot(yaw_deg, lx, ly)
    return x + dx, y + dy


def prop(pid, x, y, z=None, front=None, yaw=None, tilt=None, scale=1.0, lootable=False, name=None, todo=None):
    """A catalog prop: bottom centre at (x, y, z) (z defaults to the ground), its front turned to `front`, or `yaw`
    degrees. `todo`: the prop it stands in for until the catalog has it."""
    if yaw is None:
        yaw = yaw_of(front if front is not None else (0.0, -1.0))
    if z is None:
        z = Z(x, y)
    n = sum(1 for q in PROPS + LOOT_PROPS if q["prop_id"] == pid)
    rec = dict(id=name or f"fill_{pid}_d{n:02d}", prop_id=pid,
               position=[round(float(x), 3), round(float(y), 3), round(float(z), 3)], yaw_deg=round(float(yaw), 1),
               lootable=lootable, locked=False)
    if tilt is not None:
        rec["tilt_deg"] = [float(tilt[0]), float(tilt[1])]
    if scale != 1.0:
        rec["scale"] = float(scale)
    if todo:
        TODO[rec["id"]] = todo
        rec["todo"] = todo
    (LOOT_PROPS if lootable else PROPS).append(rec)
    return rec


def container(pid, x, y, z, yaw, table, tier, note):
    """A lootable catalog container and its loot spot."""
    k = len(SPOTS)
    cid = f"fill_{pid}_{k:02d}"
    prop(pid, x, y, z, yaw=yaw, lootable=True, name=cid)
    SPOTS.append(dict(id=f"fill_loot_{k:02d}", position=[round(float(x), 2), round(float(y), 2), round(float(z), 2)],
                      loot_table=table, tier=tier, container_id=cid, locked=False, note=note))


def tree(vid, x, y, scale=1.0, collide=1):
    TREES.append((vid, float(x), float(y), float(scale), int(collide)))


def flat(mat, poly, z):
    """A flat ground quad (a yard surface) at height z over a convex polygon."""
    rep_ = g.mat_uv_scale(mat)
    V = np.array([(x, y, z) for x, y in poly])
    g.B.add(mat, V, [tuple(range(len(poly)))], np.array([(x / rep_, y / rep_) for x, y in poly]),
            normals=np.tile([0, 0, 1.0], (len(poly), 1)))


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def lane(mat, a, b, w, lift=0.04):
    """A ground strip (a track, a lane) from a to b, w wide, following the terrain in 1.5 m steps."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    n = np.array([-d[1], d[0]]) * w / 2
    m = max(1, int(math.ceil(L / 1.5)))
    rep_ = g.mat_uv_scale(mat)
    for k in range(m):
        p0, p1 = a + d * L * k / m, a + d * L * (k + 1) / m
        Q = [p0 - n, p1 - n, p1 + n, p0 + n]
        V = np.array([(q[0], q[1], Z(*q) + lift) for q in Q])
        g.B.add(mat, V, [(0, 1, 2, 3)], np.array([(q[0] / rep_, q[1] / rep_) for q in Q]),
                normals=np.tile([0, 0, 1.0], (4, 1)))


def sandbag_line(a, b, h, rng, name, z=None):
    """A sandbag wall along a-b (pieces of about 1.7 m, each on the ground under it, or at z)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    out = np.array([d[1], -d[0]])
    n = max(1, int(math.ceil(L / 1.7)))
    for k in range(n):
        c = a + d * (L * (k + 0.5) / n)
        Fr = PL.Frame(c, d, out, Z(*c) - 0.05 if z is None else z)
        PL.sandbags(Fr, L / n, 0.75, h, f"{name}_{k}", rng)


def rail_fence(P, gaps=(), h=1.1, name="fill_fence"):
    """A post-and-rail fence along the polyline P: posts every ~2.4 m, two rails, a player clip per span (a mantle
    clears it, bullets pass). `gaps`: (s0, s1) along the whole line left open."""
    P = np.asarray(P, float)
    s0 = 0.0
    for a, b in zip(P[:-1], P[1:]):
        L = float(np.linalg.norm(b - a))
        d = (b - a) / L
        n = max(1, int(math.ceil(L / 2.4)))
        for k in range(n):
            sa, sb = s0 + L * k / n, s0 + L * (k + 1) / n
            if any(g0 < (sa + sb) / 2 < g1 for g0, g1 in gaps):
                continue
            pa, pb = a + d * (L * k / n), a + d * (L * (k + 1) / n)
            for p in (pa, pb):
                g.emit_box("PBoard", (p[0], p[1], Z(*p) - 0.4), (0.13, 0.13, h + 0.45), math.atan2(d[1], d[0]),
                           collide=False)
            za, zb = Z(*pa), Z(*pb)
            for zz in (0.5, 0.98):
                g.beam("PBoard", (pa[0], pa[1], za + zz), (pb[0], pb[1], zb + zz), 0.07, 0.12, collide=False)
            g.beam("PBoard", (pa[0], pa[1], min(za, zb) - 0.2), (pb[0], pb[1], min(za, zb) - 0.2), 0.12,
                   h + 0.2 + abs(za - zb), name=name, kind="player_clip", visual=False)
        s0 += L


def field_gate(hinge, length, yaw_closed, open_deg, name="fill_gate"):
    """A galvanised five-bar field gate hung on a timber post at `hinge`, `length` long, swung `open_deg` from its
    closed line (yaw_closed, degrees); a latch post at the closed end. The leaf is a player clip (mantle it)."""
    hx, hy = hinge
    zc = Z(hx, hy)
    a = math.radians(yaw_closed)
    latch = (hx + math.cos(a) * (length + 0.15), hy + math.sin(a) * (length + 0.15))
    for p in (hinge, latch):
        g.emit_box("PBoard", (p[0], p[1], Z(*p) - 0.5), (0.2, 0.2, 1.75), a, name=f"{name}_post")
    b = a + math.radians(open_deg)
    d = np.array([math.cos(b), math.sin(b)])
    p0 = np.array([hx, hy]) + d * 0.15
    p1 = p0 + d * length
    for zz in (0.25, 0.45, 0.65, 0.85, 1.07):
        K.tube("PGalv", [(p0[0], p0[1], zc + zz), (p1[0], p1[1], zc + zz)], 0.022, 6)
    for t in (0.0, 0.5, 1.0):
        q = p0 + d * length * t
        K.tube("PGalv", [(q[0], q[1], zc + 0.2), (q[0], q[1], zc + 1.1)], 0.025, 6)
    K.tube("PGalv", [(p0[0], p0[1], zc + 0.25), (p1[0], p1[1], zc + 1.07)], 0.02, 6)        # the brace
    g.beam("PGalv", (p0[0], p0[1], zc + 0.15), (p1[0], p1[1], zc + 0.15), 0.08, 1.0, name=name,
           kind="player_clip", visual=False)


def gable_house(name, x0, y0, x1, y1, z0, z_eave, z_ridge, wall_mat, roof_mat, t, openings, rng, dress=None,
                over=0.4, verge=0.3, gable_mat=None, inner=None):
    """A rectangular house with its ridge along x: four walls with openings (plant.wall: per wall a list of
    (s0, s1, zb, zt), keys south / east / north / west), brick gables, a two-slope roof (walkable hulls, eaves and
    verges visual). `inner`: a material for a thin interior skin on the walls below z_eave."""
    walls = PL.loop_walls(x0, y0, x1, y1)
    for side, (a, b) in walls.items():
        PL.wall(f"{name}_{side}", a, b, z0, z_eave, t, wall_mat, openings=openings.get(side, ()), glass="Glass",
                rng=rng, dress=dress)
        if inner:
            a_, b_ = np.asarray(a, float), np.asarray(b, float)
            d = (b_ - a_) / np.linalg.norm(b_ - a_)
            n_in = np.array([-d[1], d[0]])
            off = n_in * (t / 2 + 0.012)
            PL.wall(f"{name}_{side}_in", a_ + off + d * (t / 2), b_ + off - d * (t / 2), z0, inner[1], 0.02, inner[0],
                    openings=[(o[0] - t / 2, o[1] - t / 2, o[2], o[3]) for o in openings.get(side, ())],
                    kind="player_clip")
    ym = (y0 + y1) / 2
    gm = gable_mat or wall_mat
    for x, nm in ((x0, "w"), (x1, "e")):
        pts = []
        for xx in (x - t / 2, x + t / 2):
            pts += [(xx, y0 - t / 2, z_eave), (xx, y1 + t / 2, z_eave), (xx, ym, z_ridge + 0.05)]
        g.emit_hull(gm, pts, name=f"{name}_gable_{nm}")
    th = 0.18
    for ya, yb in ((y0 - t / 2, ym), (y1 + t / 2, ym)):
        za, zb = z_eave + 0.02, z_ridge
        pts = [(x, y, z) for x in (x0 - t / 2, x1 + t / 2) for y, z in ((ya, za), (yb, zb))]
        g.emit_hull(roof_mat, pts + [(x, y, z + th) for x, y, z in pts], name=f"{name}_roof", visual=False)
        # the visual slope with its eaves and verges
        ye = ya + (ya - yb) / abs(ya - yb) * over
        ze = za - (zb - za) / abs(yb - ya) * over
        P = np.array([(x0 - t / 2 - verge, ye, ze + th), (x1 + t / 2 + verge, ye, ze + th),
                      (x1 + t / 2 + verge, yb, zb + th), (x0 - t / 2 - verge, yb, zb + th)])
        nrm = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
        if nrm[2] < 0:
            P = P[[1, 0, 3, 2]]
            nrm = -nrm
        rep_ = g.mat_uv_scale(roof_mat)
        slope = math.hypot(1.0, (zb - za) / abs(yb - ya))
        g.B.add(roof_mat, P, [(0, 1, 2, 3)], np.array([(q[0] / rep_, (q[1] - ym) * slope / rep_) for q in P]),
                normals=np.tile(nrm, (4, 1)))
        Pd = P[[1, 0, 3, 2]] - np.array([0, 0, th])
        g.B.add("PBoard", Pd, [(0, 1, 2, 3)], np.array([(q[0] / 1.2, q[1] / 1.2) for q in Pd]),
                normals=np.tile(-nrm, (4, 1)))
    K.tube("PRoof", [(x0 - t / 2 - verge, ym, z_ridge + th + 0.03), (x1 + t / 2 + verge, ym, z_ridge + th + 0.03)],
           0.13, 6)


# ------------------------------------------------------------------ zone 1: Bridgehead East
def road_y(x):
    road = next(r for r in g.L["roads"] if r["id"] == "OLD_ROAD")
    P = np.asarray(road["line"], float)
    return float(np.interp(x, P[:, 0], P[:, 1]))


def l2_y(x):
    """The container deck's scoped lane to the Road Bridge (kept open): its line at x."""
    return 569.0 + (x - 675.0) * (89.0 / 141.0)


def orchard_points():
    pts = []
    for i in range(7):
        for j in range(6):
            x, y = 706.0 + 9 * i, 600.0 + 9 * j
            ditch = 640.0 + (x - 700.0) * (100.0 / 180.0)
            if l2_y(x) + 10 < y < ditch - 5:
                pts.append((x, y))
    return pts


def bridgehead(rng):
    """The checkpoint on the Old Road 10-90 m east of the Road Bridge, and the apiary orchard north of the lane."""
    # the barrier chicane: concrete across the south lane, water barriers across the north lane, concrete again
    for x, (ya, yb), pid in ((707.0, (-4.1, -0.1), "concrete_barrier"), (716.0, (0.2, 4.2), "water_barrier"),
                             (744.0, (-4.2, -0.2), "concrete_barrier")):
        yc = road_y(x)
        for k, y in enumerate(np.arange(ya + 1.0, yb, 2.05)):
            prop(pid, x + rng.normal(0, 0.12), yc + y, yaw=90.0 + rng.normal(0, 4.0))
    for x, y in ((704.0, 559.0), (741.5, 558.6), (747.0, 571.0)):
        prop("concrete_barrier", x, y, yaw=rng.uniform(-20, 20))
    # the queue for the bridge, abandoned (boots and gloveboxes: L1-L2)
    q = [("pickup_truck", 727.0, -2.4, 3.0), ("panel_van_cream", 736.5, 2.6, -2.0), ("burnt_car", 752.0, -2.2, 8.0),
         ("car_boot_open", 764.0, 2.4, -6.0)]
    for pid, x, dy, turn in q:
        fr = (math.cos(math.radians(180.0 + turn)), math.sin(math.radians(180.0 + turn)))
        y = road_y(x) + dy
        r = prop(pid, x, y, front=fr)
        yaw = r["yaw_deg"]
        z = Z(x, y)
        if pid == "pickup_truck":
            bx, by = local(x, y, yaw, 0.1, 1.55)
            container("duffel_bag", bx, by, z + 0.71, yaw + 90, "fill_vehicle", "L1", "pickup bed at the checkpoint")
        elif pid == "panel_van_cream":
            bx, by = local(x, y, yaw, 0.3, 3.05)
            container("gang_box", bx, by, z, yaw + 180, "fill_tools", "L1", "behind the van in the queue")
        elif pid == "car_boot_open":
            bx, by = local(x, y, yaw, 0.0, 1.3)
            container("backpack", bx, by, z + 1.13, yaw + 180, "fill_vehicle", "L2", "in the open boot")
    prop("car_door_loose", 755.0, 565.0, yaw=rng.uniform(0, 360))
    prop("broken_glass_scatter", 751.0, 563.5, yaw=rng.uniform(0, 360))
    # the checkpoint hut by the road's north edge, its boom raised, and the gang box inside
    hx, hy = 700.6, road_y(700.6) + 10.6
    prop("guard_hut", hx, hy, front=(0.0, -1.0))
    container("gang_box", *local(hx, hy, 0.0, -0.45, 0.4), Z(hx, hy) + 0.15, 90.0, "fill_tools", "L2",
              "inside the checkpoint hut")
    prop("boom_barrier", 697.4, road_y(697.4) + 5.6, front=(-1.0, 0.0))
    for k, (x, y) in enumerate(((702.0, 557.4), (709.5, 558.0), (713.0, 569.6), (719.0, 570.2), (735.0, 557.8),
                                (748.5, 571.6), (771.0, 557.2), (777.0, 571.4))):
        prop("traffic_cone", x, y, yaw=rng.uniform(0, 360))
    prop("road_sign_triangle", 704.5, road_y(704.5) - 6.8, front=(1.0, 0.0))
    # sandbags: by the hut, and a short wall south of the road
    sandbag_line((695.5, road_y(695.5) + 7.0), (695.5, road_y(695.5) + 15.0), 1.05, rng, "fill_cp_sandbags_w")
    sandbag_line((770.0, 555.0), (782.0, 554.6), 1.0, rng, "fill_cp_sandbags_s")
    container("ammo_box", 776.0, 556.2, Z(776.0, 556.2), 180.0, "fill_common", "L1", "behind the south sandbags")
    # the light tower and its generator on the south verge
    prop("light_tower", 712.5, road_y(712.5) - 8.6, front=(0.15, 1.0))
    prop("site_generator", 716.5, road_y(716.5) - 9.0, front=(0.0, 1.0))
    # the triage shelter north of the road, east of the queue
    tx, ty = 758.0, road_y(758.0) + 14.6
    prop("tarp_lean_to", tx, ty, front=(0.0, -1.0))
    prop("crate_table", tx - 3.2, ty + 0.4, front=(0.0, -1.0))
    container("first_aid_cabinet", tx - 3.2, ty + 0.4, Z(tx - 3.2, ty + 0.4) + 0.7, 0.0, "fill_medical", "L2",
              "on the triage shelter's table")
    prop("mattress_dirty", tx + 0.2, ty - 0.9, yaw=4.0)
    prop("sleeping_bag_pile", tx + 2.6, ty - 2.0, yaw=60.0)
    prop("cool_box", tx - 1.6, ty - 1.4, yaw=20.0)
    prop("water_barrier", tx + 3.4, ty + 1.2, yaw=90.0)
    # ground: tyre marks, oil and glass on the road
    zr = lambda x, y: Z(x, y) + 0.03                                  # noqa: E731
    K.track_decal("tyres", [(692.0, 566.5), (720.0, 566.0), (760.0, 565.0)], 3.0, zr)
    for c in ((728.0, 561.0), (753.0, 562.0), (705.0, 565.0)):
        K.ground_decal(["oil", "patch", "litter"][int(rng.integers(0, 3))], c, Z(*c) + 0.035, 2.4, 2.0,
                       rng.uniform(0, 3))
    # the apiary orchard north of the lane: apple trees on a 9 m grid, the hives between them
    for x, y in orchard_points():
        tree("apple", x + rng.normal(0, 0.4), y + rng.normal(0, 0.4), rng.uniform(0.85, 1.05))
    for x, y in ((737.5, 631.5), (737.5, 640.5)):                   # two stands of four, between the tree rows
        prop("beehive_row", x, y, front=(0.05, -1.0))
    for x, y in ((728.5, 640.5), (746.5, 649.0), (746.5, 631.5), (719.5, 631.5)):
        prop("beehive", x + rng.normal(0, 0.2), y + rng.normal(0, 0.2), yaw=rng.normal(0, 8))
    prop("crate_table", 722.0, 627.5, front=(1.0, -0.4))
    container("cool_box", 722.0, 627.5, Z(722.0, 627.5) + 0.7, 30.0, "fill_common", "L1", "the beekeeper's table")
    # its post-and-rail fence along the lane's north side, with a field gate standing open
    a, b = (701.0, l2_y(701.0) + 7.0), (770.0, l2_y(770.0) + 7.0)
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    rail_fence([a, b], gaps=[(24.0, 28.2)], name="fill_orchard_fence")
    d = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
    field_gate((a[0] + d[0] * 24.05, a[1] + d[1] * 24.05), 3.8, math.degrees(math.atan2(d[1], d[0])), 70.0,
               name="fill_orchard_gate")
    K.weeds_patch(733.0, 624.0, 6.0, 26, rng, lambda x, y: Z(x, y) + 0.01, h=(0.3, 0.7))


# ------------------------------------------------------------------ zone 2: Line Farm
def line_farm(rng):
    x0, y0, x1, y1 = 1008.0, 406.0, 1034.0, 424.0
    Y = Z(1036.0, 426.0)
    xm = (x0 + x1) / 2
    ze, zr = Y + 5.0, Y + 7.0
    # the yard: a concrete apron round the barn and the clamp, mud where the beasts stood
    flat("PYard", rect(1003.0, 401.5, 1073.0, 433.5), Y + 0.02)
    for _ in range(12):
        c = (rng.uniform(1004, 1072), rng.uniform(402, 433))
        K.ground_decal(["crack", "patch", "oil", "crack"][int(rng.integers(0, 4))], c, Y + 0.035, rng.uniform(1.5, 3.2),
                       rng.uniform(1.5, 3.2), rng.uniform(0, 3.1))
    for c in ((1038.0, 434.0), (1046.0, 433.0), (1020.0, 436.0)):
        K.ground_decal("puddle", c, Y + 0.04, rng.uniform(2.0, 3.5), rng.uniform(1.6, 2.6), rng.uniform(0, 3),
                       mat="PPuddle")
    # the burnt barn: a steel portal frame, frames every 6 m along y, columns on x0 and x1
    frames = [406.0, 412.0, 418.0, 424.0]
    for y in frames:
        for x in (x0, x1):
            g.emit_box("FBurnt", (x, y, Y - 0.2), (0.32, 0.3, ze - Y + 0.2), name="fill_lf_column")
        for xa, xb in ((x0, xm), (x1, xm)):
            za_, zb_ = ze - 0.45, zr - 0.45
            g.beam("FBurnt", (xa, y, za_), (xb, y, zb_), 0.22, 0.45, name="fill_lf_rafter")
    # purlins on the bare south half; the north half keeps its sheets (the perch)
    for k in range(7):
        t = k / 6.0
        for xa in (x0 + (xm - x0) * t, x1 - (x1 - xm) * t):
            if 0 < k < 6 and rng.random() < 0.3:
                continue                               # a few purlins fell in the fire
            z = ze + (zr - ze) * t
            g.beam("FBurnt", (xa, y0, z), (xa, 415.0, z), 0.12, 0.16, collide=False)
    PL.pitched_roof("fill_lf_roof", x0, 415.0, x1, y1, ze, zr - ze, over=0.35, verge=0.2)
    # a few sheets still hanging on the south half
    for k in range(5):
        xa = rng.uniform(x0 + 1, x1 - 3)
        ya = rng.uniform(y0 + 1, 413.0)
        tz = ze + (zr - ze) * (1.0 - abs(xa + 1.0 - xm) / (xm - x0))
        P = np.array([(xa, ya, tz), (xa + 2.0, ya, tz - 0.2), (xa + 2.0, ya + 1.0, tz - 1.4), (xa, ya + 1.0, tz - 1.2)])
        n = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
        K.quad("PRoofSheet", P, [(0, 0), (1, 0), (1, 0.5), (0, 0.5)], tuple(n))
        K.quad("FBurnt", P[[1, 0, 3, 2]], [(0, 0), (1, 0), (1, 0.5), (0, 0.5)], tuple(-n))
    # block plinth walls (west, east, the north gable with its doorway), burnt cladding remnants above
    PL.wall("fill_lf_wall_w", (x0, y1), (x0, y0), Y - 0.2, Y + 1.5, 0.25, "PConcrete")
    PL.wall("fill_lf_wall_e", (x1, y0), (x1, y1), Y - 0.2, Y + 1.5, 0.25, "PConcrete", openings=[(6.5, 10.5, Y - 0.2,
                                                                                                    Y + 1.5)])
    PL.wall("fill_lf_wall_n", (x1, y1), (x0, y1), Y - 0.2, Y + 1.5, 0.25, "PConcrete",
            openings=[(9.0, 15.0, Y - 0.2, Y + 1.5)])
    for a, b, s in (((x0, 424.0), (x0, 413.0), 0), ((x1, 413.0), (x1, 424.0), 1), ((1028.0, y1), (1016.0, y1), 2)):
        PL.wall(f"fill_lf_clad_{s}", a, b, Y + 1.5, Y + 3.6 + rng.uniform(-0.4, 0.6), 0.04, "FBurnt",
                openings=[(rng.uniform(1, 4), rng.uniform(5, 7), Y + 1.5, Y + 4.5)])
    # inside: charred bales, a workbench, the loot
    for k in range(4):
        c = (rng.uniform(x0 + 2, x0 + 8), rng.uniform(y0 + 2, y1 - 3))
        pts = [(c[0] + dx, c[1] + dy, Y + dz) for dx in (-1.1, 1.1) for dy in (-0.7, 0.7) for dz in (0.0, 0.6)]
        pts += [(c[0], c[1], Y + rng.uniform(0.8, 1.2))]
        g.emit_hull("FBurnt", pts, name="fill_lf_bale")
    prop("workbench", 1030.5, 422.8, front=(0.0, -1.0))
    container("gang_box", 1027.0, 423.2, Y, 0.0, "fill_tools", "L2", "in the burnt barn, by the north wall")
    container("tool_chest", 1032.6, 419.0, Y, 270.0, "fill_tools", "L1", "in the burnt barn, east wall")
    prop("hay_bale_round", 1004.8, 409.0, yaw=0.0)
    prop("hay_bale_round", 1004.6, 411.2, yaw=90.0)
    # wrapped silage by the clamp's north end
    prop("silage_bale_stack", 1063.0, 437.0, front=(0.0, -1.0))
    for c in ((1055.4, 434.8), (1057.0, 436.3)):
        prop("silage_bale_wrapped", c[0], c[1], yaw=rng.uniform(0, 180))
    # the silage clamp: three bays between four 2.4 m walls, open both ends
    cx = [1042.0, 1051.0, 1060.0, 1069.0]
    for k, x in enumerate(cx):
        g.emit_box("PConcrete", (x, 417.0, Y - 0.3), (0.32, 26.0, 2.7), name="fill_lf_clamp_wall")
        g.emit_box("PConcrete", (x, 417.0, Y + 2.4), (0.42, 26.2, 0.1), collide=False)
        K.wall_grime((x + 0.17, 404.0), (x + 0.17, 430.0), (1.0, 0.0), Y, 1.2, cell="grime1")
        K.wall_grime((x - 0.17, 430.0), (x - 0.17, 404.0), (-1.0, 0.0), Y, 1.2, cell="grime1")
    for k, (xa, xb) in enumerate(zip(cx[:-1], cx[1:])):
        if k == 1:
            continue                                   # the middle bay is empty: a straight lane through
        ya, yb = 407.5 + rng.uniform(0, 1.5), 427.5
        top = Y + rng.uniform(1.7, 2.1)
        pts = [(xa + 0.2, ya - 1.6, Y), (xb - 0.2, ya - 1.6, Y), (xa + 0.2, yb, Y), (xb - 0.2, yb, Y),
               (xa + 0.25, ya, top), (xb - 0.25, ya, top), (xa + 0.25, yb - 0.4, top), (xb - 0.25, yb - 0.4, top)]
        g.emit_hull("FSilageSheet", pts, name="fill_lf_silage")
        face = np.array([(xa + 0.25, ya - 1.59, Y + 0.02), (xb - 0.25, ya - 1.59, Y + 0.02),
                         (xb - 0.25, ya - 0.02, top - 0.12), (xa + 0.25, ya - 0.02, top - 0.12)])
        K.quad("FSilage", face, [(0, 0), (1, 0), (1, 1), (0, 1)], (0.0, -0.8, 0.6))
        for j in range(4):
            prop("tyre_stack", xa + 4.5 + rng.uniform(-1.5, 1.5), ya + 3.0 + j * 4.5, top, yaw=rng.uniform(0, 180))
    container("toolbox", 1055.5, 425.0, Y + 0.03, 200.0, "fill_tools", "L1", "in the empty clamp bay")
    # feed silos, the muck heap, the yard's machinery, tyres and drums, the pickup
    prop("feed_silo", 1000.0, 432.0, front=(0.0, -1.0))
    prop("feed_silo", 1006.5, 433.6, front=(0.0, -1.0))
    pts = [(1040.0, 436.0, Y - 0.1), (1052.0, 436.0, Y - 0.1), (1040.0, 443.0, Y - 0.1), (1052.0, 443.0, Y - 0.1),
           (1042.5, 438.0, Y + 1.3), (1049.5, 438.2, Y + 1.5), (1043.0, 441.0, Y + 1.2), (1049.0, 441.2, Y + 1.4)]
    g.emit_hull("PMud", pts, name="fill_lf_muck")
    prop("pickup_truck_slate", 1022.0, 432.0, front=(1.0, 0.25))
    container("duffel_bag", *local(1022.0, 432.0, yaw_of((1.0, 0.25)), 0.1, 1.5), Y + 0.71,
              yaw_of((1.0, 0.25)), "fill_vehicle", "L1", "the farm pickup's bed")
    prop("telehandler", 1018.5, 446.5, front=(0.25, -1.0))
    for c in ((1028.0, 449.0), (1031.0, 446.4), (1025.0, 451.0)):
        prop("tyre_stack", c[0], c[1], yaw=rng.uniform(0, 180))
    prop("drum_cluster", 1015.5, 440.6, yaw=20.0)
    container("oil_drum", 1013.6, 438.4, Y, 0.0, "fill_common", "L1", "a drum in the yard")
    prop("ibc_tank", 1027.0, 441.0, yaw=8.0)
    prop("water_trough", 1036.5, 444.0, yaw=90.0)
    prop("jerry_cans", 1016.2, 437.6, yaw=40.0)
    prop("pallet_empty", 1033.0, 437.0, yaw=12.0)
    K.weeds_along([(1003.0, 401.0), (1073.0, 401.0)], 1.0, rng, lambda x, y: Y + 0.02, h=(0.25, 0.7), p=0.7)
    K.weeds_along([(1003.0, 434.0), (1003.0, 401.0)], 1.0, rng, lambda x, y: Y + 0.02, h=(0.25, 0.7), p=0.7)
    return Y


# ------------------------------------------------------------------ zone 3: Dike Farm
def dike_farm(rng):
    Y = Z(380.0, 90.0)
    za = Y + 0.02
    # the yard: a concrete apron between the house and the barn, the lane in from the field track
    flat("PYard", rect(351.0, 80.5, 386.0, 107.5), za)
    lane("PGravel", (333.0, 95.1), (350.4, 95.2), 3.2)
    for _ in range(10):
        c = (rng.uniform(352, 385), rng.uniform(82, 106))
        K.ground_decal(["crack", "patch", "litter", "oil"][int(rng.integers(0, 4))], c, za + 0.015,
                       rng.uniform(1.4, 2.8), rng.uniform(1.4, 2.8), rng.uniform(0, 3))
    K.ground_decal("puddle", (376.0, 99.0), za + 0.02, 3.0, 2.2, 0.5, mat="PPuddle")

    # the farmhouse: brick, 28 x 10 m, ground floor enterable (kitchen, living room, store), upstairs closed
    x0, y0, x1, y1 = 352.0, 70.0, 380.0, 80.0
    zf, zc, ze, zr = Y + 0.15, Y + 3.0, Y + 5.0, Y + 8.6
    win = lambda s: (s, s + 1.2, zf + 0.9, zf + 2.2)              # noqa: E731
    up = lambda s: (s, s + 1.0, zc + 0.6, zc + 1.6)               # noqa: E731
    ops = dict(
        south=[win(2.0), win(5.4), (10.2, 11.3, zf, zf + 2.15), win(13.6), win(17.0), (22.6, 24.4, zf, zf + 2.3),
               win(25.8), up(3.0), up(12.0), up(21.5)],
        east=[win(4.4)],
        north=[(13.3, 14.4, zf, zf + 2.15), win(4.0), win(9.0), win(19.5), win(24.0), up(6.0), up(19.0)],
        west=[win(4.4), up(4.6)],
    )
    # the closed upstairs: its windows are boarded from outside below
    ground = {k: [o for o in v if o[2] < zc] for k, v in ops.items()}
    upper = {k: [o for o in v if o[2] >= zc] for k, v in ops.items()}
    gable_house("fill_df_house", x0, y0, x1, y1, Y - 0.25, ze, zr, "PBrick", "PRoof", 0.35,
                {k: ground[k] + upper[k] for k in ops}, rng,
                dress=dict(floors=[zf], sill="PConcrete", leaf="PBoard", leaf_p=0.5, boards=0.0),
                inner=("PPlaster", zc))
    for side, (a, b) in PL.loop_walls(x0, y0, x1, y1).items():       # board the closed upstairs from outside
        a_, b_ = np.asarray(a, float), np.asarray(b, float)
        d = (b_ - a_) / np.linalg.norm(b_ - a_)
        n_out = np.array([d[1], -d[0]])
        for s0, s1, zb, zt in upper[side]:
            K.boards(a_, d, n_out, 0.35, s0, s1, zb, zt, rng)
            PL.seg_box("PBoard", a_ + d * s0, a_ + d * s1, zb, zt, 0.04, name="fill_df_boarded", kind="player_clip",
                       visual=False)
    PL.box("PTile", x0 + 0.18, y0 + 0.18, Y - 0.2, x1 - 0.18, y1 - 0.18, zf, name="fill_df_floor")
    PL.box("PCeiling", x0 + 0.18, y0 + 0.18, zc, x1 - 0.18, y1 - 0.18, zc + 0.2, name="fill_df_ceiling")
    # partitions: kitchen | living room | store, each with a doorway
    for x, door_y in ((361.0, 72.4), (372.0, 77.0)):
        PL.wall(f"fill_df_part_{int(x)}", (x, y0 + 0.18), (x, y1 - 0.18), zf, zc, 0.15, "PPlaster",
                openings=[(door_y - y0 - 0.18, door_y - y0 + 0.82, zf, zf + 2.1)])
    # the chimney on the ridge over the kitchen
    g.emit_box("PBrick", (356.5, 75.0, zr - 1.2), (0.9, 0.7, 2.4), name="fill_df_chimney")
    # outside: the house's grime and weeds, a bench by the door
    for side, (a, b) in PL.loop_walls(x0, y0, x1, y1).items():
        a_, b_ = np.asarray(a, float), np.asarray(b, float)
        d = (b_ - a_) / np.linalg.norm(b_ - a_)
        n_out = np.array([d[1], -d[0]])
        K.wall_grime(a_ + n_out * 0.19, b_ + n_out * 0.19, n_out, Y, 0.8, cell="grime0")
        K.weeds_along([a_ + n_out * 0.5, b_ + n_out * 0.5], 0.9, rng, lambda x, y: Y + 0.02, h=(0.2, 0.55), p=0.5)
    prop("garden_bench", 357.5, 68.7, front=(0.0, -1.0))
    # inside: the kitchen (west), the living room, the store (east)
    kz = zf
    for k, pid in enumerate(("kitchen_base", "kitchen_sink", "kitchen_hob", "kitchen_base")):
        prop(pid, 352.75 + 0.0, 72.0 + k * 0.92, kz, front=(1.0, 0.0))
    container("kitchen_drawer", 352.75, 75.7, kz, 90.0, "fill_household", "L1", "the farmhouse kitchen")
    prop("fridge_freezer", 353.0, 78.9, kz, front=(1.0, 0.0))
    prop("dining_table", 357.2, 75.6, kz, yaw=90.0)
    for dx, dy, fr in ((-0.95, 0.0, (1, 0)), (0.95, 0.0, (-1, 0)), (0.0, -0.6, (0, 1))):
        prop("dining_chair", 357.2 + dx, 75.6 + dy, kz, front=fr)
    container("first_aid_cabinet", 360.72, 78.2, kz + 1.4, 270.0, "fill_medical", "L2", "on the kitchen wall")
    prop("sofa", 366.0, 79.1, kz, front=(0.0, -1.0))
    prop("armchair", 369.6, 76.0, kz, front=(-1.0, 0.0))
    prop("coffee_table", 366.0, 77.0, kz, yaw=0.0)
    prop("rug", 366.0, 76.6, kz, yaw=0.0)
    prop("tv_old", 366.0, 70.7, kz, front=(0.0, 1.0))
    container("chest_of_drawers", 368.6, 70.55, kz, 180.0, "fill_household", "L2", "the living room's chest of drawers")
    prop("bookcase", 371.7, 72.8, kz, front=(-1.0, 0.0))
    prop("garage_shelving", 377.6, 79.2, kz, front=(0.0, -1.0))
    container("tool_chest", 379.2, 72.5, kz, 270.0, "fill_tools", "L1", "the farmhouse store")
    prop("wood_crate", 374.0, 71.2, kz, yaw=12.0)
    prop("box_stack", 375.4, 71.0, kz, yaw=-8.0)
    prop("oil_drum", 378.8, 70.9, kz, yaw=0.0)

    # the timber barn: boards on a brick plinth, 26 x 16 m, doors west (the yard) and south
    bx0, by0, bx1, by1 = 386.0, 86.0, 412.0, 102.0
    bze, bzr = Y + 4.6, Y + 8.0
    PL.box("PYard", bx0 + 0.15, by0 + 0.15, Y - 0.2, bx1 - 0.15, by1 - 0.15, Y + 0.06, name="fill_df_barn_floor")
    walls = PL.loop_walls(bx0, by0, bx1, by1)
    bops = dict(west=[(5.5, 10.5, Y - 0.25, Y + 4.0)], south=[(15.0, 19.0, Y - 0.25, Y + 3.8)],
                north=[(6.0, 7.2, Y + 2.0, Y + 2.9), (18.0, 19.2, Y + 2.0, Y + 2.9)], east=[])
    for side, (a, b) in walls.items():
        PL.wall(f"fill_df_barn_plinth_{side}", a, b, Y - 0.25, Y + 0.6, 0.32, "PBrick",
                openings=[o for o in bops[side] if o[2] < Y + 0.6])
        PL.wall(f"fill_df_barn_{side}", a, b, Y + 0.6, bze, 0.16, "PBoard", openings=bops[side])
    ym = (by0 + by1) / 2
    for x, nm in ((bx0, "w"), (bx1, "e")):
        pts = []
        for xx in (x - 0.08, x + 0.08):
            pts += [(xx, by0 - 0.08, bze), (xx, by1 + 0.08, bze), (xx, ym, bzr)]
        g.emit_hull("PBoard", pts, name=f"fill_df_barn_gable_{nm}")
    th = 0.15
    for ya, yb in ((by0 - 0.1, ym), (by1 + 0.1, ym)):
        pts = [(x, y, z) for x in (bx0 - 0.1, bx1 + 0.1) for y, z in ((ya, bze), (yb, bzr))]
        g.emit_hull("PRoofSheet", pts + [(x, y, z + th) for x, y, z in pts], name="fill_df_barn_roof", visual=False)
        ye = ya + (ya - yb) / abs(ya - yb) * 0.4
        zee = bze - (bzr - bze) / abs(yb - ya) * 0.4
        P = np.array([(bx0 - 0.35, ye, zee + th), (bx1 + 0.35, ye, zee + th), (bx1 + 0.35, yb, bzr + th),
                      (bx0 - 0.35, yb, bzr + th)])
        nrm = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
        if nrm[2] < 0:
            P = P[[1, 0, 3, 2]]
            nrm = -nrm
        g.B.add("PRoofSheet", P, [(0, 1, 2, 3)], np.array([((q[1] - ym) / 2.0, q[0] / 2.0) for q in P]),
                normals=np.tile(nrm, (4, 1)))
        g.B.add("PSteel", P[[1, 0, 3, 2]] - np.array([0, 0, th]), [(0, 1, 2, 3)], np.zeros((4, 2)),
                normals=np.tile(-nrm, (4, 1)))
    for x in np.arange(bx0 + 4.0, bx1, 4.5):                     # trusses inside
        g.beam("PBoard", (x, by0, bze - 0.3), (x, by1, bze - 0.3), 0.16, 0.24, collide=False)
        g.beam("PBoard", (x, by0, bze - 0.1), (x, ym, bzr - 0.25), 0.14, 0.2, collide=False)
        g.beam("PBoard", (x, by1, bze - 0.1), (x, ym, bzr - 0.25), 0.14, 0.2, collide=False)
    # its contents
    prop("hay_bale_stack", 405.5, 99.6, Y + 0.06, front=(0.0, -1.0))
    prop("hay_bale_stack", 400.6, 99.6, Y + 0.06, front=(0.0, -1.0))
    prop("hay_bale_round", 409.6, 89.6, Y + 0.06, yaw=30.0)
    prop("workbench", 388.8, 99.2, Y + 0.06, front=(0.0, -1.0))
    container("tool_chest", 391.0, 101.2, Y + 0.06, 0.0, "fill_tools", "L2", "the barn's tool chest")
    container("gang_box", 409.9, 94.5, Y + 0.06, 270.0, "fill_tools", "L1", "the barn's east wall")
    prop("garage_shelving", 393.8, 100.9, Y + 0.06, front=(0.0, -1.0))
    prop("tractor", 397.0, 91.2, Y + 0.06, front=(-1.0, 0.15))
    prop("jerry_cans", 388.2, 88.0, Y + 0.06, yaw=20.0)
    # the yard wall (brick, 1.3 m) on the yard's west and north sides, with gates
    PL.wall("fill_df_yardwall_w", (350.0, 84.0), (350.0, 108.0), Y - 0.25, Y + 1.3, 0.3, "PBrick",
            openings=[(9.6, 13.0, Y - 0.25, Y + 1.3)])
    PL.wall("fill_df_yardwall_n", (350.0, 108.0), (384.0, 108.0), Y - 0.25, Y + 1.3, 0.3, "PBrick",
            openings=[(16.0, 19.5, Y - 0.25, Y + 1.3)])
    g.emit_box("PConcrete", (350.0, 96.0, Y + 1.3), (0.4, 24.2, 0.08), collide=False)
    g.emit_box("PConcrete", (367.0, 108.0, Y + 1.3), (34.2, 0.4, 0.08), collide=False)
    field_gate((350.0, 93.6), 3.2, 90.0, -75.0, name="fill_df_gate_w")
    # the muck pad: a slab with low walls, a dark heap
    PL.box("PConcrete", 362.0, 88.0, Y - 0.1, 372.0, 96.0, Y + 0.12, name="fill_df_muckpad")
    for a, b in (((362.0, 96.0), (372.0, 96.0)), ((362.0, 88.0), (362.0, 96.0)), ((372.0, 88.0), (372.0, 96.0))):
        PL.seg_box("PConcrete", a, b, Y, Y + 0.9, 0.25, name="fill_df_muckwall")
    g.emit_hull("PMud", [(362.6, 88.4, Y + 0.12), (371.4, 88.4, Y + 0.12), (362.6, 95.6, Y + 0.12),
                         (371.4, 95.6, Y + 0.12), (364.5, 91.0, Y + 1.0), (369.0, 91.5, Y + 1.1), (366.0, 94.0, Y + 0.9)],
               name="fill_df_muck")
    # the silo, the old pickup, the yard's things
    prop("feed_silo", 395.0, 78.6, Y, front=(0.0, -1.0))
    prop("pickup_truck_cream", 368.0, 101.5, Y + 0.02, front=(1.0, 0.0))
    container("duffel_bag", *local(368.0, 101.5, 90.0, 0.0, 1.6), Y + 0.73, 90.0, "fill_vehicle", "L1",
              "the old pickup's bed")
    prop("water_trough", 356.5, 102.0, Y, yaw=0.0)
    prop("ibc_tank", 383.0, 105.6, Y, yaw=12.0)
    prop("wheelbarrow", 374.5, 98.0, Y, yaw=-30.0)
    prop("pallet_empty", 381.5, 84.5, Y, yaw=8.0)
    # the orchard east of the barn
    for x in (422.0, 431.0, 440.0):
        for y in (64.0, 73.0, 82.0, 91.0):
            tree("apple", x + rng.normal(0, 0.4), y + rng.normal(0, 0.4), rng.uniform(0.85, 1.05))
    # the pond west of the yard, its willows and reeds
    px, py, pr, _ = FL.POND
    zw = Z(px + pr, py) - 0.35
    K.disc("FPond", px, py, zw, pr * 0.92, n=28)
    for a in np.linspace(0, 2 * math.pi, 26, endpoint=False):
        rr = pr * rng.uniform(0.95, 1.08)
        x, y = px + math.cos(a) * rr, py + math.sin(a) * rr
        K.tuft(x, y, Z(x, y), rng.uniform(0.5, 1.0), ["grass3", "seed", "seed2", "grass4"][int(rng.integers(0, 4))],
               rng.uniform(0, 3))
    for a in (0.6, 2.4, 4.3):
        tree("willow_pollard", px + math.cos(a) * (pr + 2.4), py + math.sin(a) * (pr + 2.4), rng.uniform(0.9, 1.05))
    # the pollard willows along the ditch, alternating sides, every 8 m
    willows_along(FL.DITCHES["F3_WILLOWS"], 8.0, 1.8, rng)
    return Y


def willows_along(P, every, off, rng):
    P = np.asarray(P, float)
    pts, _ = g.resample(P, every)
    n, _ = g.normals2d(pts)
    for k, (q, nn) in enumerate(zip(pts[1:-1], n[1:-1])):
        side = 1.0 if k % 2 == 0 else -1.0
        tree("willow_pollard", q[0] + nn[0] * off * side + rng.normal(0, 0.3), q[1] + nn[1] * off * side +
             rng.normal(0, 0.3), rng.uniform(0.85, 1.1))


# ------------------------------------------------------------------ the mid-field cover pass
def midfield(rng):
    # M3: a row of round-bale stacks on the S1 path
    for x in (79.0, 85.0, 91.5, 98.5):
        prop("hay_bale_stack", x, 726.0 + rng.normal(0, 0.4), yaw=rng.normal(0, 5))
    # M4: a tractor and its bale trailer, parked on the field edge (the trailer's drawbar eye on the hitch: the
    # tractor's back is 2.02 m behind its origin, the eye 4.55 m ahead of the trailer's)
    tx, ty, yaw = 203.0, 724.0, 30.0
    prop("tractor", tx, ty, yaw=yaw)
    prop("bale_trailer", *local(tx, ty, yaw, 0.0, 2.1 + 4.55), yaw=yaw)
    # M8: a stalled maintenance van and its cable drums, on the X4 approach
    vx, vy = 1270.0, 206.0
    prop("panel_van_clay", vx, vy, yaw=40.0)
    prop("cable_drum", 1274.2, 202.4, yaw=40.0)
    prop("cable_drum", 1276.6, 204.6, yaw=130.0)
    for c in ((1266.0, 202.0), (1268.0, 200.6), (1273.0, 209.6)):
        prop("traffic_cone", c[0], c[1], yaw=rng.uniform(0, 360))
    container("toolbox", *local(vx, vy, 40.0, 0.4, 3.0), Z(*local(vx, vy, 40.0, 0.4, 3.0)), 220.0, "fill_tools", "L1",
              "behind the maintenance van")
    # M9: an abandoned removal lorry half on the Old Road's north verge
    fr = (math.cos(math.radians(12.0)), math.sin(math.radians(12.0)))
    lx, ly = 1041.0, 560.2
    r = prop("moving_truck", lx, ly, front=fr)
    for k, (dx, dy) in enumerate(((0.6, 7.6), (-0.7, 7.9), (0.1, 8.6))):
        q = local(lx, ly, r["yaw_deg"], dx, dy)
        prop(["box_medium_open", "suitcase", "box_large"][k], q[0], q[1], yaw=rng.uniform(0, 360))
    q = local(lx, ly, r["yaw_deg"], -1.0, 8.9)
    container("duffel_bag", q[0], q[1], Z(*q), rng.uniform(0, 360), "fill_common", "L1", "behind the removal lorry")
    # M10: a wrecked car and a junk pile on the embankment field
    prop("burnt_car", 953.5, 683.0, yaw=72.0)
    prop("scrap_heap", 958.6, 686.2, yaw=10.0)
    prop("tyre_stack", 950.4, 687.6, yaw=40.0)
    prop("car_door_loose", 957.0, 681.0, yaw=200.0)
    # M11: flood debris and sandbags at the dike foot
    sandbag_line((146.0, 37.6), (160.0, 39.6), 0.85, rng, "fill_m11_sandbags")
    prop("debris_pile", 152.5, 43.0, yaw=15.0)
    prop("timber_pallet", 157.8, 43.4, yaw=40.0, tilt=(0.0, 18.0))
    prop("rubble_cluster", 148.0, 42.6, yaw=70.0)
    # M12: a bale stack on the gas station <-> substation run
    prop("hay_bale_stack", 1163.0, 279.0, yaw=4.0)
    prop("hay_bale_stack", 1169.0, 279.8, yaw=-6.0)
    # M13: the ditch's field gate, at its west end
    field_gate((1176.0, 741.5), 3.6, 90.0, -15.0, name="fill_m13_gate")
    # M2: the pollard willows along the ditch from the plant to the dike
    willows_along(FL.DITCHES["M2"], 8.0, 1.8, rng)


# ------------------------------------------------------------------ round 2 helpers
def line_y(rid, x):
    """A layout road's centre line y at x (a road that runs roughly east-west)."""
    P = np.asarray(next(r for r in g.L["roads"] if r["id"] == rid)["line"], float)
    o = np.argsort(P[:, 0])
    return float(np.interp(x, P[o, 0], P[o, 1]))


def light_sandbags(a, b, h, rng, name, gaps=0.0):
    """A cheap sandbag wall for long runs: bags as boxes in bond, `h` high (3-5 courses), two deep at the foot,
    one player-and-bullet hull per 3 m. `gaps`: the share of 3 m pieces left out (a broken line)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    nrm = np.array([-d[1], d[0]])
    yaw = math.atan2(d[1], d[0])
    courses = max(2, int(round(h / 0.18)))
    n = max(1, int(math.ceil(L / 3.0)))
    for k in range(n):
        if rng.random() < gaps:
            continue
        s0, s1 = L * k / n, L * (k + 1) / n
        c = a + d * (s0 + s1) / 2
        z = Z(*c) - 0.04
        for cc in range(courses):
            rows = (-0.2, 0.2) if cc < courses - 1 else (0.0,)
            off = 0.29 if cc % 2 else 0.0
            s = s0 + off - 0.29
            while s < s1 - 0.1:
                for r in rows:
                    p = a + d * (s + 0.29) + nrm * (r + rng.normal(0, 0.02))
                    g.emit_box("PSandbag", (p[0], p[1], z + cc * 0.18), (0.56, 0.34, 0.17),
                               yaw + rng.normal(0, 0.05), collide=False)
                s += 0.58
        g.emit_box("PSandbag", (c[0], c[1], z), (s1 - s0, 0.7, courses * 0.18), yaw, name=f"{name}_{k}",
                   visual=False)


def tarp_panel(a, b, z0, z1, mat, rng, name, clip=True):
    """A tarp hung between two posts: a slightly sagging, wrinkled sheet (both faces), and a player clip."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b - a
    L = float(np.linalg.norm(d))
    n = np.array([-d[1], d[0]]) / L
    m = max(2, int(L / 0.8))
    for k in range(m):
        t0, t1 = k / m, (k + 1) / m
        w0, w1 = (rng.normal(0, 0.06) for _ in range(2))
        p0, p1 = a + d * t0 + n * w0, a + d * t1 + n * w1
        sag = 0.12 * math.sin(math.pi * (t0 + t1) / 2)
        P = np.array([(p0[0], p0[1], z0 + 0.05), (p1[0], p1[1], z0 + 0.05), (p1[0], p1[1], z1 - sag),
                      (p0[0], p0[1], z1 - sag)])
        K.quad(mat, P, [(t0, 0), (t1, 0), (t1, 1), (t0, 1)], (n[0], n[1], 0.0))
        K.quad(mat, P[[1, 0, 3, 2]], [(t1, 0), (t0, 0), (t0, 1), (t1, 1)], (-n[0], -n[1], 0.0))
    if clip:
        PL.seg_box("FTarpBlue", a, b, z0, z1, 0.06, name=name, kind="player_clip", visual=False)


# ------------------------------------------------------------------ zone 4: the embankment camp
def embankment_camp(rng):
    """Squatters in the lee of the highway embankment: the cattle shelter tarped into a longhouse (it stands in a cut
    through the field hedge, fill_layout.HEDGE_CUTS, the camp's way through it), tents and a
    lean-to, barricades of car doors, sheet metal and pallets, fire barrels, a generator with string lights, a car
    on blocks, a caravan, two tarped stashes (one L2), and the scrap watchtower (its platform at 3.5 m: a low, open
    perch over the field and the container park's east fence)."""
    Y = Z(985.0, 645.0)
    x0, y0, x1, y1 = 968.0, 640.0, 984.0, 648.0
    # the longhouse: timber posts, a mono-pitch sheet roof (3.4 m north, 2.7 m south), tarps on three sides
    for x in np.arange(x0, x1 + 0.1, 4.0):
        for y, h in ((y0, 2.7), (y1, 3.4)):
            g.emit_box("PBoard", (x, y, Y - 0.3), (0.2, 0.2, h + 0.3), name="fill_camp_post")
    rp = [(x0 - 0.4, y0 - 0.5, Y + 2.7), (x1 + 0.4, y0 - 0.5, Y + 2.7), (x0 - 0.4, y1 + 0.5, Y + 3.4),
          (x1 + 0.4, y1 + 0.5, Y + 3.4)]
    g.emit_hull("PRoofSheet", rp + [(x, y, z + 0.12) for x, y, z in rp], name="fill_camp_roof")
    for k, (a, b, mat) in enumerate((((x0, y1), (x1, y1), "FTarpBlue"), ((x0, y0), (x0, y1), "FTarpGreen"),
                                     ((x1, y0), (x1, 643.0), "FTarpBlue"), ((x0, y0), (974.0, y0), "FTarpGreen"))):
        top = Y + (3.3 if a[1] == y1 and b[1] == y1 else 2.6)
        tarp_panel(a, b, Y, top, mat, rng, f"fill_camp_tarp_{k}")
    for pid, x, y, yaw in (("mattress_dirty", 971.0, 646.4, 90.0), ("mattress_dirty", 973.4, 646.6, 88.0),
                           ("sleeping_bag_pile", 976.4, 646.2, 10.0), ("camp_stove", 980.6, 646.8, 0.0),
                           ("cooking_pot_rack", 982.6, 645.0, 30.0), ("crate_table", 978.0, 642.6, 4.0)):
        prop(pid, x, y, Y, yaw=yaw)
    container("cool_box", 978.0, 642.6, Y + 0.7, 15.0, "fill_common", "L1", "on the longhouse's crate table")
    container("loot_stash_tarped", 970.8, 642.0, Y, 80.0, "fill_stash", "L2", "the longhouse's tarped stash")
    # tents, the lean-to, the camp's middle: a fire barrel ring, a wrecked sofa, string lights
    prop("tent_dome", 998.0, 650.0, yaw=20.0)
    prop("tent_dome_collapsed", 1002.0, 638.0, yaw=-10.0)
    prop("tarp_lean_to", 992.0, 626.0, front=(-0.3, 1.0))
    container("duffel_bag", 997.6, 648.6, Z(997.6, 648.6), 40.0, "fill_common", "L1", "in the dome tent's porch")
    for c in ((988.5, 640.0), (994.0, 632.5), (979.5, 655.5)):
        prop("fire_barrel", c[0], c[1])
    prop("camp_sofa_wrecked", 990.2, 637.8, front=(-0.4, 1.0))
    prop("cardboard_shelter", 1004.8, 646.0, yaw=95.0)
    prop("laundry_line_camp", 994.0, 657.0, yaw=12.0)
    prop("generator_camp", 986.0, 650.4, yaw=0.0)
    prop("string_lights", 987.0, 652.5, yaw=-15.0)
    prop("crate_table", 1000.5, 630.0, yaw=30.0)
    container("loot_stash_tarped", 1006.0, 633.0, Z(1006.0, 633.0), 120.0, "fill_stash", "L1", "under the bank")
    # the scrap watchtower at the camp's north edge, looking over the field and the container park
    prop("watchtower_scrap", 985.5, 662.5, front=(-1.0, -0.2))
    # barricades: car doors along the south, a pallet wall to the north, sheet metal and a tyre wall at the gaps
    for k in range(4):
        x = 971.0 + k * 4.2
        prop("barricade_car_doors", x, 621.6 - k * 1.0, yaw=-13.0 + rng.normal(0, 3))
    for k in range(3):
        a = np.array([992.0, 670.0]) + np.array([10.0, -8.0]) * (k + 0.5) / 3
        prop("barricade_pallet_wall", a[0], a[1], yaw=-38.7 + rng.normal(0, 4))
    prop("barricade_sheet_metal", 962.5, 631.0, yaw=80.0)
    prop("barricade_sheet_metal", 1010.5, 655.5, yaw=100.0)
    prop("spikes_tyre_wall", 987.0, 619.0, yaw=-10.0)
    # the car on blocks and the caravan
    prop("car_on_blocks_kit", 1008.0, 626.0, yaw=30.0)
    prop("sedan_car_slate", 1008.0, 626.0, Z(1008.0, 626.0) + 0.32, yaw=30.0)
    prop("car_wheel_loose", 1004.6, 623.4, yaw=40.0)
    prop("caravan", 961.0, 641.0, front=(0.1, -1.0))
    K.weeds_patch(985.0, 645.0, 22.0, 60, rng, lambda x, y: Z(x, y) + 0.01, h=(0.3, 0.9))
    for _ in range(6):
        c = (rng.uniform(970, 1005), rng.uniform(625, 665))
        K.ground_decal(["litter", "soot0", "oil"][int(rng.integers(0, 3))], c, Z(*c) + 0.04, rng.uniform(1.5, 3.0),
                       rng.uniform(1.5, 3.0), rng.uniform(0, 3))
    return Y


# ------------------------------------------------------------------ zone 5: the market garden
def polytunnel(name, x0, x1, yc, w, h, rng, Y, ends=(True, True)):
    """A polytunnel along x: galvanised hoops every 2 m (a half-ellipse w wide, h high), a ridge and two side
    purlins, torn film (FFilm, alpha) over the hoops and on the ends round a door. The film's lower sides are a player
    clip (bullets and sight pass through it; the ends are open)."""
    hw = w / 2
    m = 10                                                   # facets across the arch

    def arch(t):                                             # t 0..1 from the south foot to the north foot
        a = math.pi * (1 - t)
        return yc + hw * math.cos(a), h * math.sin(a)

    xs = np.arange(x0, x1 + 0.01, 2.0)
    for x in xs:
        K.tube("PGalv", [(x, arch(t)[0], Y + arch(t)[1]) for t in np.linspace(0, 1, 17)], 0.025, 6)
    for t in (0.5, 0.2, 0.8):
        yy, zz = arch(t)
        K.tube("PGalv", [(x0, yy, Y + zz), (x1, yy, Y + zz)], 0.02, 6)
    # the film over the hoops, in 4 m panels (a panel or two blown off)
    for xa in np.arange(x0, x1 - 0.01, 4.0):
        xb = min(x1, xa + 4.0)
        if rng.random() < 0.12:
            continue
        u0 = rng.uniform(0, 1)
        for i in range(m):
            ya, za = arch(i / m)
            yb, zb = arch((i + 1) / m)
            P = np.array([(xa, ya, Y + za), (xb, ya, Y + za), (xb, yb, Y + zb), (xa, yb, Y + zb)])
            nn = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
            if nn[2] < -0.01 or (abs(nn[2]) < 0.01 and (nn[1] * ((ya + yb) / 2 - yc)) < 0):
                P = P[[1, 0, 3, 2]]
                nn = -nn
            s0, s1 = i / m * (math.pi * hw), (i + 1) / m * (math.pi * hw)
            K.quad("FFilm", P, [(u0 + (xa - x0) / 4.0, s0 / 4.0), (u0 + (xb - x0) / 4.0, s0 / 4.0),
                                (u0 + (xb - x0) / 4.0, s1 / 4.0), (u0 + (xa - x0) / 4.0, s1 / 4.0)], tuple(nn))
    # the lower sides are a player clip; bullets pass
    for side in (-1, 1):
        g.emit_box("FFilm", ((x0 + x1) / 2, yc + side * (hw - 0.15), Y - 0.1), (x1 - x0, 0.3, 1.9), name=name,
                   kind="player_clip", visual=False)
        for x, has in ((x0, ends[0]), (x1, ends[1])):          # the end walls beside the door
            if has:
                g.emit_box("FFilm", (x, yc + side * (hw + 0.8) / 2, Y - 0.1), (0.2, hw - 0.8, 1.9), name=name,
                           kind="player_clip", visual=False)
    # the ends: film round a 1.6 m door (a half-moon over it, two side pieces)
    for x, has in ((x0, ends[0]), (x1, ends[1])):
        if not has:
            continue
        for i in range(m):
            ya, za = arch(i / m)
            yb, zb = arch((i + 1) / m)
            if min(abs(ya - yc), abs(yb - yc)) < 0.8 and max(za, zb) < 2.1:
                continue                                     # the doorway
            zt = max(za, zb)
            zbase = 2.1 if min(abs(ya - yc), abs(yb - yc)) < 0.8 else 0.0
            P = np.array([(x, ya, Y + zbase), (x, yb, Y + zbase), (x, yb, Y + zb), (x, ya, Y + za)])
            if zt - zbase < 0.05:
                continue
            K.quad("FFilm", P, [(ya / 4.0, zbase / 4.0), (yb / 4.0, zbase / 4.0), (yb / 4.0, zb / 4.0),
                                (ya / 4.0, za / 4.0)], (1.0 if x == x1 else -1.0, 0.0, 0.0))


def market_garden(rng):
    """The West Fields' market garden on the field lane: four polytunnels south of the lane (torn film: they hide,
    they do not stop bullets), the field barn as the packing shed north of it, raised beds and water tanks, a
    glasshouse, a caravan and a pickup. L1 only."""
    Yt = Z(188.0, 641.0)
    Ys = Z(172.0, 696.0)
    for k, yc in enumerate((628.0, 636.5, 645.0, 653.5)):
        polytunnel(f"fill_mg_tunnel_{k}", 170.0, 204.0, yc, 7.0, 3.1, rng, Yt, ends=(True, k != 2))
        for r in (-1.6, 1.6):                               # the crop rows inside, gone to seed
            K.weeds_along([(171.5, yc + r), (202.5, yc + r)], 0.7, rng, lambda x, y: Yt + 0.02, h=(0.3, 0.8), p=0.7,
                          kinds=["grass3", "seed", "seed2", "dry", "dry2", "thistle", "rosette2"])
        for j in range(2):
            prop("raised_bed_sleeper", 176.0 + j * 18.0, yc, Yt, yaw=0.0)
    prop("wheelbarrow", 168.2, 632.5, Yt, yaw=70.0)
    prop("plant_pots", 206.6, 649.0, Yt, yaw=20.0)
    prop("garden_tools", 168.6, 649.6, Yt, yaw=-80.0)
    prop("greenhouse", 214.5, 640.5, front=(-1.0, 0.0))
    # the packing shed (the old field barn) north of the lane: sheet walls on a kerb, a roller opening to the south
    old = PL.Y
    PL.Y = Ys
    PL.shed("fill_mg_shed", 140.0, 690.0, 160.0, 700.0, 4.2, dict(south=[(6.0, 14.0, Ys - 0.3, Ys + 3.6)],
                                                                    east=[(4.0, 5.1, Ys + 0.15, Ys + 2.2)]))
    PL.Y = old
    for pid, x, y, yaw in (("shop_shelf", 141.2, 698.6, 90.0), ("shop_shelf", 141.2, 695.4, 90.0),
                           ("box_stack", 144.0, 698.8, 4.0), ("wood_crate", 145.4, 698.6, -6.0),
                           ("pallet_empty", 153.0, 696.0, 12.0), ("cage_trolley", 156.8, 692.4, 30.0),
                           ("crate_table", 150.0, 698.4, 0.0)):
        prop(pid, x, y, Ys + 0.15, yaw=yaw)
    container("gang_box", 158.4, 698.8, Ys + 0.15, 0.0, "fill_tools", "L1", "the packing shed's gang box")
    container("cool_box", 150.0, 698.4, Ys + 0.85, 10.0, "fill_common", "L1", "on the packing table")
    # raised beds and water tanks north of the lane, the caravan and the pickup
    for j, x in enumerate((166.5, 170.0, 173.5, 177.0)):
        for y in (689.5, 693.5):
            prop("raised_bed_sleeper", x, y, yaw=90.0 + rng.normal(0, 2))
    prop("rain_tank", 182.5, 698.0, yaw=0.0)
    prop("ibc_tank", 186.2, 692.0, yaw=8.0)
    prop("ibc_tank", 187.6, 694.0, yaw=-6.0)
    prop("caravan", 200.0, 697.0, front=(-1.0, 0.15))
    container("backpack", 197.0, 694.6, Z(197.0, 694.6), 300.0, "fill_common", "L1", "by the caravan's door")
    prop("pickup_truck_sage", 178.5, 681.0, front=(1.0, 0.45))
    K.weeds_patch(185.0, 694.0, 10.0, 30, rng, lambda x, y: Z(x, y) + 0.01, h=(0.3, 0.8))
    return Yt


# ------------------------------------------------------------------ zone 6: Line Junction and the dike sandbags
def line_junction(rng):
    """A small fenced switching station under the power line (three transformers, an isolator gantry, a control
    kiosk with an L2 cabinet beside it, a palisade with a gate), and a broken sandbag line along the dike foot where
    someone tried to hold back a flood, with a stalled lorry and pallets of bags."""
    Y = Z(909.0, 111.0)
    x0, y0, x1, y1 = 890.0, 96.0, 928.0, 126.0
    flat("PGravel", rect(x0 + 0.3, y0 + 0.3, x1 - 0.3, y1 - 0.3), Y + 0.03)
    # the palisade: catalog panels round the compound, a 6 m gate gap in the south side
    for (a, b) in (((x0, y0), (905.0, y0)), ((911.0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)),
                   ((x0, y1), (x0, y0))):
        a, b = np.asarray(a), np.asarray(b)
        L = float(np.linalg.norm(b - a))
        n = max(1, int(round(L / 3.0)))
        d = (b - a) / L
        yaw = math.degrees(math.atan2(d[1], d[0]))
        for k in range(n):
            c = a + d * (L * (k + 0.5) / n)
            prop("palisade_fence_panel", c[0], c[1], Y, yaw=yaw)
    for x in (898.0, 906.5, 915.0):
        prop("power_transformer", x, 104.5, Y, front=(0.0, -1.0))
    prop("substation_gantry", 907.0, 115.5, Y, front=(0.0, -1.0))
    prop("isolator_switch", 899.0, 121.0, Y, front=(0.0, -1.0))
    prop("isolator_switch", 912.0, 121.0, Y, front=(0.0, -1.0))
    prop("control_kiosk", 923.5, 120.8, Y, front=(-1.0, 0.0))
    container("control_cabinet", 923.6, 116.8, Y, 0.0, "fill_tools", "L2", "the switching station's cabinet")
    prop("cable_drum", 894.2, 112.0, Y, yaw=90.0)
    prop("oil_drum", 926.0, 99.0, Y, yaw=0.0)
    prop("road_sign_triangle", 903.5, 94.6, front=(0.0, -1.0))
    # the sandbag line along the dike path's south side, broken; the stalled lorry and its bags
    for xa, xb in ((800.0, 840.0), (860.0, 900.0), (925.0, 965.0), (985.0, 1010.0)):
        a = (xa, line_y("FD_DIKE_E", xa) - 4.0)
        b = (xb, line_y("FD_DIKE_E", xb) - 4.0)
        light_sandbags(a, b, 0.8, rng, f"fill_lj_sandbags_{int(xa)}", gaps=0.18)
    lx = 947.0
    ly = line_y("FD_DIKE_E", lx)
    d = np.array([1.0, line_y("FD_DIKE_E", lx + 5.0) - ly]) / 5.0
    d /= np.linalg.norm(d)
    r = prop("moving_truck", lx, ly, front=(d[0], d[1]))
    for k, (dx, dy) in enumerate(((2.4, 7.6), (-0.2, 8.4))):
        q = local(lx, ly, r["yaw_deg"], dx, dy)
        prop("cement_bag_pallet", q[0], q[1], yaw=rng.uniform(0, 90))
    q = local(lx, ly, r["yaw_deg"], 1.6, -3.4)
    container("duffel_bag", q[0], q[1], Z(*q), rng.uniform(0, 360), "fill_common", "L1", "by the lorry's cab")
    q = (918.0, line_y("FD_DIKE_E", 918.0) - 5.0)
    container("ammo_box", q[0], q[1], Z(*q), 0.0, "fill_common", "L1", "behind the sandbags")
    return Y


# ------------------------------------------------------------------ zone 7: the logging camp
def logging_camp(rng):
    """A new clearing on the Forest Track (fill_layout.CLEARINGS) with a logging camp: a forester's cabin, log
    stacks along the track, a site cabin, a bunded fuel tank, a generator, a pickup and a workbench."""
    Y = Z(752.0, 951.0)                                      # (the yard: trodden dirt, fill_layout.WORN)
    prop("foresters_hut", 748.5, 953.5, Y, front=(0.0, -1.0))
    # (the catalog cabin's door leaf leaves 0.6 m: a closed building, so its L2 chest stands by the workbench)
    container("tool_chest", 742.4, 951.5, Y, 90.0, "fill_tools", "L2", "by the forester's workbench")
    prop("site_office", 761.5, 946.0, Y, front=(0.0, -1.0))
    container("filing_cabinet_2", 762.8, 947.0, Y + 0.1, 0.0, "fill_common", "L1", "in the site cabin")
    prop("fuel_tank_bunded", 766.0, 954.5, Y, yaw=90.0)
    prop("generator_site", 742.5, 944.0, Y, yaw=15.0)
    prop("jerry_cans", 744.6, 942.5, Y, yaw=40.0)
    prop("pickup_truck_slate", 734.5, 945.0, front=(0.25, -1.0))
    container("duffel_bag", *local(734.5, 945.0, yaw_of((0.25, -1.0)), 0.1, 1.5), Z(734.5, 945.0) + 0.71,
              yaw_of((0.25, -1.0)), "fill_vehicle", "L1", "the forestry pickup's bed")
    for x in (718.0, 726.0, 760.0):
        y = line_y("FOREST_TRACK", x) + 8.5
        prop("log_stack", x, y, yaw=rng.normal(0, 3))
    prop("log_pile_small", 751.0, 934.5, yaw=10.0)
    prop("woodpile", 753.5, 958.4, Y, yaw=0.0)
    prop("timber_stack", 769.0, 944.0, yaw=95.0)
    prop("log_pile_small", 722.5, 958.5, yaw=25.0)        # (no high seat: the camp watchtower is the only perch)
    prop("workbench", 742.2, 954.0, Y, front=(1.0, 0.0))
    K.weeds_patch(738.0, 942.0, 18.0, 40, rng, lambda x, y: Z(x, y) + 0.01, h=(0.25, 0.7))
    return Y


# ------------------------------------------------------------------ zone 8: the chapel crossroads and the bus stops
def road_strip(rid, x0, x1, o0, o1, mat, lift, taper=4.0):
    """A strip beside a road (offsets o0 at the road's edge to o1, + north of its centre line), its outer edge
    tapering back to o0 over `taper` metres at each end (a lay-by)."""
    xs = np.arange(x0, x1 + 0.01, 1.0)
    rep_ = g.mat_uv_scale(mat)
    for xa, xb in zip(xs[:-1], xs[1:]):
        pts = []
        for x in (xa, xb):
            t = max(0.0, min(1.0, (x - x0) / taper, (x1 - x) / taper))
            yc = line_y(rid, x)
            pts.append((x, yc + o0, yc + o0 + (o1 - o0) * t))
        P = np.array([(pts[0][0], pts[0][1], 0.0), (pts[1][0], pts[1][1], 0.0), (pts[1][0], pts[1][2], 0.0),
                      (pts[0][0], pts[0][2], 0.0)])
        P[:, 2] = [Z(p[0], p[1]) + lift for p in P]
        nn = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
        if nn[2] < 0:
            P = P[[1, 0, 3, 2]]
            nn = -nn
        K.quad(mat, P, [(p[0] / rep_, p[1] / rep_) for p in P], tuple(nn))


def kerb_line(rid, x0, x1, o, name):
    """A kerb along a road at offset o (a low solid: a step, not a wall)."""
    xs = np.arange(x0, x1 + 0.01, 2.0)
    for xa, xb in zip(xs[:-1], xs[1:]):
        a = (xa, line_y(rid, xa) + o)
        b = (xb, line_y(rid, xb) + o)
        za, zb = Z(*a), Z(*b)
        g.beam("Kerb", (a[0], a[1], za - 0.15), (b[0], b[1], zb - 0.15), 0.2, 0.3, name=name)


def chapel_crossroads(rng):
    """The junction where the West Gate footpath (estate V2) meets the Old Road by the chapel and the farm lane: a
    lay-by and bus stop on the south side with a zebra crossing to the footpath, a farm-gate vegetable stall,
    direction signs and two stalled cars (car boots are the loot); and the bus stop by the estate link (the layout's
    greybox shelter as the catalog shelter, with its own lay-by on the north side)."""
    # the south lay-by and its kerb
    road_strip("OLD_ROAD", 212.0, 250.0, -4.4, -7.4, "Asphalt", 0.035)
    kerb_line("OLD_ROAD", 216.0, 246.0, -7.5, "fill_chapel_kerb")
    bx = 233.0
    by = line_y("OLD_ROAD", bx) - 9.3
    prop("shuttle_stop", bx, by, front=(0.0, 1.0))
    prop("litter_bin", bx + 3.2, by + 0.4, yaw=0.0)
    prop("road_sign_round", bx - 3.0, line_y("OLD_ROAD", bx - 3.0) - 8.0, front=(0.0, 1.0))
    # the zebra crossing from the footpath's end to the lay-by
    zx = 249.5
    zc = line_y("OLD_ROAD", zx)
    for k in range(6):
        o = -3.75 + k * 1.5
        y = zc + o
        P = np.array([(zx - 1.25, y - 0.25, 0.0), (zx + 1.25, y - 0.25, 0.0), (zx + 1.25, y + 0.25, 0.0),
                      (zx - 1.25, y + 0.25, 0.0)])
        P[:, 2] = [Z(p[0], p[1]) + 0.045 for p in P]
        K.quad("Marking", P, [(0, 0), (1, 0), (1, 0.25), (0, 0.25)], (0.0, 0.0, 1.0))
    # the farm-gate stall east of the farm lane's mouth, the signs
    sx = 277.0
    sy = line_y("OLD_ROAD", sx) - 9.0
    prop("crate_table", sx, sy, front=(0.0, 1.0))
    prop("crate_table", sx + 2.2, sy - 0.1, front=(0.0, 1.0))
    prop("box_medium_open", sx - 0.4, sy, Z(sx, sy) + 0.7, yaw=10.0)
    prop("box_medium_open", sx + 2.4, sy, Z(sx, sy) + 0.7, yaw=-6.0)
    prop("plant_pots", sx + 4.6, sy + 0.2, yaw=0.0)
    prop("wood_crate", sx - 2.2, sy - 0.6, yaw=8.0)
    prop("road_sign_direction", 271.5, line_y("OLD_ROAD", 271.5) - 6.6, front=(0.0, 1.0))
    prop("road_sign_direction", 254.0, line_y("OLD_ROAD", 254.0) + 7.2, front=(0.0, -1.0))
    # the two stalled cars on the eastbound lane, a boot open
    for pid, x, dy in (("car_boot_open", 299.0, -2.3), ("panel_van_clay", 311.5, -2.1)):
        dyx = line_y("OLD_ROAD", x + 2.0) - line_y("OLD_ROAD", x - 2.0)
        fr = (4.0, dyx)
        y = line_y("OLD_ROAD", x) + dy
        r = prop(pid, x, y, front=fr)
        if pid == "car_boot_open":
            q = local(x, y, r["yaw_deg"], 0.0, 1.3)
            container("backpack", q[0], q[1], Z(x, y) + 1.13, r["yaw_deg"] + 180, "fill_vehicle", "L1",
                      "in the open boot at the crossroads")
        else:
            q = local(x, y, r["yaw_deg"], 0.3, 3.05)
            container("toolbox", q[0], q[1], Z(*q), r["yaw_deg"] + 180, "fill_vehicle", "L1", "behind the van")
    # the bus stop by the estate link: the catalog shelter on a short north lay-by (the old greybox shelter)
    road_strip("OLD_ROAD", 462.0, 486.0, 4.4, 7.4, "Asphalt", 0.035)
    kerb_line("OLD_ROAD", 466.0, 482.0, 7.5, "fill_busstop_kerb")
    ex = 474.0
    prop("shuttle_stop", ex, line_y("OLD_ROAD", ex) + 9.3, front=(0.0, -1.0))
    prop("litter_bin", ex - 3.2, line_y("OLD_ROAD", ex) + 9.0, yaw=0.0)


# ------------------------------------------------------------------ the Showhome estate (V2)
def estate(rng):
    """The map build's share of the Showhome estate's V2 layout (PLAN.md 5.4, DIRECTION_LOG 26): the street trees
    along the West Gate footpath and X2's mixer truck at the public street's west end, by the worksite's west fence,
    facing up the street (the link and the footpaths are layout roads; the homes, their gardens and the street
    dressing are the Showhome v3 session's)."""
    for x, y in FL.ESTATE_TREES:
        tree("birch_b", x + rng.normal(0, 0.3), y + rng.normal(0, 0.3), rng.uniform(0.7, 0.85))
    prop("mixer_truck", 283.0, 684.6, front=(1.0, 0.0), name="fill_x2_mixer_truck")


# ------------------------------------------------------------------ outputs
def trees():
    """The fill's trees: (variant, x, y, scale, collide)."""
    return list(TREES)


def loot():
    return list(SPOTS), list(LOOT_PROPS)


def dressing():
    return list(PROPS)


def build(module):
    global g
    g = module
    K.g = module
    PL.g = module
    PROPS.clear()
    LOOT_PROPS.clear()
    SPOTS.clear()
    TREES.clear()
    TODO.clear()
    bridgehead(np.random.default_rng(101))
    y2 = line_farm(np.random.default_rng(102))
    y3 = dike_farm(np.random.default_rng(103))
    midfield(np.random.default_rng(104))
    estate(np.random.default_rng(105))
    y4 = embankment_camp(np.random.default_rng(106))
    y5 = market_garden(np.random.default_rng(107))
    y6 = line_junction(np.random.default_rng(108))
    y7 = logging_camp(np.random.default_rng(109))
    chapel_crossroads(np.random.default_rng(110))
    g.REPORT["fill"] = dict(round=FL.ROUND, line_farm_yard_z=round(y2, 3), dike_farm_yard_z=round(y3, 3),
                            camp_z=round(y4, 3), market_garden_z=round(y5, 3), junction_z=round(y6, 3),
                            logging_z=round(y7, 3),
                            loot_spots=len(SPOTS), containers=len(LOOT_PROPS), dressing=len(PROPS), trees=len(TREES),
                            stand_ins=sorted(set(TODO.values())))
