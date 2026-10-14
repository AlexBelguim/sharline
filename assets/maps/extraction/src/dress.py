"""Landfall Valley's finish (DIRECTION_LOG 40): the open map between and around the sites dressed to play, for
build_map_data.py. No site or POI is built here, and no loot container is placed (the battle royale's loot is data
of its own).

build(g) is called with the build_map_data module after the sites and the fill. It emits kit geometry through the
module's shape emitters and places catalog props (dressing(): placements.ron instances, ids "dress_*"):

- the highway (highway()): a stalled-traffic queue of catalog vehicles behind a lorry slewed across the northbound
  carriageway (right-hand traffic: the carriageway west of the median runs south), a rubberneck queue on the other
  carriageway, a few abandoned vehicles elsewhere; walk-through gaps across every dense queue; the crash's debris,
  luggage by the coach; the catalog's sign gantries, median barriers and double street lamps in place of the greybox;
  galvanised rails with posts at the deck's edges.

Every number that shapes the dressing is a module constant below (a map-build choice, like the fill's).
"""
import json
import math
import os

import numpy as np

import terrain as TR  # (its constants only: the harvest edge, where the banks keep their riprap)

g = None
PROPS = []
CATALOG = {}
REPORT = {}

# ------------------------------------------------------------------ the highway
LANES = (3.35, 6.85, 10.9)          # lane centres from the median (m); the hard shoulder's centre is at SHOULDER
SHOULDER = 15.1
GAP_DENSE = 1.8                     # the bumper gap of a dense queue (m); a sparse lane's is up to GAP_DENSE + GAP_SPARSE
GAP_SPARSE = 55.0
WALK_EVERY = (36.0, 52.0)           # a walk-through gap across a dense carriageway every this far (m) ...
WALK_WIDTH = 4.6                    # ... this wide
# queue density (1: bumper to bumper) by distance along the line from the crash (m): the northbound carriageway
# behind it (larger s), the southbound one slowing past it
QUEUE_E = ([12.0, 120.0, 210.0, 300.0, 420.0, 600.0], [1.0, 0.92, 0.55, 0.25, 0.08, 0.03])
QUEUE_W = ([-420.0, -230.0, -60.0, 10.0, 60.0, 400.0], [0.05, 0.14, 0.38, 0.34, 0.06, 0.03])
SHOULDER_SHARE = 0.18               # the hard shoulder's share of its carriageway's density
MEDIAN_PIECE = 4.0                  # the catalog median barrier's length
LAMP_EVERY = 64.0                   # double street lamps on the median
CARS = ["sedan_car", "sedan_car_slate", "sedan_car_sage", "sedan_car_graphite", "suv_car", "suv_car_slate",
        "suv_car_red", "suv_car_cream", "suv_car_clay", "city_car", "pickup_truck", "pickup_truck_sage",
        "pickup_truck_slate", "pickup_truck_cream"]
OPEN = ["estate_car_open", "city_car_open", "city_car_open_b", "car_boot_open", "suv_car_open"]
VANS = ["panel_van", "panel_van_sage", "panel_van_clay", "panel_van_cream", "camper_van"]
BIG = ["moving_truck", "semi_truck", "semi_truck", "coach"]


# ------------------------------------------------------------------ helpers
def load_catalog():
    path = os.path.join(g.ROOT, "game", "assets", "props", "catalog.json")
    CATALOG.clear()
    for p in json.load(open(path, encoding="utf-8"))["props"]:
        CATALOG[p["id"]] = p


def have(pid):
    return pid in CATALOG


def size(pid):
    """(width, length, height) of a catalog prop: its x, y (front -Y) and z."""
    return CATALOG[pid]["size_m"]


def yaw_of(front):
    """The yaw (degrees) that turns a catalog prop's front (-Y) to `front`."""
    return math.degrees(math.atan2(front[0], -front[1]))


def prop(pid, x, y, z=None, front=None, yaw=None, tilt=None, scale=1.0, name=None):
    """A catalog prop, bottom centre at (x, y, z) (z defaults to the ground), its front turned to `front` (a design
    direction) or by `yaw` degrees; `tilt` (degrees about its own x then y), as placements.ron has it."""
    if not have(pid):
        raise KeyError(f"dress: {pid} is not in the catalog")
    if yaw is None:
        yaw = yaw_of(front if front is not None else (0.0, -1.0))
    if z is None:
        # on the ground: at the lowest of its footprint's corners and centre (on a slope no corner floats; the
        # high side sinks in a little)
        w, l, _ = size(pid)
        a = math.radians(yaw)
        c, s_ = math.cos(a), math.sin(a)
        pts = [(x, y)] + [(x + dx * c - dy * s_, y + dx * s_ + dy * c)
                          for dx in (-w * 0.45, w * 0.45) for dy in (-l * 0.45, l * 0.45)]
        z = min(float(g.T.z(px, py)) for px, py in pts)
    k = sum(1 for q in PROPS if q["prop_id"] == pid)
    rec = dict(id=name or f"dress_{pid}_{k:03d}", prop_id=pid,
               position=[round(float(x), 3), round(float(y), 3), round(float(z), 3)],
               yaw_deg=round(float(yaw) % 360.0, 1), lootable=False, locked=False)
    if tilt is not None and (abs(tilt[0]) > 0.05 or abs(tilt[1]) > 0.05):
        rec["tilt_deg"] = [round(float(tilt[0]), 2), round(float(tilt[1]), 2)]
    if scale != 1.0:
        rec["scale"] = float(scale)
    PROPS.append(rec)
    return rec


class Footprints:
    """Oriented rectangles already taken (x, y, half width, half length, yaw rad), for overlap tests."""

    def __init__(self):
        self.boxes = []

    @staticmethod
    def _axes(yaw):
        c, s = math.cos(yaw), math.sin(yaw)
        return np.array([c, s]), np.array([-s, c])

    def hits(self, x, y, hw, hl, yaw, margin=0.35):
        a = self._axes(yaw)
        for (bx, by, bw, bl, byaw) in self.boxes:
            if math.hypot(bx - x, by - y) > hw + hl + bw + bl + 2 * margin:
                continue
            b = self._axes(byaw)
            d = np.array([bx - x, by - y])
            sep = False
            for ax in (*a, *b):
                ra = hw * abs(ax @ a[0]) + hl * abs(ax @ a[1])
                rb = bw * abs(ax @ b[0]) + bl * abs(ax @ b[1])
                if abs(d @ ax) > ra + rb + margin:
                    sep = True
                    break
            if not sep:
                return True
        return False

    def add(self, x, y, hw, hl, yaw):
        self.boxes.append((x, y, hw, hl, yaw))


# ------------------------------------------------------------------ the highway
def highway(rng):
    """The highway's traffic, its crash, gantries, median, lamps and rails (the deck and its markings are
    build_map_data.highway()'s)."""
    HW = g.HW
    dh = g.HW_DECK["deck_half"]
    L = g.L["highway"]

    def play(p):
        return 2.0 < p[0] < 1298.0 and 2.0 < p[1] < 1097.0

    def s_at_y(y):
        k = np.where((HW.P[:, 0] > 0) & (HW.P[:, 0] < 1300) & (HW.P[:, 1] > 0) & (HW.P[:, 1] < 1100))[0]
        return float(HW.s[k[np.argmin(np.abs(HW.P[k, 1] - y))]])

    inside = np.where([play(p) for p in HW.P])[0]
    s_lo, s_hi = float(HW.s[inside[0]]), float(HW.s[inside[-1]])
    s_inc = s_at_y(L["lorry_y"])
    gantry_s = [s_at_y(y) for y in L["gantry_y"]]
    o1 = g.DECKS["O1"]
    o1_s = float(HW.query([[(o1["a"][0] + o1["b"][0]) / 2, (o1["a"][1] + o1["b"][1]) / 2]])[1][0])

    def frame(s, off):
        p, n, t = HW.at(s)
        q = p + n * off
        return q, n, t

    def deck_z(q):
        return float(g.hw_deck_z(q[0], q[1])[0])

    taken = Footprints()
    counts = dict(vehicles=0, open=0, big=0, debris=0)

    def place_vehicle(pid, s, off, heading, dyaw_deg=0.0, name=None, check=True):
        """A vehicle centred at (s, off) facing `heading` (+1: along the line's direction, -1: against it), turned
        dyaw_deg more; pitched to the deck's grade. Returns False where it would overlap one already placed."""
        q, n, t = frame(s, off)
        f = t * heading
        a = math.atan2(f[1], f[0]) + math.radians(dyaw_deg)
        fd = np.array([math.cos(a), math.sin(a)])
        w, l, _ = size(pid)
        if check and taken.hits(q[0], q[1], w / 2, l / 2, a):
            return False
        if not play(q):
            return False
        zf, zb = deck_z(q + fd * l * 0.45), deck_z(q - fd * l * 0.45)
        pitch = -math.degrees(math.asin(max(-0.2, min(0.2, (zf - zb) / (0.9 * l)))))
        prop(pid, q[0], q[1], (zf + zb) / 2, front=fd, tilt=(pitch, 0.0), name=name)
        taken.add(q[0], q[1], w / 2, l / 2, a)
        counts["vehicles"] += 1
        counts["open"] += pid in OPEN
        counts["big"] += pid in BIG
        return True

    # --- the crash: a lorry slewed across the northbound carriageway (east of the median: heading against the line)
    heading_e = -1
    lorry = "semi_truck" if have("semi_truck") else "moving_truck"
    _, ll, _ = size(lorry)
    place_vehicle(lorry, s_inc, 7.4, heading_e, dyaw_deg=-34.0, name="dress_hw_crash_lorry", check=False)
    # the cars that ran into it, one burnt out by the median, one against the barrier
    place_vehicle("burnt_car", s_inc + ll * 0.42, 11.8, heading_e, dyaw_deg=21.0, name="dress_hw_crash_car_0")
    place_vehicle("burnt_car", s_inc - ll * 0.30, 3.0, heading_e, dyaw_deg=-63.0, name="dress_hw_crash_car_1")
    place_vehicle("sedan_car_graphite", s_inc + ll * 0.55 + 4.0, 5.2, heading_e, dyaw_deg=-12.0,
                  name="dress_hw_crash_car_2")
    # the crash's debris (no collision of note: small catalog pieces)
    debris = ["car_door_loose", "car_bonnet_loose", "car_wheel_loose", "car_wheel_loose", "broken_glass_scatter",
              "broken_glass_scatter", "broken_glass_scatter", "car_seat_loose", "tyre_stack"]
    for k, pid in enumerate(debris):
        if not have(pid):
            continue
        for _ in range(12):
            s = s_inc + rng.uniform(-ll * 0.9, ll * 0.9)
            off = rng.uniform(1.2, 16.0)
            q, n, t = frame(s, off)
            w, l, _ = size(pid)
            yaw = rng.uniform(0, 2 * math.pi)
            if not taken.hits(q[0], q[1], w / 2, l / 2, yaw, margin=0.1):
                prop(pid, q[0], q[1], deck_z(q), yaw=math.degrees(yaw))
                taken.add(q[0], q[1], w / 2, l / 2, yaw)
                counts["debris"] += 1
                break
    # cones the first responders set out behind the crash, closing the two inner lanes
    if have("traffic_cone"):
        for k in range(9):
            s = s_inc + ll * 0.7 + 14.0 + k * 4.0
            off = 1.9 + k * 1.05
            q, _, _ = frame(s, off)
            prop("traffic_cone", q[0], q[1], deck_z(q), yaw=rng.uniform(0, 360))

    # --- the queues: per carriageway a density along the line (1: bumper to bumper)
    def density_e(s):
        """Northbound (east of the median, heading against the line): queued behind the crash (larger s)."""
        if s > s_inc + 12.0:
            u = s - s_inc
            return float(np.interp(u, QUEUE_E[0], QUEUE_E[1]))
        return QUEUE_E[1][-1] * 0.6

    def density_w(s):
        """Southbound (west of the median, heading along the line): slowed past the crash."""
        return float(np.interp(s - s_inc, QUEUE_W[0], QUEUE_W[1]))

    def walks(dens):
        """The walk-through gaps (s0, s1) across a carriageway where its queue is dense."""
        out = []
        s = s_lo + rng.uniform(*WALK_EVERY)
        while s < s_hi:
            if dens(s) > 0.4:
                out.append((s - WALK_WIDTH / 2, s + WALK_WIDTH / 2))
            s += rng.uniform(*WALK_EVERY)
        return out

    def pick(dens, s):
        r = rng.random()
        near = math.exp(-abs(s - s_inc) / 140.0)
        p_open = 0.1 + 0.22 * near
        if r < p_open:
            return OPEN[int(rng.integers(0, len(OPEN)))]
        r = rng.random()
        if r < 0.07:
            big = [b for b in BIG if have(b)]
            return big[int(rng.integers(0, len(big)))]
        if r < 0.19:
            return VANS[int(rng.integers(0, len(VANS)))]
        return CARS[int(rng.integers(0, len(CARS)))]

    for side, heading, dens in ((1, heading_e, density_e), (-1, -heading_e, density_w)):
        gaps = walks(dens)
        lanes = [(o, 1.0) for o in LANES] + [(SHOULDER, SHOULDER_SHARE)]
        for off, share in lanes:
            s = s_lo + rng.uniform(2.0, 14.0)
            while s < s_hi - 4.0:
                d = dens(s) * share
                if d < 0.02:
                    s += 25.0
                    continue
                pid = pick(d, s)
                if pid in BIG and off == LANES[0]:
                    pid = CARS[int(rng.integers(0, len(CARS)))]          # lorries keep out of the fast lane
                w, l, _ = size(pid)
                c = s + l / 2
                hit = next(((a, b) for a, b in gaps if c - l / 2 - 0.4 < b and c + l / 2 + 0.4 > a), None)
                if hit is not None:
                    s = hit[1] + 0.4
                    continue
                sparse = d < 0.35
                dy = rng.normal(0.0, 1.4 if not sparse else 4.0)
                if rng.random() < (0.07 if not sparse else 0.22):
                    dy += rng.choice([-1, 1]) * rng.uniform(7.0, 16.0 if not sparse else 38.0)
                # inside its carriageway: clear of the median barrier and of the edge rail (at dh - 0.4)
                lat = abs(off + rng.normal(0.0, 0.25 if not sparse else 0.6))
                lat = side * min(max(lat, 0.75 + w / 2), dh - 0.65 - w / 2)
                if place_vehicle(pid, c, lat, heading, dyaw_deg=dy):
                    if pid in ("suv_car", "suv_car_slate", "pickup_truck") and rng.random() < 0.25 and have("caravan"):
                        _, cl, _ = size("caravan")                           # a caravan on tow behind it
                        place_vehicle("caravan", c - heading * (l / 2 + cl / 2 + 0.6), lat, heading,
                                      dyaw_deg=dy * 0.5)
                    gap = GAP_DENSE * rng.uniform(0.6, 1.5) + (1.0 - d) ** 2 * GAP_SPARSE * rng.uniform(0.6, 1.5)
                    s = c + l / 2 + gap
                else:
                    s += 1.5
    # luggage by the coaches and the open cars near the crash: what people dropped as they walked off
    for rec in [r for r in PROPS if r["prop_id"] in ("coach", "estate_car_open", "car_boot_open")]:
        x, y, z = rec["position"]
        if rec["prop_id"] != "coach" and rng.random() < 0.5:
            continue
        for _ in range(int(rng.integers(1, 4))):
            pid = ["suitcase", "suitcase_open", "suitcase_roller", "suitcase_roller_open"][int(rng.integers(0, 4))]
            if not have(pid):
                continue
            a = rng.uniform(0, 2 * math.pi)
            r = rng.uniform(2.6, 4.5)
            q = np.array([x + math.cos(a) * r, y + math.sin(a) * r])
            w, l, _ = size(pid)
            on_deck = abs(float(g.HW.query([q])[2][0])) < dh - 0.6
            if on_deck and not taken.hits(q[0], q[1], w / 2, l / 2, a, margin=0.1):
                prop(pid, q[0], q[1], deck_z(q), yaw=math.degrees(a))
                taken.add(q[0], q[1], w / 2, l / 2, a)
                counts["debris"] += 1

    # --- the gantries (catalog sign gantries over both carriageways; their signs face the oncoming traffic)
    for k, s in enumerate(gantry_s):
        q, n, t = frame(s, 0.0)
        f = -t if k % 2 == 0 else t
        prop("sign_gantry", q[0], q[1], deck_z(q), front=f, name=f"dress_hw_gantry_{k}")
    # --- the median: catalog barriers (one shoved askew where the crash's car went through) and double lamps
    s = s_lo + 1.0
    k = 0
    while s < s_hi - MEDIAN_PIECE:
        c = s + MEDIAN_PIECE / 2
        if abs(c - o1_s) < 4.0:                 # the overpass pier stands on the median there
            s += MEDIAN_PIECE
            continue
        q, n, t = frame(c, 0.0)
        yaw = 0.0
        off = 0.0
        if abs(c - (s_inc - ll * 0.30)) < MEDIAN_PIECE * 0.75:
            yaw, off = 17.0, 0.6                # shunted by the burnt car
        q = q + n * off
        prop("median_barrier", q[0], q[1], deck_z(q), front=n, yaw=None if yaw == 0.0 else yaw_of(n) + yaw,
             name=f"dress_hw_median_{k:03d}")
        k += 1
        s += MEDIAN_PIECE
    s = s_lo + LAMP_EVERY / 2
    lamps = 0
    while s < s_hi:
        if min(abs(s - gs) for gs in gantry_s) > 14.0 and abs(s - o1_s) > 12.0:
            q, n, t = frame(s, 0.0)
            prop("street_lamp_double", q[0], q[1], deck_z(q), front=t, name=f"dress_hw_lamp_{lamps:02d}")
            lamps += 1
        s += LAMP_EVERY
    REPORT["highway"] = dict(counts, median_barriers=k, lamps=lamps, gantries=len(gantry_s),
                             crash_s=round(s_inc, 1), lorry=lorry)


def rails():
    """Galvanised posts under the highway's edge rails (build_map_data.highway() draws the rails themselves)."""
    HW = g.HW
    dh = g.HW_DECK["deck_half"]
    s = float(HW.s[0])
    n_posts = 0
    while s < HW.s[-1]:
        p, n, t = HW.at(s)
        if 2.0 < p[0] < 1298.0 and 2.0 < p[1] < 1097.0:
            for side in (-1, 1):
                q = p + n * side * (dh - 0.4)
                z = float(g.hw_deck_z(q[0], q[1])[0])
                g.emit_box("PGalv", (q[0], q[1], z), (0.12, 0.16, 0.78), math.atan2(t[1], t[0]), collide=False)
                n_posts += 1
        s += 4.0
    REPORT["rail_posts"] = n_posts


# ------------------------------------------------------------------ where things may stand
class Ground:
    """Where the finish may put a prop or a card: off the roads and paths (by `road_pad` past their edge), out of
    the river's channel and the highway corridor, out of the sites, the Showhome, the fill's footprints, the layout's
    structures, the spawns and the extracts, and clear of every catalog prop already placed."""

    def __init__(self):
        self.road_pts, self.road_half = g.road_points()
        from scipy.spatial import cKDTree
        self._kd = cKDTree
        self.road_tree = cKDTree(self.road_pts)
        self.ex = g.Exclusion()
        # (dressing() only: the plant's and the container park's loot() place their containers as they run, so a
        # second call would place them twice; their containers stand inside their sites, which Exclusion keeps)
        others = [p["position"][:2] for p in g.fill.dressing() + g.fill.loot()[1]]
        for mod in (g.plant, g.container_park, g.storage):
            others += [p["position"][:2] for p in mod.dressing()]
        self.other_tree = cKDTree(np.asarray(others, float)) if others else None

    def road_gap(self, P):
        """Distance from each point to the nearest road or path's edge (negative: on it)."""
        P = np.atleast_2d(np.asarray(P, float))
        d, i = self.road_tree.query(P)
        return d - self.road_half[np.minimum(i, len(self.road_half) - 1)]

    def props_gap(self, P):
        P = np.atleast_2d(np.asarray(P, float))
        d = np.full(len(P), np.inf)
        if self.other_tree is not None:
            d = np.minimum(d, self.other_tree.query(P)[0])
        if PROPS:
            d = np.minimum(d, self._kd(np.asarray([p["position"][:2] for p in PROPS])).query(P)[0])
        return d

    def ok(self, P, r=1.0, road_pad=1.5, props_pad=2.5):
        """The open ground test (Exclusion's, with a prop's radius) plus the roads' and the props' clearance."""
        P = np.atleast_2d(np.asarray(P, float))
        keep = self.ex.ok(P, r)
        keep &= self.road_gap(P) > road_pad + r
        keep &= self.props_gap(P) > props_pad + r
        return keep


def field(fid):
    return next(f for f in g.L["fields"] if f["id"] == fid)


def row_dir(f):
    a = math.radians(60.0 if f["stripe"] > 0 else -60.0)
    return np.array([math.cos(a), math.sin(a)])


def inset_mask(poly, P, inset):
    """Points inside the polygon and at least `inset` from its edges."""
    poly = np.asarray(poly, float)
    inside = g.point_in_poly(poly, P)
    if inset <= 0:
        return inside
    d = np.full(len(P), np.inf)
    for a, b in zip(poly, np.roll(poly, -1, axis=0)):
        v = b - a
        t = np.clip(((P - a) @ v) / max(v @ v, 1e-9), 0, 1)
        d = np.minimum(d, np.linalg.norm(P - (a + t[:, None] * v), axis=1))
    return inside & (d >= inset)


def row_runs(poly, direction, spacing, inset, step=1.0, offset=0.0):
    """The field's rows: straight lines along `direction` every `spacing` across it, sampled every `step`, cut into
    runs of consecutive points inside the polygon shrunk by `inset`. Returns lists of (N x 2) arrays."""
    poly = np.asarray(poly, float)
    c = poly.mean(0)
    nrm = np.array([-direction[1], direction[0]])
    ext = float(np.max(np.linalg.norm(poly - c, axis=1))) + 2.0
    runs = []
    for o in np.arange(-ext + offset, ext, spacing):
        t = np.arange(-ext, ext, step)
        P = c + nrm * o + direction[None, :] * t[:, None]
        keep = inset_mask(poly, P, inset)
        k = 0
        while k < len(P):
            if not keep[k]:
                k += 1
                continue
            j = k
            while j + 1 < len(P) and keep[j + 1]:
                j += 1
            if j - k >= 2:
                runs.append(P[k:j + 1])
            k = j + 1
    return runs


def card_strip(mat, P, h, rng, rep, sink=0.06, jitter_h=0.12, normals_up=None):
    """Vertical alpha cards along the polyline P (a crop row, a reed belt): quads between consecutive points, their
    feet on the ground (each vertex its own ground), `h` tall (jittered per vertex), U running along at `rep` metres a
    repeat, emitted in both windings with normals leaning up (cards lit like the ground under them)."""
    P = np.asarray(P, float)
    if len(P) < 2:
        return 0
    normals_up = CARD_UP if normals_up is None else normals_up
    d = np.diff(P, axis=0)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(d, axis=1))]) + rng.uniform(0, rep)
    z0 = g.T.z(P[:, 0], P[:, 1]) - sink
    hh = h * (1.0 + rng.uniform(-jitter_h, jitter_h, len(P)))
    m = len(P)
    V = np.vstack([np.column_stack([P, z0]), np.column_stack([P, z0 + hh])])
    UV = np.vstack([np.column_stack([s / rep, np.zeros(m)]), np.column_stack([s / rep, np.ones(m)])])
    t = np.vstack([d, d[-1:]])
    t /= np.maximum(np.linalg.norm(t, axis=1, keepdims=True), 1e-9)
    side = np.column_stack([-t[:, 1], t[:, 0], np.zeros(m)])
    quads = 0
    for sgn in (1.0, -1.0):
        nrm = side * sgn * (1.0 - normals_up) + np.array([0.0, 0.0, normals_up])
        nrm /= np.linalg.norm(nrm, axis=1, keepdims=True)
        N = np.vstack([nrm, nrm])
        faces = []
        for k in range(m - 1):
            f = (k, k + 1, m + k + 1, m + k)
            faces.append(f if sgn > 0 else f[::-1])
        for k0 in range(0, len(faces), 64):
            fs = faces[k0:k0 + 64]
            idx = sorted({i for f in fs for i in f})
            remap = {o: j for j, o in enumerate(idx)}
            g.B.add(mat, V[idx], [tuple(remap[i] for i in f) for f in fs], UV[idx], normals=N[idx],
                    key_xy=V[idx[0], :2])
        quads += len(faces)
    return quads


# ------------------------------------------------------------------ fields
HAY_MIX = (("hay_bale_stack", 0.55), ("silage_bale_stack", 0.25), ("bales", 0.2))


def hay_stacks(rng):
    """The layout's hay stacks (build_map_data.hay()'s spots) as catalog bale stacks: straw stacks, wrapped silage
    stacks, or a loose group of round bales (cover of the same size as the greybox stack's)."""
    ids, p = zip(*HAY_MIX)
    counts = {}
    for k, x, y, yaw in g.HAY_SPOTS:
        kind = ids[int(rng.choice(len(ids), p=np.array(p) / sum(p)))]
        a = math.degrees(yaw)
        if kind == "bales":
            f = np.array([math.cos(yaw), math.sin(yaw)])
            side = np.array([-f[1], f[0]])
            for o in ((-0.8, -0.8), (0.8, -0.8), (0.0, 0.75)):
                q = np.array([x, y]) + f * o[0] * 1.0 + side * o[1]
                prop("hay_bale_round", q[0], q[1], yaw=a + 90.0 + rng.normal(0, 12.0))
        else:
            prop(kind, x, y, yaw=a + 90.0, name=f"dress_hay_{k:02d}")
        counts[kind] = counts.get(kind, 0) + 1
    REPORT["hay_stacks"] = counts


MAIZE = dict(F_SW_C=0.0, F_MID_E=0.7)      # the maize fields (row offset)
MAIZE_ROW = 2.6                             # card rows this far apart, along the field's crop rows (closer, each row
                                            # stands in the next one's shadow and the field reads as a dark wall)
MAIZE_H = 2.25                              # tall: it hides a standing player (bullets and sight pass; no collision)
CARD_UP = 0.9                               # card normals lean this far up: both faces lit like the ground under them
MAIZE_HEADLAND = 3.5                        # a bare margin round the field
MAIZE_TRAMLINE = (9, 2)                     # every 9th row and the next left out: the sprayer's tracks, walkable
STUBBLE = ("F_W", "F_SE")                   # cut wheat: round bales in the windrows
BALE_ROWS = 15.0
BALE_EVERY = (14.0, 30.0)


def maize(rng, ground):
    quads = 0
    for fid, off in MAIZE.items():
        f = field(fid)
        rd = row_dir(f)
        runs = row_runs(f["poly"], rd, MAIZE_ROW, MAIZE_HEADLAND, step=2.2, offset=off)
        for k, P in enumerate(runs):
            if k % MAIZE_TRAMLINE[0] < MAIZE_TRAMLINE[1]:
                continue
            P = P + np.array([-rd[1], rd[0]]) * rng.uniform(-0.15, 0.15)
            ok = ground.ex.ok(P, 0.0) & (ground.road_gap(P) > 1.2) & (ground.props_gap(P) > 2.0)
            # cut where the ground test fails (a path, a copse, a stack), runs of at least 3 points
            k0 = 0
            while k0 < len(P):
                if not ok[k0]:
                    k0 += 1
                    continue
                k1 = k0
                while k1 + 1 < len(P) and ok[k1 + 1]:
                    k1 += 1
                if k1 - k0 >= 2:
                    quads += card_strip("LfMaize", P[k0:k1 + 1], MAIZE_H, rng, 4.4)
                k0 = k1 + 1
    REPORT["maize_quads"] = quads


def bales(rng, ground):
    n = 0
    for fid in STUBBLE:
        f = field(fid)
        rd = row_dir(f)
        poly = np.asarray(f["poly"], float)
        edge = HARVEST_EDGE.get(fid)
        for P in row_runs(poly, rd, BALE_ROWS, 6.0, step=1.0, offset=rng.uniform(0, BALE_ROWS)):
            s = rng.uniform(4.0, 16.0)
            while s < len(P) - 2:
                q = P[int(s)] + np.array([-rd[1], rd[0]]) * rng.normal(0, 0.6)
                cut = edge is None or ((q[0] - edge[0]) * rd[1] - (q[1] - edge[1]) * rd[0]) > 4.0
                if cut and ground.ok(q, 1.0, props_pad=2.0)[0]:
                    yaw = yaw_of(rd) + 90.0 + rng.normal(0, 18.0)          # a round bale's axis lies across its row
                    prop("hay_bale_round", q[0], q[1], yaw=yaw)
                    n += 1
                    if rng.random() < 0.18:                               # the baler dropped two together
                        q2 = q + rd * 1.7
                        if ground.ok(q2, 1.0, props_pad=1.2)[0]:
                            prop("hay_bale_round", q2[0], q2[1], yaw=yaw + rng.normal(0, 10.0))
                            n += 1
                s += rng.uniform(*BALE_EVERY)
    REPORT["round_bales"] = n


HARVEST_EDGE = TR.HARVEST_EDGE              # F_SE is cut east of the line along its rows (terrain.py)


def machines(rng, ground):
    """Farm machinery out in the fields and the layout's greybox vehicles as catalog ones."""
    placed = []

    def rig(lead, trailer, x, y, front, name, gap=0.4):
        """A tractor (or the lead machine) with its trailer hitched behind, the pair along `front`."""
        f = np.asarray(front, float) / np.linalg.norm(front)
        _, l1, _ = size(lead)
        prop(lead, x, y, front=f, name=f"dress_{name}_lead")
        if trailer and have(trailer):
            _, l2, _ = size(trailer)
            q = np.array([x, y]) - f * (l1 / 2 + l2 / 2 + gap)
            prop(trailer, q[0], q[1], front=f, name=f"dress_{name}_trailer")
        placed.append((x, y))

    # F_W: a tractor and its bale trailer gathering the bales, along the rows
    f = field("F_W")
    rd = row_dir(f)
    c = np.asarray(f["poly"], float).mean(0) + np.array([-rd[1], rd[0]]) * 6.0
    rig("tractor", "bale_trailer", c[0], c[1], rd, "fw_baler")
    # F_SE: the combine stopped at the harvest's edge, facing the standing wheat; a tractor and tipping trailer
    # waiting alongside on the stubble
    ex, ey = HARVEST_EDGE["F_SE"]
    rd = row_dir(field("F_SE"))
    across = np.array([rd[1], -rd[0]])          # toward the cut side
    if have("combine_harvester"):
        q = np.array([ex, ey]) + across * 3.5
        prop("combine_harvester", q[0], q[1], front=rd, name="dress_fse_combine")
        q = np.array([ex, ey]) + across * 12.0 - rd * 6.0
    else:
        q = np.array([ex, ey]) + across * 6.0
    rig("tractor", "tipping_trailer" if have("tipping_trailer") else "bale_trailer", q[0], q[1], rd, "fse_cart")
    # the layout's greybox vehicles (build_map_data.pois() leaves them to the catalog now)
    lay = {(440.0, 140.0): ("tractor", "tipping_trailer" if have("tipping_trailer") else "bale_trailer"),
           (1205.0, 770.0): ("camper_van", None), (952.0, 555.0): ("moving_truck", None),
           (1072.0, 561.0): ("burnt_car", None)}
    for s in g.L["structures"]:
        if s.get("style") != "vehicle" or s.get("poi") or "rect" not in s:
            continue
        x0, y0, x1, y1 = s["rect"]
        key = (x0, y0)
        if key not in lay:
            continue
        lead, trailer = lay[key]
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        front = np.array([1.0, 0.0]) if x1 - x0 >= y1 - y0 else np.array([0.0, 1.0])
        if trailer:
            _, l1, _ = size(lead)
            _, l2, _ = size(trailer) if have(trailer) else (0, 0, 0)
            # the pair centred on the rect: the tractor at its east end
            q = np.array([cx, cy]) + front * ((l1 + l2 + 0.4) / 2 - l1 / 2)
            rig(lead, trailer, q[0], q[1], front, f"layout_{lead}")
        else:
            prop(lead, cx, cy, front=front * (1 if rng.random() < 0.5 else -1), name=f"dress_layout_{lead}")
    REPORT["machines"] = len(placed) + 4


def pasture(rng, ground):
    """Troughs and a feeder's bales in the grazed fields (F_SW_A and the layout's pasture parcels near the farms)."""
    f = field("F_SW_A")
    poly = np.asarray(f["poly"], float)
    n = 0
    for _ in range(80):
        if n >= 4:
            break
        q = poly.min(0) + rng.random(2) * (poly.max(0) - poly.min(0))
        if not inset_mask(poly, q[None, :], 10.0)[0] or not ground.ok(q, 1.5, props_pad=25.0)[0]:
            continue
        a = rng.uniform(0, 360)
        prop("water_trough", q[0], q[1], yaw=a)
        b = q + np.array([math.cos(math.radians(a)), math.sin(math.radians(a))]) * 3.2
        if ground.ok(b, 1.0, props_pad=1.0)[0]:
            prop("hay_bale_round", b[0], b[1], yaw=a + 90 + rng.normal(0, 20))
        n += 1
    REPORT["troughs"] = n


def gates(rng, ground):
    """A field gate where each field meets its lane, hung on a short post-and-rail fence either side (fill.py's
    gate and fence), set back from the lane so the lane stays open."""
    n = 0
    for f in g.L["fields"]:
        poly = np.asarray(f["poly"], float)
        ring, _ = g.resample(np.vstack([poly, poly[:1]]), 2.0)
        gap = ground.road_gap(ring)
        # the edge point nearest a lane or track that is not on it (3-9 m from its edge)
        cand = np.flatnonzero((gap > 3.0) & (gap < 9.0))
        if len(cand) == 0:
            continue
        k = int(cand[np.argmin(gap[cand])])
        tangent = ring[min(k + 1, len(ring) - 1)] - ring[max(k - 1, 0)]
        tangent /= np.linalg.norm(tangent)
        hinge = ring[k] - tangent * 1.8
        if not ground.ex.ok(hinge[None, :], 0.5)[0] or ground.props_gap(hinge[None, :])[0] < 4.0:
            continue
        # the gate swung open into the field
        inward = np.array([-tangent[1], tangent[0]])
        if not g.point_in_poly(poly, (ring[k] + inward * 3.0)[None, :])[0]:
            inward = -inward
        yaw_closed = math.degrees(math.atan2(tangent[1], tangent[0]))
        swing = math.degrees(math.atan2(inward[1], inward[0])) - yaw_closed
        swing = (swing + 180.0) % 360.0 - 180.0
        g.fill.field_gate((hinge[0], hinge[1]), 3.6, yaw_closed, swing * rng.uniform(0.55, 0.9), name=f"dress_gate_{n}")
        # 10-14 m of fence each side of the opening, off any hedgerow
        for sgn in (-1, 1):
            start = hinge if sgn < 0 else hinge + tangent * 3.9
            end = start + tangent * sgn * rng.uniform(10.0, 14.0)
            pts = np.array([start, end])
            line, _ = g.resample(pts, 1.0)
            if not ground.ex.ok(line, 0.3).all() or (ground.road_gap(line) < 1.0).any() or hedge_near(line, 2.5):
                continue
            g.fill.rail_fence(pts, name=f"dress_fence_{n}_{sgn}")
        n += 1
    REPORT["field_gates"] = n


def hedge_near(P, r):
    P = np.atleast_2d(np.asarray(P, float))
    for h in g.L["hedgerows"]:
        H = np.asarray(h, float)
        a, b = H[0], H[-1]
        v = b - a
        t = np.clip(((P - a) @ v) / max(v @ v, 1e-9), 0, 1)
        if (np.linalg.norm(P - (a + t[:, None] * v), axis=1) < r).any():
            return True
    return False


# ------------------------------------------------------------------ the river's banks
REED_D = (19.4, 21.6)                      # reed clumps between these distances from the river's centre line
REED_EVERY = (3.5, 9.0)
SHORE = (19.3, 21.9)                       # the mud strip between these distances (the water's edge is at 20 m)


def natural_bank(p, side_n):
    """Whether the bank at river point p (the bank side's normal side_n) is natural: terrain.py keeps riprap near the
    crossings, at the dike's sluice and at the plant's outfall."""
    q = p + side_n * 22.0
    if q[1] < 45.0:
        return False
    for c in ("C1", "C2", "C3"):
        if np.linalg.norm(q - np.asarray(g.L["crossings"][c]["at"], float)) < TR.RIPRAP_NEAR + 1.0:
            return False
    for poi in g.L["pois"]:
        if poi["id"] in ("PLANT", "SLUICE"):
            P = np.asarray(poi["poly"], float)
            grow = TR.RIPRAP_NEAR * 0.6 + 1.0
            if (P.min(0) - grow <= q).all() and (q <= P.max(0) + grow).all():
                return False
    return True


def shore():
    """A ragged mud strip at the water along both natural banks (on the terrain, fitted over it; its water side is
    under the water's surface)."""
    P, s = g.resample(g.L["river"]["line"], 2.0)
    n, _ = g.normals2d(P)
    faces = 0
    for side in (1, -1):
        keep = np.array([natural_bank(p, nv * side) for p, nv in zip(P, n)])
        keep &= g.in_grid(P[:, 0], P[:, 1], 2.0)
        off0, off1 = (SHORE[0], SHORE[1]) if side > 0 else (-SHORE[1], -SHORE[0])
        # fitted 3 cm over the ground: on the bank's slope the game's terrain triangles bulge a little over what the
        # fit samples (the roads lie on flat beds and need none)
        faces += g.ribbon("LfMud", P, s, off0, off1, 0.01, keep=keep, fit=True, row=0.5, across=True,
                          zf=lambda x, y: g.T.z(x, y) + 0.03)
    REPORT["shore_faces"] = faces


def reeds(rng):
    """Reed clumps along both banks where the bank is natural (terrain.py's mud margin: away from the crossings,
    the sluice and the plant's outfall), denser in beds and missing in places."""
    R = g.RIVER
    quads = clumps = 0
    for side in (-1, 1):
        s = float(R.s[0])
        bed = rng.random()
        while s < R.s[-1]:
            s += rng.uniform(*REED_EVERY)
            bed = 0.85 * bed + 0.15 * rng.random()             # a slow random walk: reed beds and bare stretches
            if bed < 0.42:
                continue
            p, n, t = R.at(s)
            if not (2.0 < p[0] < 1298.0 and 46.0 < p[1] < 1098.0):
                continue
            if not natural_bank(p, n * side):
                continue
            c = p + n * side * rng.uniform(*REED_D)
            for _ in range(int(rng.integers(2, 4))):
                a = math.atan2(t[1], t[0]) + rng.normal(0, 0.45)
                w = rng.uniform(1.8, 3.2)
                dlt = np.array([math.cos(a), math.sin(a)]) * w / 2
                off = rng.normal(0, 0.5, 2)
                P = np.array([c + off - dlt, c + off, c + off + dlt])
                quads += card_strip("LfReeds", P, rng.uniform(1.4, 2.0), rng, 3.0, sink=0.25, jitter_h=0.2)
            clumps += 1
    REPORT["reed_clumps"] = clumps
    REPORT["reed_quads"] = quads


# ------------------------------------------------------------------ the bridges
def bridges(rng):
    """Catalog dressing on and by the crossings, none in the way across: C2's lamps against its parapets (the
    footpaths stay open), its two wrecks as catalog cars where the greybox ones stood (the layout's intended cover),
    warning signs on the approaches of C1, C2 and O1."""
    a, b, d, nn, yaw, L_ = g.deck_frame("C2")
    top = g.deck_top("C2")
    mid = (a + b) / 2
    # (no open doors here: they would reach across the bridge's axis, the walk across stays clear)
    for k, (pc, pn, yy, pid) in enumerate(((-8.0, -2.2, 14.0, "burnt_car"), (11.0, 2.4, -23.0, "city_car"))):
        q = mid + d * pc + nn * pn
        f = d * (1 if k == 0 else -1)
        prop(pid, q[0], q[1], top, yaw=yaw_of(f) + yy, name=f"dress_c2_wreck_{k}")
    for along in (-14.0, 14.0):
        for side in (-1, 1):
            # its arm (the prop's +x, a quarter turn left of its front) reaching over the road
            q = mid + d * along + nn * side * 5.75
            prop("street_lamp", q[0], q[1], top + 0.1, front=-d * side, name=f"dress_c2_lamp_{int(along)}_{side}")
    signs = 0
    for cid, pid in (("C2", "road_sign_triangle"), ("C1", "road_sign_round"), ("O1", "road_sign_round")):
        a, b, d, nn, yaw, L_ = g.deck_frame(cid)
        half = g.DECKS[cid]["half_w"]
        for end, out in ((a, -d), (b, d)):
            q = end + out * rng.uniform(9.0, 13.0) + nn * (half + 1.6) * (1 if out @ d > 0 else -1)
            if g.RIVER.query([q])[0][0] < 26.0 or abs(float(g.HW.query([q])[2][0])) < 31.0:
                q = end + out * 16.0 + nn * (half + 1.6) * (1 if out @ d > 0 else -1)
            prop(pid, q[0], q[1], front=out, name=f"dress_{cid.lower()}_sign_{signs}")
            signs += 1
    REPORT["bridge_signs"] = signs


# ------------------------------------------------------------------ roadside
POLE_EVERY = 42.0                           # utility poles along the Old Road's north verge
POLE_OFF = 2.2                              # metres past the road's edge
WIRE_SAG = 0.9


def poles(rng, ground):
    road = next(r for r in g.L["roads"] if r["id"] == "OLD_ROAD")
    P, s = g.resample(road["line"], 1.0)
    n, t = g.normals2d(P)
    h = road["width"] / 2.0
    tops = []
    count = 0
    k = 0
    last = None
    while k < len(P):
        q = P[k] + n[k] * (h + POLE_OFF)
        ok = (6.0 < q[0] < 1294.0 and 6.0 < q[1] < 1094.0 and g.RIVER.query([q])[0][0] > 30.0
              and abs(float(g.HW.query([q])[2][0])) > 33.0 and not g.in_v3(np.array([q[0]]), np.array([q[1]]), 3.0)[0]
              and ground.road_gap(q[None, :])[0] > POLE_OFF - 0.6 and ground.props_gap(q[None, :])[0] > 3.0
              and not g.fill_layout.cleared(q[0], q[1], 2.0))
        # the line breaks where it cannot stand (the river, the highway, the estate): its wires end there
        if not ok:
            if last is not None and k - last > POLE_EVERY * 1.6:
                tops.append(None)
                last = None
            k += 3
            continue
        if last is None or k - last >= POLE_EVERY:
            # its front along the road: the crossarm (the prop's x) across it, the wires along it
            z = float(g.T.z(*q))
            prop("utility_pole", q[0], q[1], z, front=t[k], name=f"dress_pole_{count:02d}")
            tops.append([(q + n[k] * o, z + 6.15) for o in (-0.62, 0.0, 0.62)])
            count += 1
            last = k
            k += int(POLE_EVERY)
        else:
            k += 1
    wires = 0
    for a, b in zip(tops[:-1], tops[1:]):
        if a is None or b is None:
            continue
        for (pa, za), (pb, zb) in zip(a, b):
            if np.linalg.norm(pb - pa) > POLE_EVERY * 1.7:
                continue
            g.wire(np.array([pa[0], pa[1], za]), np.array([pb[0], pb[1], zb]), WIRE_SAG)
            wires += 1
    REPORT["poles"] = count
    REPORT["pole_wires"] = wires


def roadside(rng, ground):
    """Signposts at the junctions, benches with a bin by the river paths, cones by the underpass."""
    n = 0
    roads_ = {r["id"]: r for r in g.L["roads"]}
    main = roads_["OLD_ROAD"]
    M, _ = g.resample(main["line"], 1.0)
    for rid in ("ESTATE_LINK", "PLANT_RD", "CP_ACCESS", "STORAGE_RD", "FARM_LANE", "PYLON_LANE", "FIELD_LANE_W"):
        R = np.asarray(roads_[rid]["line"], float)
        for end in (R[0], R[-1]):
            d = np.linalg.norm(M - end, axis=1)
            if d.min() > 8.0:
                continue
            other = R[1] if np.allclose(end, R[0]) else R[-2]
            away = (other - end) / np.linalg.norm(other - end)
            side = np.array([-away[1], away[0]])
            for sgn in (1, -1):
                q = end + away * (main["width"] / 2 + 3.0) + side * sgn * (roads_[rid]["width"] / 2 + 1.2)
                if ground.road_gap(q[None, :])[0] > 0.6 and ground.props_gap(q[None, :])[0] > 2.0:
                    # facing whoever comes down the side road to the junction
                    prop("road_sign_direction", q[0], q[1], front=away, name=f"dress_sign_{rid.lower()}")
                    n += 1
                    break
    # benches looking over the river from the towpaths (a bin beside each)
    benches = 0
    for y in (150.0, 420.0, 700.0, 830.0):
        x = g.river_x(y)
        for side in (1, -1):
            _, s, _ = g.RIVER.query([[x, y]])
            p, nrm, t = g.RIVER.at(s[0])
            # on the bank top between the water and the towpath (Exclusion keeps the towpath's margin; not here)
            q = p + nrm * side * 27.8
            if not (g.in_grid(np.array([q[0]]), np.array([q[1]]), 4.0)[0] and ground.road_gap(q[None, :])[0] > 0.4
                    and ground.props_gap(q[None, :])[0] > 3.0 and not g.in_v3(np.array([q[0]]), np.array([q[1]]), 3.0)[0]
                    and abs(float(g.HW.query([q])[2][0])) > 33.0):
                continue
            prop("garden_bench", q[0], q[1], front=-nrm * side, name=f"dress_bench_{benches}")
            b = q + t * 1.6
            prop("litter_bin", b[0], b[1], front=-nrm * side, name=f"dress_bench_bin_{benches}")
            benches += 1
            break
    # cones and a water barrier at the underpass's west portal (a lane closed, as at the crash)
    u1 = np.asarray(g.L["crossings"]["U1"]["a"], float)
    d = np.asarray(g.L["crossings"]["U1"]["dir"], float)
    side = np.array([-d[1], d[0]])
    for k in range(6):
        q = u1 - d * (14.0 + k * 3.0) + side * (2.0 + k * 0.35)
        prop("traffic_cone", q[0], q[1], yaw=rng.uniform(0, 360))
    REPORT["signposts"] = n
    REPORT["benches"] = benches


# ------------------------------------------------------------------ the woods (vegetation hooks)
WEST_JITTER = 2.6                           # the West Woods plantation's grid jitter, times the 0.8 m it had
WEST_THIN = 0.12                            # and the share of its trees gone (gaps, windfall)
EDGE_BELT = (1.6, 4.8)                       # shrubs this far outside a wood's edge
EDGE_EVERY = 3.2
EDGE_FILL = 0.55                            # the share of the edge with a belt (clumps and gaps)


def wood_edges(rng, ex):
    """Forest-edge shrub belts (hawthorn, hazel, a young birch now and then) outside each wood's edge in clumps with
    gaps; (variant, x, y, scale) rows for build_map_data.vegetation()."""
    out = []
    for f in g.L["forests"]:
        if f["id"] in ("POPLARS",):
            continue
        poly = np.asarray(g.to_grid_edge(f["poly"]), float)
        ring, _ = g.resample(np.vstack([poly, poly[:1]]), EDGE_EVERY)
        nrm, _ = g.normals2d(ring)
        # outward: the side away from the polygon
        probe = ring + nrm * 2.0
        sgn = np.where(g.point_in_poly(poly, probe), -1.0, 1.0)
        clump = 0.0
        for k, (p, nv, sg) in enumerate(zip(ring, nrm, sgn)):
            clump = 0.8 * clump + 0.2 * rng.random()
            if clump < 1.0 - EDGE_FILL - 0.05:
                continue
            for _ in range(1 + int(rng.random() < 0.4)):
                q = p + nv * sg * rng.uniform(*EDGE_BELT) + rng.normal(0, 0.8, 2)
                r = rng.random()
                vid = "hawthorn" if r < 0.45 else ("hazel" if r < 0.9 else "birch_b")
                out.append((vid, float(q[0]), float(q[1]), float(rng.uniform(0.7, 1.15) if vid != "birch_b"
                                                                   else rng.uniform(0.55, 0.75))))
    P = np.array([(x, y) for _, x, y, _ in out]) if out else np.zeros((0, 2))
    keep = ex.ok(P, 0.6) if len(P) else np.zeros(0, bool)
    rows = [o for o, k in zip(out, keep) if k]
    REPORT["edge_shrubs"] = len(rows)
    return rows


# ------------------------------------------------------------------ outputs
def dressing():
    return list(PROPS)


def build(module):
    global g
    g = module
    PROPS.clear()
    REPORT.clear()
    load_catalog()
    highway(np.random.default_rng(401))
    rails()
    hay_stacks(np.random.default_rng(411))
    ground = Ground()
    bridges(np.random.default_rng(402))
    machines(np.random.default_rng(403), ground)
    bales(np.random.default_rng(404), ground)
    pasture(np.random.default_rng(405), ground)
    poles(np.random.default_rng(406), ground)
    roadside(np.random.default_rng(407), ground)
    gates(np.random.default_rng(408), ground)
    maize(np.random.default_rng(409), ground)
    shore()
    reeds(np.random.default_rng(410))
    g.REPORT["dress"] = dict(REPORT, props=len(PROPS))
