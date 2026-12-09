# SKYFOOT's fill pass (the coordinator's brief, 2026-12-08): enterable buildings, cover on the main routes, the
# raid's spawn and extract markers and the nav graph, all as stable-id builder pieces (design/systems/BUILDER_MODE.md
# blockout fields) in game/assets/data/new_maps/plumb_line.ron's `fill`; and the loot for the new buildings, appended
# to gen_loot.py's spots in game/assets/maps/plumb_line/loot.ron.
#
# Run: python gen_fill.py            (writes both files and prints any route leg that runs into something)
import math, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = "F:/git/val etf/game"
RON = f"{ROOT}/assets/data/new_maps/plumb_line.ron"
LOOT = f"{ROOT}/assets/maps/plumb_line/loot.ron"

# ------------------------------------------------------------------------------------------------ the existing loot
G = {"sys": sys}
exec(open(os.path.join(HERE, "gen_loot.py"), encoding="utf-8").read().split("\ntext = ")[0], G)
box, loose, group, section = G["box"], G["loose"], G["group"], G["section"]

SIZES = {
    "supply_crate": (1.0, 1.2, 1.55), "ammo_box": (0.55, 0.8, 0.85), "med_case": (0.56, 0.66, 0.6),
    "weapon_case": (0.62, 1.3, 0.6), "secure_safe": (1.4, 0.8, 1.0), "gang_box": (0.9, 1.3, 1.45),
    "duffel": (0.55, 1.0, 0.45), "filing_cabinet": (1.15, 0.52, 1.36), "locker": (0.98, 0.86, 1.92),
    "cooler": (0.62, 0.95, 1.0), "ewaste_cage": (1.65, 1.25, 1.78), "backpack": (0.8, 0.56, 0.38),
    "frame_canister": (1.05, 1.2, 1.3), "drop_cache": (1.45, 1.3, 1.9), "climber_pod": (1.65, 1.15, 1.65),
    "tether_kit": (0.95, 1.35, 0.95), "cell_locker": (0.85, 1.2, 1.45),
}


def foot(choices):
    """A container spot's square footprint half size (the largest of its choices, either way round)."""
    s = [max(SIZES[k][0], SIZES[k][1]) for k in choices if k != "none"]
    return (max(s) if s else 0.6) / 2.0 + 0.05


SPOTS = []  # (x, y, z, half) of every loot spot, old and new
for line in G["out"]:
    m = re.search(r"position: \[([-\d.]+), ([-\d.]+), ([-\d.]+)\]", line)
    if not m:
        continue
    x, y, z = map(float, m.groups())
    ch = re.findall(r'"([a-z_]+)": [\d.]+', line)
    SPOTS.append((x, y, z, foot(ch) if ch else 0.3))

# ------------------------------------------------------------------------------------------------ the map's frame
LOWER_Z = -14.0
LOWER = [(0, 0, 300, 400), (300, 0, 460, 330), (460, 0, 540, 200)]


def lower(x, y):
    return any(a <= x <= c and b <= y <= d for a, b, c, d in LOWER)


def ground_z(x, y):
    return LOWER_Z if lower(x, y) else 0.0


# What already stands (approximate boxes, for placing cover and checking route legs): x0, y0, x1, y1, z0, z1.
EXIST = []


def ex(x0, y0, x1, y1, z0=0.0, z1=10.0):
    EXIST.append((x0, y0, x1, y1, z0, z1))


ex(440, 410, 560, 530, 0, 9)
for r in [(510, 530.5, 540, 536.5), (446, 403.5, 476, 409.5), (560.5, 476, 566.5, 506), (433.5, 434, 439.5, 464)]:
    ex(*r, 0, 8)
ex(493, 530.5, 507, 545, -6, 1)
ex(466, 545, 534, 702, -6, 5)
ex(493, 702, 507, 730, -6, 1)
ex(309, 490, 345, 520, 0, 37)
for x in (370, 395, 420):
    ex(x - 0.6, 499.4, x + 0.6, 500.6, 0, 12)
ex(476, 225, 580, 290, 0, 13)
TRACKS = [350.0, 380.0, 410.0, 440.0, 500.0, 530.0]
for x, t, _ in [(680, 0, 3), (720, 1, 2), (690, 2, 4), (744, 3, 0), (676, 4, 3), (760, 4, 2), (700, 5, 4)]:
    ex(x, TRACKS[t] - 1.4, x + 16, TRACKS[t] + 1.4, 0, 4)
for x, y, n, h in [(690, 362, 3, 1), (730, 393, 2, 2), (670, 424, 4, 1), (708, 453, 3, 2), (760, 455, 2, 3),
                   (690, 512, 3, 1), (742, 362, 2, 1), (780, 420, 3, 2), (775, 515, 2, 2)]:
    ex(x, y, x + 2.7 * n, y + 2.4, 0, 2.6 * h)
ex(663, 400, 670.2, 402.4, 0, 8)
ex(655, 312, 659, 540, 0, 11)
ex(690, 150, 870, 270, 0, 28)
ex(700, 640, 800, 700, 0, 20)
ex(808, 690, 852, 752, 0, 16)
ex(688, 768, 712, 792, 0, 45)
ex(733, 778, 757, 802, 0, 45)
for row in range(4):
    for col in range(8):
        x, y = 160 + 15 * col, 580 + 26 * row
        ex(x, y, x + 6, y + 3.3, 0, 2.9)
        ex(x, y + 9, x + 6, y + 12.3, 0, 2.9)
ex(165, 685, 205, 700, 0, 5)
ex(252, 697, 258, 703, 0, 12)
ex(956, 82, 969.5, 94, 0, 22)
ex(380, 836, 1000, 880, -6, 0.5)
for r in [(0, 400, 302, 402), (300, 330, 302, 400), (302, 330, 462, 332), (460, 200, 462, 330), (462, 200, 542, 202),
          (540, 0, 542, 200)]:
    ex(*r, -16, 0)
for r in [(400, 290, 406, 330), (150, 360, 156, 400), (500, 150, 540, 156)]:
    ex(*r, -14, 0)
ex(324.5, 166.5, 327.97, 180, -14, -7)
ex(356, 309, 374, 323, -14, -1.5)


def spindle_blocks():
    v = [((356.0, 309.0, 374.0, 323.0), 12.5, 2)]
    xs = [180.0, 208.0, 236.0, 264.0, 300.0, 328.0, 356.0, 384.0, 412.0]
    ys = [110.0, 138.0, 166.0, 194.0, 222.0, 250.0, 278.0]
    ramps = [(400, 290, 406, 330), (150, 360, 156, 400), (500, 150, 540, 156)]
    for i, x in enumerate(xs):
        for j, y in enumerate(ys):
            if 236 <= x <= 264 and 166 <= y <= 194:
                continue
            if x >= 400 and y >= 250:
                continue
            r = (x, y, x + 18, y + 14)
            if any(q[0] < r[2] + 2 and r[0] < q[2] + 2 and q[1] < r[3] + 2 and r[1] < q[3] + 2 for q in ramps):
                continue
            h = 7.0 if r == (328.0, 166.0, 346.0, 180.0) else [7.0, 10.5, 12.5, 7.0, 10.5][(i * 3 + j * 5) % 5]
            v.append((r, h, (i + j) % 4))
    return v


BLOCKS = spindle_blocks()
for r, h, _ in BLOCKS:
    ex(*r, LOWER_Z, LOWER_Z + h)

# Feature points that must stay clear (drop zones, extracts, the boss's points, machines, switches, sentries).
FEATURES = [(30, 560, 0), (300, 805, 0), (590, 795, 0), (965, 782, 0), (972, 300, 0), (720, 34, 0), (470, 36, -14),
            (28, 300, -14), (830, 730, 16), (962, 88, 0.3), (92, 822, 0), (337, 173, -7), (720, 470, 0),
            (880, 400, 0), (260, 180, -14), (220, 640, 0), (680, 230, 0), (474, 620, 0), (698, 660, 0)]
KEEP = []  # (x0, y0, x1, y1, z0, z1): nothing new goes here
for x, y, z in FEATURES:
    r = 10.0 if (x, y) in [(30, 560), (300, 805), (590, 795), (965, 782), (972, 300), (720, 34), (470, 36), (28, 300)] else 2.0
    KEEP.append((x - r, y - r, x + r, y + r, z - 1, z + 3))
for r in [(268, 470, 300, 545), (605, 425, 640, 515)]:
    KEEP.append((r[0] - 3, r[1] - 3, r[2] + 3, r[3] + 3, -1, 3))
KEEP.append((486, 290, 514, 403.5, -1, 3))  # the Processional: an open killzone (MAP.md 6.9)
# Open on purpose, so the cover rule skips them: the drop zones and team spawn areas (players appear there; nothing
# is built on them) and the Processional (MAP.md 6.9's killzone).
OPEN = [(x - 12.0, y - 12.0, x + 12.0, y + 12.0) for x, y in [(30, 560), (300, 805), (590, 795), (965, 782), (972, 300),
                                                                (720, 34), (470, 36), (28, 300)]]
OPEN += [(265.0, 467.0, 303.0, 548.0), (602.0, 422.0, 643.0, 518.0), (486.0, 290.0, 514.0, 403.5)]


def in_open(x, y):
    return any(r[0] <= x <= r[2] and r[1] <= y <= r[3] for r in OPEN)
for x, y, z, h in SPOTS:
    KEEP.append((x - h, y - h, x + h, y + h, z - 0.2, z + 2.0))

# ------------------------------------------------------------------------------------------------ pieces
PIECES = []  # dicts in the builder's blockout fields
IDS = set()
NEW = []  # boxes of the new pieces (x0, y0, x1, y1, z0, z1, collides)


def fmt(v):
    v = round(float(v), 3)
    s = f"{v:.3f}".rstrip("0")
    return s + "0" if s.endswith(".") else s


def aabb(x, y, dx, dy, yaw):
    a = math.radians(yaw)
    c, s = abs(math.cos(a)), abs(math.sin(a))
    hx, hy = (dx * c + dy * s) / 2, (dx * s + dy * c) / 2
    return x - hx, y - hy, x + hx, y + hy


def piece(id, shape, x, y, z, dx, dy, dz, paint, yaw=0.0, steps=None, sides=None, collides=True, track=True):
    id = "pl_" + id
    assert id not in IDS, id
    IDS.add(id)
    assert dx > 0 and dy > 0 and dz > 0, id
    PIECES.append(dict(id=id, shape=shape, x=x, y=y, z=z, dx=dx, dy=dy, dz=dz, paint=paint, yaw=yaw, steps=steps,
                       sides=sides, collides=collides))
    x0, y0, x1, y1 = aabb(x, y, dx, dy, yaw)
    if track:  # a floor finish is only paint: furniture stands on it
        NEW.append((x0, y0, x1, y1, z, z + dz, collides))


def rect(id, x0, y0, x1, y1, z0, z1, paint, shape="box", collides=True, track=True):
    piece(id, shape, (x0 + x1) / 2, (y0 + y1) / 2, z0, x1 - x0, y1 - y0, z1 - z0, paint, collides=collides, track=track)


def overlaps(r, lst, pad=0.0):
    x0, y0, x1, y1, z0, z1 = r[:6]
    for q in lst:
        if q[0] - pad < x1 and x0 < q[2] + pad and q[1] - pad < y1 and y0 < q[3] + pad and q[4] < z1 and z0 < q[5]:
            return True
    return False


def free(r, pad=0.0, also=()):
    return not overlaps(r, EXIST, pad) and not overlaps(r, KEEP, 0.0) and not overlaps(r, NEW, pad) and not overlaps(
        r, also, 0.0)


# ------------------------------------------------------------------------------------------------ buildings
T = 0.3  # wall thickness
LANE = 1.3  # a stair lane's width
STEP = 0.25


def cut(a0, a1, z0, z1, holes):
    """A wall from a0 to a1 (along) and z0..z1 with holes (h0, h1, hz0, hz1): its solid pieces (s, e, z0, z1)."""
    hs = [(max(h[0], a0), min(h[1], a1), max(h[2], z0), min(h[3], z1)) for h in holes if h[0] < a1 and h[1] > a0]
    cuts = sorted({a0, a1, *[h[0] for h in hs], *[h[1] for h in hs]})
    out = []
    run = None
    for s, e in zip(cuts, cuts[1:]):
        if e - s < 1e-4:
            continue
        mid = (s + e) / 2
        gaps = sorted((h[2], h[3]) for h in hs if h[0] <= mid <= h[1])
        spans, z = [], z0
        for g0, g1 in gaps:
            if g0 > z + 1e-4:
                spans.append((z, g0))
            z = max(z, g1)
        if z1 > z + 1e-4:
            spans.append((z, z1))
        if run and run[2] == spans and abs(run[1] - s) < 1e-4:
            run[1] = e
        else:
            if run:
                out += [(run[0], run[1], p, q) for p, q in run[2]]
            run = [s, e, spans]
    if run:
        out += [(run[0], run[1], p, q) for p, q in run[2]]
    return out


class Building:
    """A shell with doors and windows, its floors, a switchback stair in two lanes along one inner wall, a roof."""

    def __init__(self, id, x0, y0, x1, y1, z, storeys, h, paint, doors, stair, roof_walk=False, stair_to_roof=None,
                 windows=True, wall_paint=None, big=(), t=T, parapet=1.0, floor_paint="concrete", cuts=()):
        self.id, self.r, self.z, self.n, self.h, self.paint = id, (x0, y0, x1, y1), z, storeys, h, paint
        self.t = t
        self.inner = (x0 + t, y0 + t, x1 - t, y1 - t)
        self.doors = doors  # (side, offset of its middle from the side's start, width)
        self.stair = stair  # (side, offset from the inner corner) or None
        self.roof_walk = roof_walk
        self.to_roof = roof_walk if stair_to_roof is None else stair_to_roof
        self.top = z + storeys * h
        self.wall_top = self.top + (parapet if roof_walk else 0.0)
        self.flights = []  # (rect, z0, z1, rise)
        self.holes = {}  # storey -> rect
        self.windows = windows
        self.big = big  # (side, a0, a1, z1): big openings from the floor
        self.floor_paint = floor_paint
        self.cuts = cuts  # (side, a0, a1, z0, z1): more holes (a parapet's gap at a stair's head)
        self.plan_stairs()

    def plan_stairs(self):
        if not self.stair:
            return
        side, off = self.stair
        x0, y0, x1, y1 = self.inner
        L = round(1.6 * self.h, 1)
        n = self.n if self.to_roof else self.n - 1
        self.L = L
        for k in range(n):
            lane = k % 2
            if side in ("w", "e"):
                xa = x0 + lane * LANE if side == "w" else x1 - (lane + 1) * LANE
                ys = y0 + off
                r = (xa, ys, xa + LANE, ys + L)
                rise = "n" if k % 2 == 0 else "s"
            else:
                ya = y0 + lane * LANE if side == "s" else y1 - (lane + 1) * LANE
                xs = x0 + off
                r = (xs, ya, xs + L, ya + LANE)
                rise = "e" if k % 2 == 0 else "w"
            z0 = self.z + k * self.h
            self.flights.append((r, z0, z0 + self.h, rise))
            self.holes[k + 1] = r

    def stair_zone(self):
        """The lanes, their end pads and the way in from the room: nothing else goes here."""
        if not self.flights:
            return None
        xs = [f[0][0] for f in self.flights] + [f[0][2] for f in self.flights]
        ys = [f[0][1] for f in self.flights] + [f[0][3] for f in self.flights]
        x0, y0, x1, y1 = min(xs), min(ys), max(xs), max(ys)
        side = self.stair[0]
        if side == "w":
            return (x0 - 0.8, y0 - 2.2, x1 + 5.0, y1 + 2.2)
        if side == "e":
            return (x0 - 5.0, y0 - 2.2, x1 + 0.8, y1 + 2.2)
        if side == "s":
            return (x0 - 2.2, y0 - 0.8, x1 + 2.2, y1 + 5.0)
        return (x0 - 2.2, y0 - 5.0, x1 + 2.2, y1 + 0.8)

    def side_line(self, side):
        x0, y0, x1, y1 = self.r
        t = self.t
        # (along-axis start, end, the wall's rect maker)
        if side == "s":
            return x0, x1, lambda a, b: (a, y0, b, y0 + t)
        if side == "n":
            return x0, x1, lambda a, b: (a, y1 - t, b, y1)
        if side == "w":
            return y0 + t, y1 - t, lambda a, b: (x0, a, x0 + t, b)
        return y0 + t, y1 - t, lambda a, b: (x1 - t, a, x1, b)

    def door_points(self, side, off, out=2.0):
        """(outside, inside) points of a door."""
        x0, y0, x1, y1 = self.r
        if side == "s":
            return (x0 + off, y0 - out), (x0 + off, y0 + out)
        if side == "n":
            return (x0 + off, y1 + out), (x0 + off, y1 - out)
        if side == "w":
            return (x0 - out, y0 + off), (x0 + out, y0 + off)
        return (x1 + out, y0 + off), (x1 - out, y0 + off)

    def emit(self):
        x0, y0, x1, y1 = self.r
        for side in "snwe":
            a0, a1, mk = self.side_line(side)
            holes = []
            start = x0 if side in "sn" else y0
            for s, off, w in self.doors:
                if s == side:
                    holes.append((start + off - w / 2, start + off + w / 2, self.z, self.z + 2.4))
            for s, b0, b1, bz in self.big:
                if s == side:
                    holes.append((start + b0, start + b1, self.z, self.z + bz))
            for s, c0, c1, cz0, cz1 in self.cuts:
                if s == side:
                    holes.append((start + c0, start + c1, cz0, cz1))
            if self.windows:
                for k in range(self.n):
                    zk = self.z + k * self.h
                    a = a0 + 2.2
                    while a + 1.4 < a1 - 1.6:
                        hole = (a, a + 1.4, zk + 1.0, zk + 2.2)
                        if not any(h[0] - 0.6 < hole[1] and hole[0] < h[1] + 0.6 and h[2] < hole[3] and hole[2] < h[3]
                                   for h in holes):
                            holes.append(hole)
                        a += 4.2
            for i, (s, e, p, q) in enumerate(cut(a0, a1, self.z, self.wall_top, holes)):
                r = mk(s, e)
                rect(f"{self.id}_wall_{side}{i}", r[0], r[1], r[2], r[3], p, q, self.paint, shape="wall")
        # floors and the roof
        ix0, iy0, ix1, iy1 = self.inner
        finish, ceiling, light, lux = palette(self.id)
        for k in range(1, self.n + 1):
            zk = self.z + k * self.h
            th = 0.3 if k == self.n else 0.25
            parts = [self.inner]
            hole = self.holes.get(k)
            if hole and (k < self.n or self.to_roof):
                parts = sub(parts, hole)
            for i, p in enumerate(parts):
                if k == self.n and ceiling:
                    # the roof: dark on top, its own ceiling paint under it (2 cm in from the walls: no shared plane)
                    # (its top 1 cm under the walls' tops: a wall's top in another paint would share its plane)
                    rect(f"{self.id}_roof_{i}", p[0], p[1], p[2], p[3], zk - 0.07, zk - 0.01, "dark")
                    rect(f"{self.id}_ceiling_{i}", p[0] + 0.02, p[1] + 0.02, p[2] - 0.02, p[3] - 0.02, zk - th, zk - 0.06,
                         ceiling)
                    continue
                paint = "dark" if k == self.n else (finish or self.floor_paint)
                rect(f"{self.id}_{'roof' if k == self.n else f'floor{k}'}_{i}", p[0], p[1], p[2], p[3], zk - th, zk, paint)
        # the ground floor's finish (3.5 cm in: between the stairs' sides, 2 cm in, and the furniture, 5 cm in; a picture only: the ground under it is what players stand on) and a key light
        # in every storey
        ix0, iy0, ix1, iy1 = self.inner
        if finish:
            rect(f"{self.id}_finish", ix0 + 0.035, iy0 + 0.035, ix1 - 0.035, iy1 - 0.035, self.z - 0.01, self.z + 0.01,
                 finish, collides=False, track=False)
        if light:
            # one lamp every ~12 m down the long side, so a long hall is lit end to end
            long_x = ix1 - ix0 >= iy1 - iy0
            length, width = (ix1 - ix0, iy1 - iy0) if long_x else (iy1 - iy0, ix1 - ix0)
            n_l = max(1, round(length / 12.0))
            reach = min(max(length / n_l, width) * 1.1, 30.0)
            for k in range(self.n):
                zk = self.z + k * self.h
                for j in range(n_l):
                    a = (j + 0.5) / n_l
                    x, y = (ix0 + (ix1 - ix0) * a, (iy0 + iy1) / 2) if long_x else ((ix0 + ix1) / 2, iy0 + (iy1 - iy0) * a)
                    LIGHTS.append((x, y, zk + min(self.h - 0.7, 6.0), light, lux * 12.0, max(reach, 10.0)))
        for k, (r, z0, z1, rise) in enumerate(self.flights):
            stairs(f"{self.id}_stair{k}", r, z0, z1, rise)

    def climb(self):
        """Nav vias from the first door's inside up every flight to the top floor (or the roof)."""
        vias = []
        side = self.stair[0]
        for k, (r, z0, z1, rise) in enumerate(self.flights):
            cx, cy = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
            if rise == "n":
                a, b = (cx, r[1] - 0.9), (cx, r[3] + 0.7)
            elif rise == "s":
                a, b = (cx, r[3] + 0.9), (cx, r[1] - 0.7)
            elif rise == "e":
                a, b = (r[0] - 0.9, cy), (r[2] + 0.7, cy)
            else:
                a, b = (r[2] + 0.9, cy), (r[0] - 0.7, cy)
            if k == 0:
                nx, ny = {"w": (1, 0), "e": (-1, 0), "s": (0, 1), "n": (0, -1)}[side]
                vias.append((a[0] + 3.5 * nx, a[1] + 3.5 * ny))
            vias += [a, b]
        return vias


# Each building's own interior palette and key light (the coordinator's review: not the same dark blue everywhere):
# (ground floor finish paint, ceiling paint, light colour (linear rgb 0-1), strength (x12 = lux at 3 m, hung at most 6 m up; the
# harbour's shed lamps give 1400 lux on the floor)). By id prefix.
PALETTES = [
    ("sp_hostel", ("coral", "white", (1.0, 0.82, 0.6), 220.0)),
    ("sp_clinic", ("white", "white", (0.85, 0.95, 1.0), 260.0)),
    ("sp_school", ("wood", "sand", (1.0, 0.9, 0.7), 200.0)),
    ("sp_bakery", ("brick", "sand", (1.0, 0.75, 0.5), 200.0)),
    ("sp_shop", ("teal", "white", (0.9, 0.95, 1.0), 220.0)),
    ("sp_canteen", ("brick", "white", (1.0, 0.8, 0.55), 220.0)),
    ("sp_laundry", ("white", "white", (0.8, 0.9, 1.0), 220.0)),
    ("sp_", ("wood", "sand", (1.0, 0.86, 0.66), 200.0)),
    ("camp_canteen", ("brick", "wood", (1.0, 0.78, 0.5), 240.0)),
    ("camp_dorm", ("wood", "sand", (1.0, 0.85, 0.62), 200.0)),
    ("camp_wash", ("white", "white", (0.8, 0.92, 1.0), 200.0)),
    ("pw_hangar", (None, "white", (0.85, 0.92, 1.0), 600.0)),
    ("pw_office", ("teal", "white", (0.9, 0.95, 1.0), 220.0)),
    ("plant_hall", (None, "white", (1.0, 0.72, 0.45), 600.0)),
    ("ws_", ("sand", "white", (0.9, 0.95, 1.0), 200.0)),
    ("drop_car", ("sage", "white", (0.7, 0.9, 1.0), 160.0)),
    ("boss_bay", (None, None, None, 0.0)),
]
LIGHTS = []  # (x, y, z, (r, g, b), lux, range)


def palette(bid):
    for pre, pal in PALETTES:
        if bid.startswith(pre):
            return pal
    return ("wood", "white", (1.0, 0.88, 0.7), 200.0)


def sub(parts, hole):
    out = []
    hx0, hy0, hx1, hy1 = hole
    for x0, y0, x1, y1 in parts:
        if hx0 >= x1 or hx1 <= x0 or hy0 >= y1 or hy1 <= y0:
            out.append((x0, y0, x1, y1))
            continue
        if y0 < hy0:
            out.append((x0, y0, x1, hy0))
        if hy1 < y1:
            out.append((x0, hy1, x1, y1))
        a, b = max(y0, hy0), min(y1, hy1)
        if x0 < hx0:
            out.append((x0, a, hx0, b))
        if hx1 < x1:
            out.append((hx1, a, x1, b))
    return out


def stairs(id, r, z0, z1, rise, paint="metal"):
    x0, y0, x1, y1 = r
    yaw = {"e": 0.0, "n": 90.0, "w": 180.0, "s": 270.0}[rise]
    run = (x1 - x0) if rise in "ew" else (y1 - y0)
    wid = (y1 - y0) if rise in "ew" else (x1 - x0)
    n = max(2, min(64, round((z1 - z0) / STEP)))
    # 2 cm short of its lane on each side: its faces never share a plane edge-on with a wall's (no z-fighting)
    piece(id, "stairs", (x0 + x1) / 2, (y0 + y1) / 2, z0, run, wid - 0.04, z1 - z0, paint, yaw=yaw, steps=n)


# ------------------------------------------------------------------------------------------------ furniture and loot
FURN = {
    "desk": ((1.6, 0.8, 0.76), "wood"),
    "shelf": ((2.0, 0.5, 1.5), "metal"),
    "bunk": ((2.0, 0.9, 1.6), "wood"),
    "table": ((2.4, 1.0, 0.76), "wood"),
    "bench": ((2.4, 0.5, 0.45), "wood"),
    "crates": ((2.2, 1.5, 1.65), "wood"),
    "pallets": ((1.25, 1.05, 1.3), "wood"),
    "drums": ((1.2, 1.2, 1.05), "metal"),
    "gas_cage": ((1.6, 0.9, 1.95), "metal"),
    "vending": ((0.95, 0.8, 1.9), "coral"),
    "counter": ((3.0, 0.7, 1.05), "white"),
    "machine": ((3.0, 1.6, 1.8), "metal"),
    "lockers": ((2.0, 0.55, 1.95), "sage"),
    "sofa": ((2.0, 0.9, 0.8), "coral"),
    "reception": ((3.2, 0.8, 1.1), "wood"),
}


class Room:
    """One storey of a building: slots along its inner walls for furniture and containers."""

    def __init__(self, b, k, keep=()):
        self.b, self.k = b, k
        self.z = b.z + k * b.h
        self.keep = list(keep)
        z = self.z
        zone = b.stair_zone()
        if zone:
            self.keep.append((*zone, z - 0.2, z + b.h))
        for s, off, w in b.doors:
            if k == 0:
                o, i = b.door_points(s, off, 3.2)
                self.keep.append((min(o[0], i[0]) - w / 2 - 0.6, min(o[1], i[1]) - w / 2 - 0.6,
                                  max(o[0], i[0]) + w / 2 + 0.6, max(o[1], i[1]) + w / 2 + 0.6, z - 0.2, z + 3))
        for s, b0, b1, bz in b.big:
            if k == 0:
                x0, y0, x1, y1 = b.r
                if s in "sn":
                    yy = y0 if s == "s" else y1
                    self.keep.append((x0 + b0 - 1, yy - 6, x0 + b1 + 1, yy + 6, z - 0.2, z + 3))
                else:
                    xx = x0 if s == "w" else x1
                    self.keep.append((xx - 6, y0 + b0 - 1, xx + 6, y0 + b1 + 1, z - 0.2, z + 3))
        self.mine = []

    def place(self, side, at, size, gap=0.05):
        """A footprint (along, deep) against `side`'s inner face at `at` along it: its rect, or None when it is not free."""
        ix0, iy0, ix1, iy1 = self.b.inner
        al, dp = size
        if side == "s":
            r = (ix0 + at - al / 2, iy0 + gap, ix0 + at + al / 2, iy0 + gap + dp)
        elif side == "n":
            r = (ix0 + at - al / 2, iy1 - gap - dp, ix0 + at + al / 2, iy1 - gap)
        elif side == "w":
            r = (ix0 + gap, iy0 + at - al / 2, ix0 + gap + dp, iy0 + at + al / 2)
        else:
            r = (ix1 - gap - dp, iy0 + at - al / 2, ix1 - gap, iy0 + at + al / 2)
        if r[0] < ix0 or r[1] < iy0 or r[2] > ix1 or r[3] > iy1:
            return None
        box = (*r, self.z, self.z + 2.0)
        if overlaps(box, self.keep) or overlaps(box, self.mine, 0.15) or not free(box, 0.0):
            return None
        self.mine.append(box)
        return r

    def slots(self, size, step=None):
        ix0, iy0, ix1, iy1 = self.b.inner
        step = step or size[0] + 0.6
        out = []
        for side in "nsew":
            length = (ix1 - ix0) if side in "sn" else (iy1 - iy0)
            a = size[0] / 2 + 0.4
            while a < length - size[0] / 2 - 0.4:
                out.append((side, a))
                a += step
        return out

    def furnish(self, kind, n, tag):
        """Up to `n` of `kind` against the walls; returns their rects (for loose loot on top)."""
        (al, dp, h), paint = FURN[kind]
        got = []
        for side, a in self.slots((al, dp), al + 1.2):
            if len(got) >= n:
                break
            r = self.place(side, a, (al, dp))
            if r:
                i = len(got) + 1
                nm = f"{self.b.id}_f{self.k}_{kind}_{i}" if kind not in CATALOG else f"{self.b.id}_f{self.k}_{tag}{i}_{kind}"
                rect(nm, r[0], r[1], r[2], r[3], self.z, self.z + h, paint)
                got.append(r)
        return got

    def middle(self, unit, n, tag, along_x=None):
        """Up to `n` furniture groups in the room's open middle, in a grid. `unit`: "dining" (a table with a bench
        each side), "table", "sofa" or "desk"."""
        ix0, iy0, ix1, iy1 = self.b.inner
        ax = (ix1 - ix0) >= (iy1 - iy0) if along_x is None else along_x
        parts = {
            "dining": [("table", 0.0), ("bench", -0.95), ("bench", 0.95)],
            "table": [("table", 0.0)],
            "sofa": [("sofa", 0.0)],
            "desk": [("desk", 0.0)],
        }[unit]
        # candidate centres on a half-metre grid, nearest the room's middle first; a unit goes where it is clear of
        # the walls (1 m), the stairs and doors, and 1 m from every other piece (a walkway round each table)
        cands = []
        x = ix0 + 2.5
        while x < ix1 - 2.5:
            y = iy0 + 2.0
            while y < iy1 - 2.0:
                cands.append((abs(x - (ix0 + ix1) / 2) + abs(y - (iy0 + iy1) / 2), x, y))
                y += 0.5
            x += 0.5
        cands.sort()
        got = 0
        for _, cx, cy in cands:
            if got >= n:
                break
            rects = []
            for kind, off in parts:
                (fa, fd, fh), paint = FURN[kind]
                if ax:
                    rects.append((kind, (cx - fa / 2, cy + off - fd / 2, cx + fa / 2, cy + off + fd / 2), fh, paint))
                else:
                    rects.append((kind, (cx + off - fd / 2, cy - fa / 2, cx + off + fd / 2, cy + fa / 2), fh, paint))
            ok = all(r[0] > ix0 + 1.0 and r[1] > iy0 + 1.0 and r[2] < ix1 - 1.0 and r[3] < iy1 - 1.0
                     and not overlaps((*r, self.z, self.z + 2.0), self.keep)
                     and not overlaps((*r, self.z, self.z + 2.0), self.mine, 1.0)
                     and free((*r, self.z, self.z + 2.0), 0.3) for _, r, _, _ in rects)
            if not ok:
                continue
            got += 1
            for m, (kind, r, fh, paint) in enumerate(rects):
                # a dining bench is a plain seat (an id ending in `_bench` draws the harbour's park bench)
                nm = f"{self.b.id}_f{self.k}_{tag}{got}_{m}_{'seat' if kind == 'bench' else kind}"
                rect(nm, r[0], r[1], r[2], r[3], self.z, self.z + fh, paint)
                self.mine.append((*r, self.z, self.z + 2.0))
        return got

    def container(self, id, choices, grp=None, empty=None, chance=None, mode=None):
        half = foot(choices)
        size = (2 * half, 2 * half)
        for side, a in self.slots(size, 1.1):
            r = self.place(side, a, size, gap=0.08)
            if r:
                x, y = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
                yaw = {"s": 90.0, "n": 270.0, "w": 0.0, "e": 180.0}[side]
                box(id, x, y, self.z, yaw, choices, group=grp, empty=empty, chance=chance, mode=mode)
                SPOTS.append((x, y, self.z, half))
                return True
        print("no room for", id)
        return False

    def ground(self, id, chance=None):
        ix0, iy0, ix1, iy1 = self.b.inner
        for fx in (0.5, 0.35, 0.65, 0.3, 0.7):
            for fy in (0.5, 0.4, 0.6, 0.3, 0.7):
                x, y = ix0 + (ix1 - ix0) * fx, iy0 + (iy1 - iy0) * fy
                r = (x - 0.4, y - 0.4, x + 0.4, y + 0.4, self.z, self.z + 1.8)
                if not overlaps(r, self.keep) and not overlaps(r, self.mine) and free(r):
                    self.mine.append(r)
                    loose(id, x, y, self.z, "ground", spread=0.4, chance=chance)
                    return
        print("no floor for", id)


# (drums: the catalog prop's lid fights its rim at some spots, so drum stacks are drawn as plain shapes)
CATALOG = {"crates", "pallets", "gas_cage", "vending"}


def on_top(id, r, z, table, chance=None):
    x, y = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
    loose(id, x, y, z, table, spread=0.2, chance=chance)


# ------------------------------------------------------------------------------------------------ nav
NODES = {}  # id -> (x, y, z, kind)
EDGES = []  # (from, to, vias, cover)


def node(id, x, y, z, kind=""):
    NODES[id] = (x, y, z, kind)


def edge(a, b, vias=(), cover=True):
    EDGES.append((a, b, list(vias), cover))


HOLLOW = []
BUILDINGS = []


def hollow(r):
    HOLLOW.append(r)
    cx, cy = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
    EXIST[:] = [q for q in EXIST if not (q[0] <= cx <= q[2] and q[1] <= cy <= q[3] and q[2] - q[0] < 200)]

# ================================================================================================ SPINDLE (L1-L2)
section("SPINDLE's enterable blocks (the fill pass): crew lockers, duffels, crates and loose loot in their rooms")
SP_PAINT = ["coral", "sage", "sand", "teal"]
SP_PICK = {
    (208.0, 166.0): ("hostel", "e"), (208.0, 194.0): ("shop_w", "e"), (300.0, 166.0): ("school", "w"),
    (300.0, 194.0): ("shop_e", "w"), (236.0, 138.0): ("depot_house", "n"), (264.0, 138.0): ("bakery", "n"),
    (236.0, 222.0): ("flats_nw", "s"), (264.0, 222.0): ("flats_ne", "s"), (328.0, 138.0): ("canteen_s", "n"),
    (356.0, 138.0): ("laundry", "n"), (328.0, 166.0): ("clinic", "s"), (384.0, 222.0): ("rim_flats", "e"),
}
sp_n = 0
for (r, h, colour) in BLOCKS:
    key = (r[0], r[1])
    if key not in SP_PICK:
        continue
    name, face = SP_PICK[key]
    clinic = name == "clinic"
    storeys = 2 if h <= 7.0 else 3
    x0, y0, x1, y1 = r
    w, d = x1 - x0, y1 - y0
    # doors: the street face's middle and one more on the opposite side (the clinic's west wall has its stair)
    opp = {"n": "s", "s": "n", "e": "w", "w": "e"}[face]
    doors = [(face, (w if face in "sn" else d) / 2, 2.0)]
    if not clinic:
        doors.append((opp, (w if opp in "sn" else d) / 2 + 3.0, 1.6))
    # the stair along a long wall without a door (west or east), running north from near the south corner
    stair_side = "e" if clinic else ("s" if face in "ew" else "w")
    top = LOWER_Z + storeys * 3.5
    b = Building(f"sp_{name}", x0, y0, x1, y1, LOWER_Z, storeys, 3.5, SP_PAINT[colour], doors, (stair_side, 2.0),
                 roof_walk=True, stair_to_roof=not clinic, floor_paint="wood",
                 cuts=[("w", 8.0, 14.0, top, top + 1.0)] if clinic else ())
    hollow(r)
    BUILDINGS.append(b)
    b.emit()
    sp_n += 1
    # its rooms
    for k in range(storeys):
        room = Room(b, k)
        if clinic:
            if k == 0:
                group("clinic_meds", 2, 4)
                for i in range(4):
                    room.container(f"clinic_med_{i + 1}", {"med_case": 3, "cooler": 1}, grp="clinic_meds", empty=0.3)
                for i, s in enumerate(room.furnish("bunk", 2, "b")):
                    on_top(f"clinic_bed_{i + 1}", s, room.z + 1.6, "shelf", chance=0.5)
                room.furnish("reception", 1, "r")
                room.furnish("bench", 2, "w")
            else:
                room.container("clinic_cabinet", {"filing_cabinet": 2, "med_case": 1}, empty=0.4)
                for i, s in enumerate(room.furnish("desk", 2, "d")):
                    on_top(f"clinic_desk_{i + 1}", s, room.z + 0.76, "desk", chance=0.7)
                room.ground("clinic_ground_1", chance=0.6)
            continue
        if k == 0:
            room.furnish("reception", 1, "r")
            room.furnish("shelf", 3, "s")
            room.container(f"sp_{name}_crate", {"supply_crate": 2, "duffel": 2, "ammo_box": 1, "none": 2})
            room.middle("dining" if name in ("canteen_s", "bakery", "hostel") else "table", 3, "m")
            room.furnish("sofa", 1, "o")
            room.ground(f"sp_{name}_ground_0", chance=0.7)
        else:
            beds = room.furnish("bunk", 3, "b")
            room.furnish("desk", 1, "d")
            room.furnish("lockers", 1, "l")
            room.middle("table", 2, "m")
            if k == 1:
                room.container(f"sp_{name}_locker", {"locker": 3, "duffel": 2, "none": 1}, empty=0.4)
            else:
                room.container(f"sp_{name}_bag", {"duffel": 2, "backpack": 2, "none": 1})
            for i, s in enumerate(beds[:1]):
                on_top(f"sp_{name}_bed_{k}", s, room.z + 1.6, "shelf", chance=0.5)
            room.ground(f"sp_{name}_ground_{k}", chance=0.5)
    # nav: in by the street door and up to the top
    o, i = b.door_points(face, doors[0][1])
    node(f"sp_{name}_out", o[0], o[1], LOWER_Z)
    zt = b.top if b.to_roof else b.z + (b.n - 1) * b.h
    tx, ty = b.climb()[-1]
    node(f"sp_{name}_top", tx, ty, zt)
    edge(f"sp_{name}_out", f"sp_{name}_top", [i] + b.climb()[:-1], cover=False)

# the market square: stalls with awnings, a bus shelter, vans parked along the streets
section("Spindle's streets: bags and loose loot by the stalls and the vans")
STALLS = [(244.0, 172.0), (244.0, 188.0), (276.0, 178.0), (276.0, 200.0), (254.0, 204.0)]
for i, (x, y) in enumerate(STALLS):
    r = (x - 1.5, y - 0.8, x + 1.5, y + 0.8, LOWER_Z, LOWER_Z + 1.0)
    if not free(r, 0.4):
        print("stall", i, "blocked")
        continue
    rect(f"sp_market_stall_{i + 1}", r[0], r[1], r[2], r[3], LOWER_Z, LOWER_Z + 1.0, "wood")
    rect(f"sp_market_awning_{i + 1}", x - 1.7, y - 1.1, x + 1.7, y + 1.1, LOWER_Z + 2.3, LOWER_Z + 2.4,
         ["teal", "coral", "accent"][i % 3], collides=False)
    loose(f"market_stall_{i + 1}", x, y, LOWER_Z + 1.0, "shelf", count=(1, 1), spread=0.3, chance=0.6)
VANS = [(214.0, 154.3, 0.0), (290.0, 154.3, 0.0), (345.0, 163.7, 180.0), (392.0, 154.3, 0.0), (231.0, 128.0, 90.0),
        (203.0, 215.0, 90.0), (351.0, 243.0, 270.0), (291.0, 240.0, 90.0), (259.0, 236.0, 270.0)]
for i, (x, y, yaw) in enumerate(VANS):
    dx, dy = (5.2, 2.1)
    x0, y0, x1, y1 = aabb(x, y, dx, dy, yaw)
    if not free((x0, y0, x1, y1, LOWER_Z, LOWER_Z + 2.6), 0.6):
        print("van", i, "blocked")
        continue
    piece(f"sp_street_{i + 1}_service_van", "box", x, y, LOWER_Z, dx, dy, 2.55, "white", yaw=yaw)
for i, (x, y, yaw) in enumerate([(251.0, 159.0 + 4.3, 0.0), (323.0, 210.0, 90.0)]):
    x0, y0, x1, y1 = aabb(x, y, 4.2, 1.7, yaw)
    if free((x0, y0, x1, y1, LOWER_Z, LOWER_Z + 2.7), 0.3):
        piece(f"sp_shelter_{i + 1}_bus_shelter", "box", x, y, LOWER_Z, 4.2, 1.7, 2.65, "sheet", yaw=yaw)

# ================================================================================================ THE POD WORKS (L3)
section("THE POD WORKS (the fill pass): the hangar's floor, galleries, the half-built car, its offices")
hollow((690.0, 150.0, 870.0, 270.0))
pw = Building("pw_hangar", 690, 150, 870, 270, 0.0, 1, 28.0, "teal", doors=[("e", 30.0, 3.0)], stair=None,
              windows=False, big=[("n", 75, 95, 12.0), ("s", 75, 95, 12.0), ("w", 40, 60, 10.0)], t=0.6)
pw.emit()
# high windows: a band of openings at 18..22 (light in; cut as separate holes would double the walls, so the band is
# the roof's edge: the roof stands on posts over a 1 m gap all round)
BUILDINGS.append(pw)
# galleries at +10 along the north and south walls, with stairs at their west ends and rails
for side, gy0, gy1, sy0, sy1 in [("n", 265.4, 269.4, 261.4, 265.4), ("s", 150.6, 154.6, 154.6, 158.6)]:
    rect(f"pw_gallery_{side}", 700.0, gy0, 834.0, gy1, 9.7, 10.0, "metal")
    stairs(f"pw_gallery_{side}_stair", (700.0, sy0, 716.0, sy1), 0.0, 10.0, "e")
    ry = gy0 if side == "n" else gy1 - 0.1
    rect(f"pw_gallery_{side}_rail", 718.0, ry, 834.0, ry + 0.1, 10.0, 11.1, "metal")
    for x in [x for x in range(720, 834, 20) if not 762 <= x <= 788]:  # (clear of the big doors)
        rect(f"pw_gallery_{side}_post_{x}", x, gy0 + 1.5, x + 0.5, gy0 + 2.0, 0.0, 9.7, "dark") if side == "n" else \
            rect(f"pw_gallery_{side}_post_{x}", x, gy1 - 2.0, x + 0.5, gy1 - 1.5, 0.0, 9.7, "dark")
# the offices in the north-east corner: two floors and a roof to stand on
pwo = Building("pw_office", 838.0, 238.0, 869.35, 269.35, 0.0, 2, 4.0, "white", [("w", 12.0, 2.0), ("s", 10.0, 2.0)],
               ("e", 2.0), roof_walk=True)
pwo.emit()
BUILDINGS.append(pwo)
group("pw_lockers", 2, 4)
for k in range(2):
    room = Room(pwo, k)
    for i, s in enumerate(room.furnish("desk", 3, "d")):
        on_top(f"pw_office_desk_{k}_{i + 1}", s, room.z + 0.76, "desk", chance=0.6)
    for i in range(2):
        room.container(f"pw_locker_{k}_{i + 1}", {"locker": 1}, grp="pw_lockers", empty=0.35)
    if k == 1:
        room.container("pw_office_case", {"weapon_case": 2, "secure_safe": 1, "none": 1}, mode="extraction")
    room.furnish("shelf", 2, "s")
node("pw_office_out", 836.0 - 2.0, 250.0, 0.0)
tx, ty = pwo.climb()[-1]
node("pw_office_top", tx, ty, pwo.top)
edge("pw_office_out", "pw_office_top", [pwo.door_points("w", 12.0)[1]] + pwo.climb()[:-1], cover=False)
# the half-built climber car on its stands: a lower deck at 4.4 on four stands, an upper deck at 8.4 on corner posts,
# a stair up to the lower deck and one inside the cage to the upper
CX0, CY0, CX1, CY1 = 772.0, 202.0, 790.0, 216.0
for (x, y) in [(CX0, CY0), (CX1 - 1, CY0), (CX1 - 1, CY1 - 1), (CX0, CY1 - 1)]:
    rect(f"pw_car_stand_{int(x)}_{int(y)}", x, y, x + 1, y + 1, 0.0, 4.0, "dark")
rect("pw_car_deck", CX0, CY0, CX1, CY1, 4.0, 4.4, "accent")
for (x, y) in [(CX0, CY0), (CX1 - 0.5, CY0), (CX1 - 0.5, CY1 - 0.5), (CX0, CY1 - 0.5)]:
    rect(f"pw_car_post_{int(x)}_{int(y)}", x, y, x + 0.5, y + 0.5, 4.4, 8.0, "accent")
for i, p in enumerate(sub([(CX0, CY0, CX1, CY1)], (783.0, 211.0, 789.5, 213.5))):
    rect(f"pw_car_roof_{i}", p[0], p[1], p[2], p[3], 8.0, 8.4, "accent")
stairs("pw_car_stair_up", (764.6, 207.8, 772.0, 210.2), 0.0, 4.4, "e")
stairs("pw_car_stair_in", (783.0, 211.0, 789.5, 213.5), 4.4, 8.4, "w")
for i, (a, b2) in enumerate([(CX0 + 0.5, 778.0), (781.0, CX1 - 0.5)]):
    rect(f"pw_car_panel_s{i}", a, CY0, b2, CY0 + 0.1, 4.4, 5.5, "white")
    rect(f"pw_car_panel_n{i}", a, CY1 - 0.1, b2, CY1, 4.4, 5.5, "white")
node("pw_floor", 750.0, 209.0, 0.0)
node("pw_car_top", 782.0, 206.0, 8.4)
edge("pw_floor", "pw_car_top", [(762.5, 209.0), (773.5, 209.0), (789.6, 209.0), (789.6, 212.25), (782.0, 212.25)],
     cover=False)
# jigs, crates and pods on the floor
section("The Pod Works' floor: crates, ammo, a medical case, cargo pods and the pod jigs")
group("pw_floor_crates", 3, 5)
FLOOR = Building("pw_floorplan", 690, 150, 870, 270, 0.0, 1, 28.0, "teal", [], None, t=0.6)
froom = Room(FLOOR, 0, keep=[(700, 150.6, 718, 159.2, -1, 11), (700, 261, 718, 269.4, -1, 11),
                             (762, 200, 792, 218, -1, 9), (836, 236, 870, 270, -1, 9), (690, 182, 700, 218, -1, 9),
                             (755, 150, 795, 160, -1, 9), (755, 260, 795, 270, -1, 9), (860, 175, 870, 185, -1, 4)])
for i in range(6):
    froom.container(f"pw_crate_{i + 1}", {"supply_crate": 3, "ammo_box": 2, "gang_box": 1}, grp="pw_floor_crates")
froom.container("pw_med", {"med_case": 2, "none": 1})
froom.container("pw_duffel", {"duffel": 2, "none": 1})
froom.container("pw_weapon", {"weapon_case": 1, "none": 1})
for i, (x, y) in enumerate([(730.0, 190.0), (730.0, 230.0), (820.0, 190.0), (820.0, 230.0)]):
    piece(f"pw_jig_{i + 1}", "cylinder", x, y, 0.0, 2.6, 2.6, 2.6 * (1 + i % 2), "white", sides=6)
    box(f"pw_pod_{i + 1}", x + 3.2, y, 0.0, 0.0, {"climber_pod": 1}, group="pw_pods", empty=0.3)
    SPOTS.append((x + 3.2, y, 0.0, foot({"climber_pod": 1})))
group("pw_pods", 2, 3)
for i, (x, y) in enumerate([(745.0, 175.0), (805.0, 245.0), (805.0, 175.0), (745.0, 245.0), (760.0, 228.0),
                            (800.0, 195.0)]):
    loose(f"pw_ground_{i + 1}", x, y, 0.0, "ground", spread=0.5, chance=0.7)
    SPOTS.append((x, y, 0.0, 0.3))
for i, (x, y, kind) in enumerate([(750.0, 190.0, "crates"), (750.0, 232.0, "pallets"), (812.0, 210.0, "pallets"),
                                  (795.0, 238.0, "crates"), (735.0, 210.0, "gas_cage")]):
    (al, dp, h), paint = FURN[kind]
    if free((x - al / 2, y - dp / 2, x + al / 2, y + dp / 2, 0, h), 0.5):
        rect(f"pw_cover_{i + 1}_{kind}", x - al / 2, y - dp / 2, x + al / 2, y + dp / 2, 0.0, h, paint)
node("pw_n_door", 780.0, 274.0, 0.0)
node("pw_s_door", 780.0, 146.0, 0.0)
edge("pw_s_door", "pw_floor", [(780.0, 158.0), (755.0, 170.0)], cover=False)
edge("pw_n_door", "pw_floor", [(780.0, 262.0), (755.0, 245.0)], cover=False)
edge("pw_floor", "pw_office_out", [(800.0, 225.0)], cover=False)
node("pw_gallery_n", 730.0, 267.4, 10.0)
edge("pw_floor", "pw_gallery_n", [(698.5, 240.0), (699.0, 263.4), (715.6, 263.4), (715.6, 267.4)], cover=False)

# ================================================================================================ THE POWER PLANT (L3)
section("THE POWER PLANT (the fill pass): the turbine hall's floor and gallery, cell racks, the roof")
hollow((700.0, 640.0, 800.0, 700.0))
tb = Building("plant_hall", 700, 640, 800, 700, 0.0, 1, 20.0, "concrete", doors=[("w", 30.0, 2.4), ("e", 50.0, 2.4)],
              stair=None, windows=False, big=[("s", 40, 52, 6.0)], roof_walk=True, t=0.5,
              cuts=[("e", 37.0, 40.0, 20.0, 21.0)])
tb.emit()
BUILDINGS.append(tb)
# the turbines (machines down the middle), the gallery at +8 along the north wall and its stair
for i, x in enumerate([712.0, 740.0, 768.0]):
    rect(f"plant_turbine_{i + 1}", x, 664.0, x + 18.0, 672.0, 0.0, 5.0, "sage")
    rect(f"plant_turbine_{i + 1}_cap", x + 6.0, 665.5, x + 12.0, 670.5, 5.0, 7.0, "accent")
rect("plant_gallery", 702.0, 695.5, 798.0, 699.5, 7.7, 8.0, "metal")
stairs("plant_gallery_stair", (783.0, 691.5, 796.0, 695.5), 0.0, 8.0, "e")
rect("plant_gallery_rail", 702.0, 695.5, 781.0, 695.6, 8.0, 9.1, "metal")
# the outside stair up the east wall to the roof: two flights and their landings
stairs("plant_roof_stair_1", (800.4, 642.0, 803.0, 658.0), 0.0, 10.0, "n")
rect("plant_roof_landing_1", 800.4, 658.0, 803.0, 661.0, 0.0, 10.0, "concrete")
stairs("plant_roof_stair_2", (800.4, 661.0, 803.0, 677.0), 10.0, 20.0, "n")
rect("plant_roof_landing_2", 800.4, 677.0, 803.0, 680.0, 0.0, 20.0, "concrete")
pr = Room(tb, 0, keep=[(780, 690, 800, 700, -1, 9), (700, 662, 800, 674, -1, 9), (698, 665, 712, 675, -1, 4),
                       (788, 655, 800, 665, -1, 4), (738, 640, 754, 652, -1, 7)])
group("plant_cells", 2, 4)
for i in range(4):
    pr.container(f"plant_cell_{i + 1}", {"cell_locker": 1}, grp="plant_cells", empty=0.3)
for i in range(3):
    pr.container(f"plant_crate_{i + 1}", {"supply_crate": 2, "ammo_box": 1, "gang_box": 1})
pr.container("plant_med", {"med_case": 2, "none": 1})
pr.container("plant_weapon", {"weapon_case": 1, "none": 2}, mode="extraction")
for i, s in enumerate(pr.furnish("shelf", 3, "s")):
    on_top(f"plant_shelf_{i + 1}", s, 1.5, "shelf", chance=0.6)
for i in range(3):
    pr.ground(f"plant_ground_{i + 1}", chance=0.6)
box("plant_gallery_ammo", 740.0, 697.5, 8.0, 270.0, {"ammo_box": 2, "none": 1})
SPOTS.append((740.0, 697.5, 8.0, 0.5))
node("plant_w_door", 697.0, 670.0, 0.0)
node("plant_floor", 750.0, 680.0, 0.0)
node("plant_roof", 790.0, 690.0, 20.0)
edge("plant_w_door", "plant_floor", [(703.0, 670.0), (710.0, 680.0)], cover=False)
edge("plant_floor", "plant_roof", [(790.0, 685.0), (797.5, 690.0), (804.5, 690.0), (804.5, 639.5), (801.7, 639.5),
                                   (801.7, 659.5), (801.7, 678.5), (797.0, 678.5)], cover=False)
# the parapet's gap at the stair's head (the roof's east edge)
# (cut by a big opening in the wall: the hall's east wall has one at 37..40 from 20 up: done below)
# the transformer yard south of the hall: substations in a fenced yard with a gate gap
for i, x in enumerate([722.0, 732.0, 760.0, 770.0]):
    piece(f"plant_yard_{i + 1}_substation", "box", x, 624.0, 0.0, 2.6, 1.6, 2.35, "sage")
for i, (x0, y0, x1, y1) in enumerate([(716.0, 616.0, 776.0, 616.1), (716.0, 616.1, 716.1, 632.0),
                                      (775.9, 616.1, 776.0, 632.0), (716.1, 631.9, 740.0, 632.0),
                                      (748.0, 631.9, 775.9, 632.0)]):
    rect(f"plant_yard_fence_{i + 1}", x0, y0, x1, y1, 0.0, 2.2, "sheet")
box("plant_yard_cage", 745.0, 620.0, 0.0, 90.0, {"ewaste_cage": 1, "none": 1})
SPOTS.append((745.0, 620.0, 0.0, 1.0))
# the Lamp House's disc: the emitter ring (four low arcs round extract X2) and crates
# (the south arc in two, the way from the stair's head to the extract between them)
for i, (dx, dy, w, d) in enumerate([(0, 9, 8, 0.6), (-6.5, -9, 3, 0.6), (6.5, -9, 3, 0.6), (9, 0, 0.6, 8),
                                    (-9, 0, 0.6, 8)]):
    rect(f"lamp_ring_{i + 1}", 830 + dx - w / 2, 730 + dy - d / 2, 830 + dx + w / 2, 730 + dy + d / 2, 16.0, 17.1,
         "accent")
for i, (x, y) in enumerate([(818.0, 722.0), (842.0, 738.0)]):
    piece(f"lamp_cover_{i + 1}_crates", "box", x, y, 16.0, 2.2, 1.5, 1.65, "wood")

# ================================================================================================ THE CREW CAMP (L1)
section("THE CREW CAMP (the fill pass): the dormitories' crew lockers, the canteen's tables, the wash-houses")
hollow((165.0, 685.0, 205.0, 700.0))
ct = Building("camp_canteen", 165, 685, 205, 700, 0.0, 1, 5.0, "sand", [("s", 10.0, 2.4), ("e", 7.5, 2.0)], None)
ct.emit()
BUILDINGS.append(ct)
cr = Room(ct, 0)
cr.furnish("counter", 3, "c")
cr.container("camp_canteen_cooler_2", {"cooler": 2, "med_case": 1, "none": 1})
for i, s in enumerate(cr.furnish("table", 2, "t")):
    on_top(f"camp_canteen_table_{i + 1}", s, 0.76, "desk", chance=0.6)
cr.middle("dining", 12, "m")
cr.furnish("vending", 2, "v")
group("camp_dorm_lockers", 4, 6)
for name, (x0, y0, x1, y1), doors in [("dorm_w", (165.0, 708.0, 197.0, 720.0), [("s", 16.0, 2.0), ("n", 10.0, 1.6)]),
                                      ("dorm_e", (210.0, 708.0, 242.0, 720.0), [("s", 16.0, 2.0), ("n", 22.0, 1.6)])]:
    b = Building(f"camp_{name}", x0, y0, x1, y1, 0.0, 2, 3.2, "wood", doors, ("e", 2.0), roof_walk=False)
    b.emit()
    BUILDINGS.append(b)
    for k in range(2):
        room = Room(b, k)
        beds = room.furnish("bunk", 8, "b")
        room.furnish("lockers", 2, "l")
        room.middle("dining" if k == 0 else "table", 2, "m")
        for i in range(2 if k == 0 else 1):
            room.container(f"camp_{name}_locker_{k}_{i + 1}", {"locker": 1}, grp="camp_dorm_lockers", empty=0.35)
        room.container(f"camp_{name}_bag_{k}", {"duffel": 2, "backpack": 2, "none": 1})
        for i, s in enumerate(beds[:2]):
            on_top(f"camp_{name}_bunk_{k}_{i + 1}", s, room.z + 1.6, "shelf", chance=0.4)
        room.ground(f"camp_{name}_ground_{k}", chance=0.6)
    o, i = b.door_points("s", 16.0)
    node(f"camp_{name}_out", o[0], o[1], 0.0)
    tx, ty = b.climb()[-1]
    node(f"camp_{name}_top", tx, ty, b.z + b.h)
    edge(f"camp_{name}_out", f"camp_{name}_top", [i] + b.climb()[:-1], cover=False)
for name, (x0, y0) in [("wash_w", (150.0, 650.0)), ("wash_e", (280.0, 600.0))]:
    b = Building(f"camp_{name}", x0, y0, x0 + 8.0, y0 + 6.0, 0.0, 1, 3.0, "white", [("e", 3.0, 1.6)], None)
    b.emit()
    BUILDINGS.append(b)
    room = Room(b, 0)
    room.furnish("shelf", 1, "s")
    room.container(f"camp_{name}_crate", {"supply_crate": 1, "med_case": 1, "none": 1})
loose("camp_ground_2", 240.0, 650.0, 0.0, "ground", spread=0.5)
loose("camp_ground_3", 200.0, 600.0, 0.0, "ground", spread=0.5, chance=0.7)
SPOTS += [(240.0, 650.0, 0.0, 0.3), (200.0, 600.0, 0.0, 0.3)]

# ================================================================================================ THE WEATHER STATION (L2)
section("THE WEATHER STATION and the balloon shed (the fill pass)")
BLUFF = (100.0, 745.0, 165.0, 800.0)
rect("ws_bluff", *BLUFF, 0.0, 10.0, "sand")
piece("ws_road", "ramp", 169.0, 770.0, 0.0, 40.0, 8.0, 10.0, "concrete", yaw=90.0)
rect("ws_road_top", 165.0, 790.0, 173.0, 800.0, 0.0, 10.0, "sand")
ws = Building("ws_station", 112.0, 772.0, 130.0, 784.0, 10.0, 2, 3.5, "white", [("e", 6.0, 2.0)], ("w", 2.0),
              roof_walk=True)
ws.emit()
BUILDINGS.append(ws)
for k in range(2):
    room = Room(ws, k)
    for i, s in enumerate(room.furnish("desk", 2, "d")):
        on_top(f"ws_desk_{k}_{i + 1}", s, room.z + 0.76, "desk", chance=0.6)
    if k == 0:
        room.container("ws_crate", {"supply_crate": 2, "ammo_box": 2})
        room.container("ws_cells", {"cell_locker": 1, "none": 1})
    else:
        room.container("ws_ammo", {"ammo_box": 2, "med_case": 1})
        room.ground("ws_ground_1", chance=0.6)
# the mast: four legs round two flights to the deck at +22
for i, (x, y) in enumerate([(138.0, 746.0), (149.4, 746.0), (138.0, 763.4), (149.4, 763.4)]):
    rect(f"ws_mast_leg_{i + 1}", x, y, x + 0.6, y + 0.6, 10.0, 24.0, "accent")
stairs("ws_mast_stair_1", (142.0, 752.4, 143.3, 762.0), 10.0, 16.0, "n")
rect("ws_mast_landing", 142.0, 762.0, 144.6, 764.0, 10.0, 16.0, "metal")
stairs("ws_mast_stair_2", (143.3, 752.4, 144.6, 762.0), 16.0, 22.0, "s")
rect("ws_mast_deck", 138.0, 746.0, 150.0, 752.4, 21.7, 22.0, "metal")
for i, r in enumerate([(138.0, 746.0, 150.0, 746.1), (138.0, 746.1, 138.1, 752.4), (149.9, 746.1, 150.0, 752.4)]):
    rect(f"ws_mast_rail_{i + 1}", *r, 22.0, 23.1, "metal")
piece("ws_radar", "cylinder", 125.0, 755.0, 10.0, 5.0, 5.0, 4.0, "white", sides=12)
box("ws_mast_case", 144.0, 749.0, 22.0, 90.0, {"ammo_box": 2, "med_case": 1})
SPOTS.append((144.0, 749.0, 22.0, 0.5))
loose("ws_ground_2", 135.0, 790.0, 10.0, "ground", spread=0.5, chance=0.7)
loose("ws_ground_3", 158.0, 760.0, 10.0, "ground", spread=0.5, chance=0.7)
# the balloon shed at X4: open east side, the tethered balloon over it (a picture only)
bs = Building("ws_balloon_shed", 82.0, 812.0, 102.0, 832.0, 0.0, 1, 8.0, "white", [], None, windows=False,
              big=[("e", 3.0, 17.0, 7.0)])
bs.emit()
BUILDINGS.append(bs)
# the tether's winch drum, its motor, gas cages and crates
piece("ws_winch_drum", "cylinder", 89.0, 822.0, 0.0, 4.0, 4.0, 2.6, "accent", sides=12)
rect("ws_winch_motor", 84.0, 819.5, 86.4, 824.5, 0.0, 1.6, "metal")
for i, (x, y) in enumerate([(86.0, 814.5), (90.0, 814.5)]):
    piece(f"ws_shed_{i + 1}_gas_cage", "box", x, y, 0.0, 1.6, 0.9, 1.95, "metal")
piece("ws_shed_1_crates", "box", 86.0, 829.4, 0.0, 2.2, 1.5, 1.65, "wood")
piece("ws_balloon", "cylinder", 92.0, 822.0, 24.0, 12.0, 12.0, 9.0, "white", sides=16, collides=False)
piece("ws_balloon_tether", "box", 92.0, 822.0, 8.0, 0.2, 0.2, 16.0, "dark", collides=False)
node("ws_road_foot", 169.0, 745.0, 0.0)
node("ws_top", 160.0, 795.0, 10.0)
edge("ws_road_foot", "ws_top", [(169.0, 788.0), (169.0, 795.0)], cover=False)
node("ws_station_top", *ws.climb()[-1], ws.top)
edge("ws_top", "ws_station_top", [(134.0, 778.0), ws.door_points("e", 6.0)[1]] + ws.climb()[:-1], cover=False)
node("ws_deck", 144.0, 749.5, 22.0)
edge("ws_top", "ws_deck", [(152.0, 795.0), (152.0, 750.5), (142.65, 750.5), (142.65, 762.9), (143.95, 762.9),
                           (143.95, 751.6)], cover=False)

# ================================================================================================ THE DROP (L3)
section("THE DROP (the fill pass): Car Six, the ribbon's folds, the burst pods, the CAR RECORDER")
DZ = LOWER_Z
car = Building("drop_car", 88.0, 102.0, 104.0, 112.0, DZ, 2, 3.5, "accent",
               [("s", 4.0, 3.0), ("n", 6.0, 3.0), ("w", 5.0, 2.4)], ("e", 1.7), windows=True)
car.emit()
BUILDINGS.append(car)
for k in range(2):
    room = Room(car, k)
    if k == 0:
        room.container("drop_recorder", {"drop_cache": 1}, mode="extraction")
        room.container("drop_crate", {"supply_crate": 2, "gang_box": 1})
        room.ground("drop_ground_1")
    else:
        room.container("drop_duffel", {"duffel": 2, "backpack": 1})
        room.container("drop_ammo", {"ammo_box": 2, "med_case": 1})
        room.ground("drop_ground_2", chance=0.7)
for i, a in enumerate(range(0, 360, 60)):
    rad = math.radians(a + 15)
    x, y = 96.0 + 17.0 * math.cos(rad), 107.0 + 15.0 * math.sin(rad)
    if x < 4 or y < 4 or a == 180:  # 180: the gap the way in from the west comes through
        continue
    piece(f"drop_ribbon_{i + 1}", "wall", x, y, DZ, 11.0, 0.8, 4.0, "white", yaw=a + 105.0)
for i, (x, y, kind) in enumerate([(76.0, 96.0, "duffel"), (116.0, 118.0, "supply_crate"), (80.0, 122.0, "backpack")]):
    box(f"drop_scatter_{i + 1}", x, y, DZ, 0.0, {kind: 1, "none": 1})
    SPOTS.append((x, y, DZ, foot({kind: 1})))
for i, (x, y) in enumerate([(110.0, 96.0), (72.0, 112.0)]):
    piece(f"drop_pod_{i + 1}", "cylinder", x, y, DZ, 2.6, 2.6, 2.6, "white", sides=6)
    box(f"drop_pod_loot_{i + 1}", x, y - 2.6, DZ, 270.0, {"climber_pod": 1})
    SPOTS.append((x, y - 2.6, DZ, foot({"climber_pod": 1})))
for i, (x, y) in enumerate([(98.0, 90.0), (74.0, 121.0), (112.0, 108.0), (66.0, 104.0)]):
    loose(f"drop_ground_{i + 3}", x, y, DZ, "ground", spread=0.5, chance=0.7)
    SPOTS.append((x, y, DZ, 0.3))
o, i = car.door_points("s", 4.0)
node("drop_out", o[0], o[1] - 2.0, DZ)
node("drop_upper", *car.climb()[-1], car.z + car.h)
edge("drop_out", "drop_upper", [i] + car.climb()[:-1], cover=False)

# ================================================================================================ THE YARDS (L2)
section("THE YARDS' east (the fill pass): the transfer shed, more pods and crates")
SH = (835.0, 452.0, 885.0, 482.0)
for x in [835.0, 847.0, 859.0, 871.0, 884.4]:
    for y in [452.0, 481.4]:
        rect(f"yd_shed_post_{int(x)}_{int(y)}", x, y, x + 0.6, y + 0.6, 0.0, 5.0 if True else 0, "dark")
        rect(f"yd_shed_post2_{int(x)}_{int(y)}", x, y, x + 0.6, y + 0.6, 5.0, 10.0, "dark")
hole = (836.0, 454.0, 844.5, 456.4)
for i, p in enumerate(sub([SH], hole)):
    rect(f"yd_shed_floor_{i}", p[0], p[1], p[2], p[3], 4.75, 5.0, "concrete")
rect("yd_shed_roof", SH[0], SH[1], SH[2], SH[3], 10.0, 10.3, "sheet")
stairs("yd_shed_stair", (836.0, 454.0, 844.5, 456.4), 0.0, 5.0, "e")
for i, (x0, y0, x1, y1) in enumerate([(835.6, 481.9, 884.4, 482.0), (835.6, 452.0, 884.4, 452.1)]):
    rect(f"yd_shed_rail_{i + 1}", x0, y0, x1, y1, 5.0, 6.1, "metal")
shed = Building("yd_shedplan", *SH, 0.0, 2, 5.0, "dark", [], None, t=0.0)
for k in range(2):
    room = Room(shed, k, keep=[(834, 452, 848, 459, -1, 11)])
    room.container(f"yd_shed_crate_{k}", {"supply_crate": 2, "ammo_box": 2, "weapon_case": 1})
    room.container(f"yd_shed_bag_{k}", {"duffel": 2, "none": 1})
    room.ground(f"yd_shed_ground_{k}", chance=0.7)
node("yd_shed_floor", 850.0, 465.0, 0.0)
node("yd_shed_upper", 850.0, 458.0, 5.0)
edge("yd_shed_floor", "yd_shed_upper", [(834.0 + 0.0, 465.0), (834.0, 455.2), (845.5, 455.2)], cover=False)
group("yd_east_pods", 2, 3)
for i, (x, y, h) in enumerate([(905.0, 365.0, 2), (930.0, 395.0, 1), (905.0, 515.0, 3), (940.0, 470.0, 2),
                               (870.0, 520.0, 1), (920.0, 560.0, 2)]):
    if not free((x - 1.4, y - 1.4, x + 1.4, y + 1.4, 0, 2.6 * h), 1.0):
        print("pod stack", i, "blocked")
        continue
    piece(f"yd_east_pods_{i + 1}", "cylinder", x, y, 0.0, 2.7, 2.7, 2.6 * h, "white", sides=6)
    box(f"yd_east_pod_{i + 1}", x + 3.0, y, 0.0, 0.0, {"climber_pod": 1, "supply_crate": 1}, group="yd_east_pods")
    SPOTS.append((x + 3.0, y, 0.0, 0.9))
for i, (x, y) in enumerate([(890.0, 420.0), (930.0, 520.0), (860.0, 380.0), (950.0, 430.0)]):
    loose(f"yd_east_ground_{i + 1}", x, y, 0.0, "ground", spread=0.5, chance=0.7)
    SPOTS.append((x, y, 0.0, 0.3))
box("yd_east_duffel", 880.0, 540.0, 0.0, 0.0, {"duffel": 2, "backpack": 1})
SPOTS.append((880.0, 540.0, 0.0, 0.6))

# ================================================================================================ THE FREIGHT GATE
section("THE FREIGHT GATE (the fill pass)")
piece("fg_booth_gate_booth", "box", 945.0, 70.0, 0.0, 2.6, 1.9, 3.05, "white")
for i, (x, y) in enumerate([(938.0, 62.0), (952.0, 62.0)]):
    piece(f"fg_boom_{i + 1}_boom_barrier", "box", x, y, 0.0, 4.8, 0.7, 1.2, "accent", collides=False)
for i, (x, y, yaw) in enumerate([(950.0, 96.0, 0.0), (972.0, 78.0, 90.0), (940.0, 85.0, 90.0)]):
    piece(f"fg_cover_{i + 1}_jersey_barrier", "box", x, y, 0.0, 3.0, 0.62, 0.9, "concrete", yaw=yaw)
box("fg_crate_2", 945.0, 75.0, 0.0, 90.0, {"ammo_box": 1, "none": 1})
SPOTS.append((945.0, 75.0, 0.0, 0.5))

# ================================================================================================ THE DISPATCHER'S LATE SPAWN
BAY = (316.0, 523.0, 338.0, 535.0)
assert free((*BAY, 0.0, 3.5), 0.5), "the maintenance bay is blocked"
bay = Building("boss_bay", *BAY, 0.0, 1, 3.5, "concrete", [("e", 10.0, 2.4)], None, windows=False)
bay.emit()
BUILDINGS.append(bay)
# the baffle: no line of sight from the door to the spawn point at (321, 527)
rect("boss_bay_baffle", 329.85, 523.3, 330.15, 532.2, 0.0, 3.5, "concrete", shape="wall")
node("boss_late", 321.0, 527.0, 0.0)

# ================================================================================================ the nav graph's spine
NAV = [
    # spawns
    ("D1", 30, 560, 0, "spawn"), ("D2", 300, 805, 0, "spawn"), ("D3", 590, 795, 0, "spawn"),
    ("D4", 965, 782, 0, "spawn"), ("D5", 972, 300, 0, "spawn"), ("D6", 720, 34, 0, "spawn"),
    ("D7", 470, 36, LOWER_Z, "spawn"), ("D8", 28, 300, LOWER_Z, "spawn"), ("SA", 284, 507, 0, "spawn"),
    ("SB", 622, 470, 0, "spawn"),
    # extracts (X1: the platform at the west gate)
    ("X1", 486, 470, 12, "extract"), ("X2", 830, 730, 16, "extract"), ("X3", 962, 88, 0.3, "extract"),
    ("X4", 92, 822, 0, "extract"), ("X5", 337, 173, -7, "extract"),
    # hubs
    ("H_W", 230, 520, 0, ""), ("H_NW", 300, 760, 0, ""), ("H_N", 560, 760, 0, ""), ("H_NE", 880, 800, 0, ""),
    ("H_E", 640, 560, 0, ""), ("H_SE", 900, 300, 0, ""), ("H_S", 620, 120, 0, ""), ("W_GATE", 430, 470, 0, ""),
    ("E_GATE", 565, 470, 0, ""), ("S_OUT", 500, 400, 0, ""), ("RING_N", 500, 525, 0, ""),
    ("HALL", 500, 620, -6, ""), ("BAY_TOP", 500, 735, 0, ""), ("RIM_S_TOP", 546, 165, 0, ""),
    ("RIM_S_FOOT", 536, 26, LOWER_Z, ""), ("RIM_P_TOP", 401.5, 336, 0, ""), ("RIM_P_FOOT", 401.5, 285, LOWER_Z, ""),
    ("RIM_W_TOP", 151.5, 406, 0, ""), ("RIM_W_FOOT", 151.5, 355, LOWER_Z, ""), ("SP_MAIN", 323, 159, LOWER_Z, ""),
    ("SP_MARKET", 259, 159, LOWER_Z, ""), ("SP_W", 170, 300, LOWER_Z, ""), ("VC_S", 560, 215, 0, ""),
    ("LAMP_FOOT", 827.5, 686, 0, ""), ("FG", 930, 110, 0, ""),
]
for id, x, y, z, kind in NAV:
    node(id, float(x), float(y), float(z), kind)
edge("D1", "H_W")
edge("D2", "H_NW")
edge("D3", "H_N")
edge("D4", "H_NE")
edge("D5", "H_SE")
edge("D6", "H_S")
edge("D7", "RIM_S_FOOT")
edge("D8", "SP_W", [(100.0, 300.0)])
edge("SA", "H_W")
edge("SB", "E_GATE")
edge("H_W", "W_GATE", [(300.0, 470.0)])
edge("H_W", "H_NW", [(290.0, 560.0), (290.0, 740.0)])
edge("H_NW", "H_N", [(430.0, 760.0)])
edge("H_N", "H_E", [(600.0, 660.0)])
edge("H_N", "BAY_TOP")
edge("BAY_TOP", "HALL", [(500.0, 690.0)], cover=False)
edge("HALL", "RING_N", [(500.0, 550.0)], cover=False)
edge("RING_N", "W_GATE", [(445.0, 525.0), (445.0, 470.0)], cover=False)
edge("W_GATE", "X1", [(425.0, 431.0), (436.5, 431.0), (436.5, 461.0), (446.0, 461.0), (446.0, 482.5), (451.0, 482.5),
                      (462.0, 482.5)], cover=False)
edge("E_GATE", "W_GATE", [(548.0, 470.0), (548.0, 427.5), (445.0, 427.5), (445.0, 470.0)], cover=False)
edge("H_E", "SB")
edge("H_E", "H_SE", [(648.0, 300.0)])
edge("H_SE", "H_S", [(890.0, 140.0)])
edge("H_S", "RIM_S_TOP")
edge("RIM_S_TOP", "RIM_S_FOOT", [(536.0, 165.0), (536.0, 40.0)], cover=False)  # the Rim Road (STORY_LAYOUT 8)
edge("H_S", "FG")
edge("FG", "X3")
edge("RIM_S_FOOT", "SP_MAIN", [(528.0, 27.0), (500.0, 70.0), (440.0, 94.0), (296.0, 97.0), (296.0, 159.0)])
edge("SP_MAIN", "SP_MARKET")
edge("SP_MARKET", "SP_W", [(203.0, 159.0), (175.0, 159.0), (170.0, 140.0)])
edge("SP_W", "RIM_W_FOOT")
edge("RIM_W_FOOT", "RIM_W_TOP", cover=False)
edge("RIM_W_TOP", "H_W", [(151.5, 480.0)])
edge("SP_MAIN", "RIM_P_FOOT", [(320.5, 159.0), (320.5, 271.0), (401.5, 271.0)])  # the terraces close x 402-412
edge("RIM_P_FOOT", "RIM_P_TOP", cover=False)
edge("RIM_P_TOP", "S_OUT", [(480.0, 336.0), (480.0, 402.0)])
edge("S_OUT", "E_GATE", [(500.0, 427.5), (548.0, 427.5), (548.0, 470.0)], cover=False)
edge("S_OUT", "VC_S", [(506.5, 365.0), (506.5, 340.0), (500.0, 300.0), (533.0, 296.0), (586.0, 296.0),
                       (586.0, 215.0)], cover=False)
edge("VC_S", "H_S", [(560.0, 150.0)])
edge("H_NE", "LAMP_FOOT", [(880.0, 686.0)])
edge("LAMP_FOOT", "X2", [(827.5, 712.0), (830.0, 722.0)], cover=False)
edge("SP_MAIN", "X5", [(326.0, 163.0), (326.0, 178.5)], cover=False)
edge("H_NW", "X4", [(200.0, 835.0), (110.0, 835.0), (106.0, 822.0)])
edge("H_NE", "H_E", [(860.0, 610.0)])
# the POIs onto the spine
edge("SP_MARKET", "sp_hostel_out", cover=False)
edge("H_SE", "pw_s_door", [(890.0, 140.0), (780.0, 140.0)])
edge("H_E", "pw_n_door", [(648.0, 300.0), (680.0, 290.0), (780.0, 290.0)])
edge("H_E", "plant_w_door", [(680.0, 640.0)])
edge("H_W", "camp_dorm_e_out", [(290.0, 560.0), (290.0, 690.0), (226.0, 690.0)])
edge("H_NW", "ws_road_foot", [(200.0, 760.0), (175.0, 740.0)])
edge("D8", "drop_out", [(60.0, 300.0), (60.0, 98.0)])
edge("boss_late", "H_W", [(321.0, 533.4), (336.0, 533.4), (340.5, 533.0), (340.5, 540.0), (230.0, 540.0)],
     cover=False)
edge("H_E", "yd_shed_floor", [(830.0, 560.0), (830.0, 490.0), (850.0, 486.0)])
for b in BUILDINGS:
    pass
for name in [n for n in NODES if n.startswith("sp_") and n.endswith("_out") and n != "sp_hostel_out"]:
    pass

# ------------------------------------------------------------------------------------------------ cover on the routes
COVER_KINDS_PLATEAU = [("jersey_barrier", (3.0, 0.62, 0.9), "concrete"), ("crates", (2.2, 1.5, 1.65), "wood"),
                       ("rock", (4.0, 3.0, 2.2), "sand"), ("pallets", (1.25, 1.05, 1.3), "wood"),
                       ("service_van", (5.2, 2.1, 2.55), "white"), ("skip", (4.0, 2.0, 1.75), "sage"),
                       ("rock", (5.0, 3.6, 2.6), "sand"), ("genset", (3.2, 1.3, 1.9), "sage")]


def legs(e):
    a, b, vias, cover = e
    pts = [NODES[a][:2]] + [tuple(v) for v in vias] + [NODES[b][:2]]
    return list(zip(pts, pts[1:]))


def near_cover(x, y, z, reach=12.5):
    for q in EXIST + [n for n in NEW if n[6]]:
        if q[5] < z + 1.0 or q[4] > z + 0.6:
            continue
        dx = max(q[0] - x, 0, x - q[2])
        dy = max(q[1] - y, 0, y - q[3])
        if dx * dx + dy * dy <= reach * reach:
            return True
    return False


CORRIDORS = []  # every leg's corridor: cover keeps out of it
for e in EDGES:
    for (p, q) in legs(e):
        CORRIDORS.append((p, q))
# the routes the older tests walk (tests.rs): (floor, points)
OLD_ROUTES = [
    (0.0, [(284.0, 500.0), (425.0, 431.0), (436.5, 431.0), (436.5, 461.0)]),
    (0.0, [(620.0, 470.0), (565.0, 470.0), (548.0, 470.0)]),
    (0.0, [(500.0, 420.0), (500.0, 405.0), (506.5, 365.0), (506.5, 340.0), (500.0, 300.0)]),
    (0.0, [(640.0, 560.0), (600.0, 660.0), (560.0, 760.0), (430.0, 760.0), (300.0, 760.0), (230.0, 630.0)]),
    (LOWER_Z, [(260.0, 180.0), (260.0, 159.0), (323.0, 159.0)]),
    (0.0, [(533.0, 220.0), (533.0, 230.0), (510.0, 240.0), (510.0, 284.0), (533.0, 286.0), (533.0, 296.0),
           (506.5, 340.0), (506.5, 365.0), (500.0, 400.0)]),
    (0.0, [(430.0, 470.0), (445.0, 470.0), (445.0, 525.0), (500.0, 525.0)]),
    (0.0, [(657.0, 308.0), (657.0, 345.0)]),
    (LOWER_Z, [(401.5, 285.0), (401.5, 336.0)]),
    (LOWER_Z, [(151.5, 355.0), (151.5, 406.0)]),
    (LOWER_Z, [(536.0, 36.0), (536.0, 165.0), (546.0, 165.0)]),
    (-7.0, [(326.0, 163.0), (326.0, 178.5), (337.0, 173.0)]),  # (up the clinic's stair onto its roof)
    (0.0, [(827.5, 686.0), (827.5, 712.0)]),
]
for _, pts in OLD_ROUTES:
    CORRIDORS += list(zip(pts, pts[1:]))
# where the real collision showed no cover though the generator's sketch of the old geometry thought there was (the
# cover test's bare points): cover goes in there regardless
BARE = [(514, 741), (643, 460), (644, 445), (644, 440), (644, 435), (644, 415), (645, 410), (645, 405), (645, 385),
        (646, 380), (646, 375), (646, 355), (646, 350), (648, 300), (720, 117), (215, 512), (845, 686), (871, 710)]


def near_bare(x, y, r=3.5):
    return any(math.hypot(x - bx, y - by) <= r for bx, by in BARE)


def seg_dist(px, py, a, b):
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    L2 = dx * dx + dy * dy
    t = 0 if L2 == 0 else max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / L2))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def clear_of_routes(r, pad=1.6):
    pts = [(r[0], r[1]), (r[2], r[1]), (r[2], r[3]), (r[0], r[3]), ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)]
    for a, b in CORRIDORS:
        # the rect against the segment: sample the rect's corners and centre, and the segment against the rect
        if any(seg_dist(x, y, a, b) < pad for x, y in pts):
            return False
        for k in range(21):
            t = k / 20
            x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            if r[0] - pad < x < r[2] + pad and r[1] - pad < y < r[3] + pad:
                return False
    return True


n_cover = 0
for ei, e in enumerate(EDGES):
    if not e[3]:
        continue
    z = NODES[e[0]][2]
    if NODES[e[1]][2] != z:
        continue
    side = 1
    for (p, q) in legs(e):
        L = math.hypot(q[0] - p[0], q[1] - p[1])
        if L < 1:
            continue
        ux, uy = (q[0] - p[0]) / L, (q[1] - p[1]) / L
        s = 6.0
        while s < L:
            x, y = p[0] + ux * s, p[1] + uy * s
            if in_open(x, y) or (near_cover(x, y, z) and not near_bare(x, y)) or ground_z(x, y) != z:
                s += 5.0
                continue
            placed = False
            for off in (5.0, 6.5, 8.0, 4.0, 10.0, 3.0, 11.5):
                for sd in (side, -side):
                    k = (n_cover + int(s)) % len(COVER_KINDS_PLATEAU)
                    kind, (dx, dy, dz), paint = COVER_KINDS_PLATEAU[k]
                    cx, cy = x - uy * off * sd + ux * 2.0, y + ux * off * sd + uy * 2.0
                    yaw = round(math.degrees(math.atan2(uy, ux)) / 15.0) * 15.0
                    r = aabb(cx, cy, dx, dy, yaw)
                    if ground_z(r[0], r[1]) != z or ground_z(r[2], r[3]) != z or ground_z(r[0], r[3]) != z or \
                            ground_z(r[2], r[1]) != z:
                        continue
                    if not (0 < r[0] and r[2] < 1000 and 0 < r[1] and r[3] < 835):
                        continue
                    if not free((*r, z, z + dz), 1.0) or not clear_of_routes(r):
                        continue
                    n_cover += 1
                    piece(f"cov_{n_cover}_{kind}", "box", cx, cy, z, dx, dy, dz, paint, yaw=yaw)
                    placed = True
                    side = -sd
                    break
                if placed:
                    break
            if not placed:
                print(f"no cover for {e[0]}->{e[1]} at ({x:.0f}, {y:.0f})")
            s += 5.0

# the open desert (the coordinator's review; grouped after the art review of 2026-12-08). What stands within reach of
# a main route stays where the first pass's jittered 18 m grid put it (it may be that route's cover: the cover rule,
# tests.rs); the rest of the open plateau is dressed in readable clusters with bare ground between them: rock
# outcrops with boulders round them and scrub in their lee (the wind comes from the east), dune fields, wrecked
# haulers by a fence, scrub patches, and pylon lines striding across. Everything stays clear of the routes, the
# spawns and what is built, as before.
DESERT = [(20.0, 420.0, 265.0, 680.0), (180.0, 730.0, 720.0, 835.0), (860.0, 30.0, 995.0, 230.0),
          (880.0, 230.0, 995.0, 760.0), (560.0, 20.0, 860.0, 140.0), (640.0, 300.0, 690.0, 440.0)]
DRESS = [
    # (kind, shape, (dx, dy, dz), paint, collides, sides)
    ("outcrop_rock", "box", (5.0, 3.6, 2.6), "sand", True, None),
    ("dune", "wedge", (10.0, 5.0, 1.6), "sand", True, None),
    ("small_rock", "box", (3.0, 2.2, 1.4), "sand", True, None),
    ("pylon", "cylinder", (0.9, 0.9, 13.0), "metal", True, 6),
    ("hauler_terminal_tractor", "box", (6.0, 2.6, 3.3), "white", True, None),
    ("fence", "wall", (12.0, 0.15, 2.2), "sheet", True, None),
    ("scrub_bush_round", "box", (2.4, 2.4, 1.6), "sage", False, None),
    ("flatrack", "box", (6.06, 2.44, 2.9), "accent", True, None),
    ("scrub_agave", "box", (1.6, 1.6, 1.2), "sage", False, None),
]
KIND = {k[0]: k for k in DRESS}
COVER_LEGS = [leg for e in EDGES if e[3] for leg in legs(e)]


def near_route(r, reach=14.0):
    """Whether any part of the rect lies within `reach` of a main route (where a piece may be cover)."""
    cx, cy = (r[0] + r[2]) / 2, (r[1] + r[3]) / 2
    half = math.hypot(r[2] - r[0], r[3] - r[1]) / 2
    return any(seg_dist(cx, cy, a, b) - half < reach for a, b in COVER_LEGS)


def hsh(x, y, salt):
    return (math.sin(x * 12.9898 + y * 78.233 + salt * 37.719) * 43758.5453) % 1.0


n_dress = 0


def dress(kind, x, y, scale=1.0, yaw=0.0, tag="", pad=2.0):
    """A desert piece of `kind` (its size times `scale`) at (x, y) if it fits; `tag` goes into its id."""
    global n_dress
    _, shape, (dx, dy, dz), paint, coll, sides = KIND[kind]
    dx, dy, dz = round(dx * scale, 2), round(dy * scale, 2), round(dz * scale, 2)
    r = aabb(x, y, dx, dy, yaw)
    if in_open(x, y) or any(ground_z(px, py) != 0.0 for px, py in ((r[0], r[1]), (r[2], r[3]), (r[0], r[3]),
                                                                    (r[2], r[1]), (x, y))):
        return False
    if not (2 < r[0] and r[2] < 998 and 2 < r[1] and r[3] < 834):
        return False
    if not free((*r, 0.0, dz), pad) or not clear_of_routes(r, 3.0):
        return False
    n_dress += 1
    piece(f"desert_{n_dress}_{tag}{kind}", shape, x, y, 0.0, dx, dy, dz, paint, yaw=yaw, sides=sides, collides=coll)
    return True


# what the first pass put within reach of a route stays
for (dx0, dy0, dx1, dy1) in DESERT:
    gx = dx0 + 6.0
    while gx < dx1 - 6.0:
        gy = dy0 + 6.0
        while gy < dy1 - 6.0:
            h = (math.sin(gx * 12.9898 + gy * 78.233) * 43758.5453) % 1.0
            h2 = (math.sin(gx * 39.346 + gy * 11.135) * 24634.6345) % 1.0
            x, y = gx + (h - 0.5) * 9.0, gy + (h2 - 0.5) * 9.0
            gy += 18.0
            if in_open(x, y) or ground_z(x, y) != 0.0:
                continue
            k = int(h * 97 + h2 * 31) % len(DRESS)
            kind, shape, (dx, dy, dz), paint, coll, sides = DRESS[k]
            yaw = round(h2 * 180.0 / 15.0) * 15.0
            r = aabb(x, y, dx, dy, yaw)
            if not near_route(r):
                continue
            # (a lone pylon by a route becomes a boulder, still cover there; the pylons stand in lines now)
            if kind == "pylon" and dress("small_rock", x, y, 0.75, yaw):
                continue
            if dress(kind, x, y, yaw=yaw) and kind == "pylon":
                n_dress += 1
                piece(f"desert_{n_dress}_pylon_arm", "box", x, y, 11.6, 5.0, 0.35, 0.35, "metal", yaw=yaw)
        gx += 18.0
n_kept = n_dress

# the pylon lines: (from, to, spacing)
PYLON_LINES = [((32.0, 452.0), (252.0, 668.0), 44.0), ((196.0, 812.0), (708.0, 800.0), 52.0),
               ((968.0, 246.0), (948.0, 746.0), 50.0), ((574.0, 118.0), (848.0, 34.0), 46.0)]
for li, ((ax, ay), (bx, by), step) in enumerate(PYLON_LINES):
    L = math.hypot(bx - ax, by - ay)
    ux, uy = (bx - ax) / L, (by - ay) / L
    yaw = (round(math.degrees(math.atan2(uy, ux)) / 15.0) * 15.0 + 90.0) % 180.0
    s = 0.0
    while s <= L + 1e-3:
        x, y = ax + ux * s, ay + uy * s
        s += step
        for nudge in (0.0, 6.0, -6.0, 12.0, -12.0):
            px, py = x + ux * nudge, y + uy * nudge
            if dress("pylon", px, py, yaw=yaw, tag=f"line{li}_", pad=1.0):
                n_dress_arm = n_dress + 1
                piece(f"desert_{n_dress_arm}_line{li}_pylon_arm", "box", px, py, 11.6, 5.0, 0.35, 0.35, "metal", yaw=yaw)
                n_dress = n_dress_arm
                break

# the clusters, one per jittered 56 m cell (a fifth of the cells left bare)
for ri, (dx0, dy0, dx1, dy1) in enumerate(DESERT):
    gx = dx0 + 20.0
    while gx < dx1 - 10.0:
        gy = dy0 + 20.0
        while gy < dy1 - 10.0:
            t, u, v = hsh(gx, gy, 1), hsh(gx, gy, 2), hsh(gx, gy, 3)
            cx, cy = gx + (u - 0.5) * 24.0, gy + (v - 0.5) * 24.0
            gy += 56.0
            if t < 0.34:
                # an outcrop: a big rock, boulders round it, scrub in its lee (west)
                big = 0.9 + 0.6 * u
                if not dress("outcrop_rock", cx, cy, big, round(v * 12) * 15.0 % 180.0):
                    continue
                for i in range(2 + int(v * 3)):
                    a = (i * 2.4 + u * 6.0)
                    d = 4.5 * big + 2.5 * hsh(cx, cy, 10 + i)
                    dress("small_rock", cx + d * math.cos(a), cy + d * math.sin(a), 0.6 + 0.4 * hsh(cx, cy, 20 + i),
                          round(hsh(cx, cy, 30 + i) * 12) * 15.0 % 180.0, pad=0.6)
                for i in range(2 + int(u * 3)):
                    a = math.pi + (hsh(cx, cy, 40 + i) - 0.5) * 1.6
                    d = 6.0 * big + 3.0 * hsh(cx, cy, 50 + i)
                    dress("scrub_bush_round" if i % 2 == 0 else "scrub_agave", cx + d * math.cos(a), cy + d * math.sin(a),
                          0.7 + 0.5 * hsh(cx, cy, 60 + i), pad=0.4)
            elif t < 0.52:
                # a dune field: dunes in a staggered row across the wind, agave at their feet
                n = 2 + int(u * 3)
                for i in range(n):
                    y = cy + (i - (n - 1) / 2) * (8.0 + 3.0 * v)
                    x = cx + (4.0 if i % 2 else -4.0) * (0.5 + u)
                    dress("dune", x, y, 0.8 + 0.5 * hsh(cx, cy, 70 + i), round((hsh(cx, cy, 80 + i) - 0.5) * 2) * 15.0 % 180.0,
                          pad=1.0)
                dress("scrub_agave", cx - 9.0, cy + 2.0, 0.9, pad=0.4)
            elif t < 0.62:
                # a wreck: a dead hauler and its flatrack side by side, a fence run along them
                yaw = round(u * 12) * 15.0 % 180.0
                a = math.radians(yaw)
                px, py = -math.sin(a), math.cos(a)
                if not dress("hauler_terminal_tractor", cx, cy, 1.0, yaw):
                    continue
                dress("flatrack", cx + px * 4.0 + math.cos(a) * 2.0, cy + py * 4.0 + math.sin(a) * 2.0, 1.0,
                      (yaw + 15.0) % 180.0, pad=1.0)
                dress("fence", cx - px * 5.5, cy - py * 5.5, 1.0, yaw, pad=1.0)
                dress("scrub_bush_round", cx + math.cos(a) * 7.0, cy + math.sin(a) * 7.0, 0.8, pad=0.4)
            elif t < 0.8:
                # a scrub patch round a lone boulder
                dress("small_rock", cx, cy, 0.7 + 0.3 * u, round(v * 12) * 15.0 % 180.0)
                for i in range(4 + int(v * 4)):
                    a = hsh(cx, cy, 90 + i) * math.tau
                    d = 3.0 + 6.0 * hsh(cx, cy, 100 + i)
                    dress("scrub_agave" if hsh(cx, cy, 110 + i) < 0.45 else "scrub_bush_round", cx + d * math.cos(a),
                          cy + d * math.sin(a), 0.6 + 0.6 * hsh(cx, cy, 120 + i), pad=0.3)
        gx += 56.0
# a dry wash west of the camp: a line of low boulders along the old stream bed
for i in range(9):
    x, y = 40.0 + i * 11.0, 690.0 + 6.0 * math.sin(i * 0.9)
    r = aabb(x, y, 2.6, 1.8, 30.0 * i)
    if free((*r, 0.0, 1.2), 1.0) and clear_of_routes(r, 3.0) and ground_z(x, y) == 0.0 and not in_open(x, y):
        n_dress += 1
        piece(f"desert_{n_dress}_wash_rock", "box", x, y, 0.0, 2.6, 1.8, 1.2, "sand", yaw=(30.0 * i) % 180)
print(n_dress, "desert pieces")

# the tables in the rooms' middles keep off the nav routes through the buildings (a door to its stair): a unit any
# part of which comes within 1.2 m of a leg on its floor is taken out whole
mid = re.compile(r"^(pl_.*_f\d_m\d+)_\d_")
drop = set()
for p in PIECES:
    m = mid.match(p["id"])
    if not m:
        continue
    r = aabb(p["x"], p["y"], p["dx"], p["dy"], p["yaw"])
    for e in EDGES:
        za, zb = NODES[e[0]][2], NODES[e[1]][2]
        if not (min(za, zb) - 0.5 <= p["z"] <= max(za, zb) + 0.5):
            continue
        for a_, b_ in legs(e):
            for k in range(41):
                t = k / 40
                x, y = a_[0] + (b_[0] - a_[0]) * t, a_[1] + (b_[1] - a_[1]) * t
                if r[0] - 1.2 < x < r[2] + 1.2 and r[1] - 1.2 < y < r[3] + 1.2:
                    drop.add(m.group(1))
                    break
for p in list(PIECES):
    m = mid.match(p["id"])
    if m and m.group(1) in drop:
        PIECES.remove(p)
print(len(drop), "middle units taken off the routes")

# by hand, where the routes meet and the sampler's legs leave a gap (the cover test's last bare points)
for kind, (dx, dy, dz), paint, x, y in [("crates", (2.2, 1.5, 1.65), "wood", 641.0, 300.0),
                                        ("rock", (4.0, 3.0, 2.2), "sand", 640.0, 286.0),
                                        ("jersey_barrier", (3.0, 0.62, 0.9), "concrete", 212.0, 521.0),
                                        ("crates", (2.2, 1.5, 1.65), "wood", 207.0, 515.0)]:
    r = aabb(x, y, dx, dy, 0.0)
    if not free((*r, 0.0, dz), 1.0) or not clear_of_routes(r):
        print("hand cover blocked at", x, y)
        continue
    n_cover += 1
    piece(f"cov_{n_cover}_{kind}", "box", x, y, 0.0, dx, dy, dz, paint)

# ------------------------------------------------------------------------------------------------ route checks
bad = 0
for z, pts in OLD_ROUTES:
    for (p, q) in zip(pts, pts[1:]):
        for k in range(41):
            t = k / 40
            x, y = p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t
            r = (x - 0.45, y - 0.45, x + 0.45, y + 0.45, z + 0.2, z + 1.8)
            hit = [o for o in [n for n in NEW if n[6]] if overlaps(r, [o])]
            if hit:
                print(f"old route {pts[0]} ({x:.1f}, {y:.1f}) runs into {hit[0][:6]}")
                bad += 1
                break
for e in EDGES:
    za, zb = NODES[e[0]][2], NODES[e[1]][2]
    if not e[3] or za != zb:
        continue
    for (p, q) in legs(e):
        for k in range(41):
            t = k / 40
            x, y = p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t
            r = (x - 0.45, y - 0.45, x + 0.45, y + 0.45, za + 0.2, za + 1.8)
            hit = [o for o in EXIST + [n for n in NEW if n[6]] if overlaps(r, [o])]
            if hit:
                print(f"leg {e[0]}->{e[1]} ({x:.1f}, {y:.1f}) runs into {hit[0][:6]}")
                bad += 1
                break

# ================================================================================================ markers
EXTRACTS = [
    ("X1", "THE CLIMBER", (500, 470, 12), (16, 16, 5), "conditional", None,
     "board the climber in its window (the gates open T-75 to T-5) or leap aboard from the gallery to T+8; the ride ends "
     "at the lock (T+50, T+32 express)"),
    ("X2", "LAMP HOUSE", (830, 730, 16), (10, 10, 3), "conditional", 15.0,
     "the plant has power (throw I1 at the turbine hall); two at a time"),
    ("X3", "FREIGHT GATE RELAY", (962, 88, 0.3), (10, 10, 3), "always", 20.0, "one at a time"),
    ("X4", "BALLOON UPLINK", (92, 822, 0), (8, 8, 3), "conditional", 12.0,
     "feed it a LINE CELL (a HALO CORE until keys exist); then open 120 s for anyone"),
    ("X5", "CLINIC ROOF DISH", (337, 173, -7), (8, 6, 3), "conditional", 25.0,
     "open in about half of all raids (seeded); one at a time"),
]
DROPS = [("D1", 30, 560, 0, -10), ("D2", 300, 805, 0, -40), ("D3", 590, 795, 0, -105), ("D4", 965, 782, 0, -145),
         ("D5", 972, 300, 0, 160), ("D6", 720, 34, 0, 120), ("D7", 470, 36, LOWER_Z, 90), ("D8", 28, 300, LOWER_Z, 20)]

# ================================================================================================ writing
L = []
L.append("    // THE FILL PASS (BUILD_NOTES.md): pieces in the builder's blockout fields (design/systems/BUILDER_MODE.md;")
L.append("    // ground-centre pivots, design metres, paints from builder.ron), the raid's markers and the nav graph the tests")
L.append("    // walk. Written by art/mocks/maps/plumb_line/gen/gen_fill.py; edit by hand or move into the builder layer.")
L.append("    fill: (")
L.append("        // massing the fill replaces with enterable buildings (a block whose middle lies in one is not built)")
L.append("        hollow: [" + ", ".join(f"({fmt(a)}, {fmt(b)}, {fmt(c)}, {fmt(d)})" for a, b, c, d in HOLLOW) + "],")
L.append("        pieces: [")
# The story layout (design/maps/tether_base/STORY_LAYOUT.md 11) takes out the route cover, the open desert's fill, the
# Freight Gate's loose barriers and the Lamp House disc's crates: their places' stories are in
# game/assets/maps/plumb_line/dressing/ (gen_dressing.py). They are still laid out above, so the rest of the fill (its
# nav graph, its loot) comes out as it did.
STORY_REMOVED = ("pl_cov_", "pl_desert_", "pl_fg_cover_", "pl_lamp_cover_")
PIECES = [p for p in PIECES if not p["id"].startswith(STORY_REMOVED)]
for p in PIECES:
    s = f'(id: "{p["id"]}", shape: "{p["shape"]}", position: [{fmt(p["x"])}, {fmt(p["y"])}, {fmt(p["z"])}], '
    s += f'dimensions_m: [{fmt(p["dx"])}, {fmt(p["dy"])}, {fmt(p["dz"])}]'
    if p["yaw"]:
        s += f', yaw_deg: {fmt(p["yaw"])}'
    if p["steps"]:
        s += f', steps: {p["steps"]}'
    if p["sides"]:
        s += f', sides: {p["sides"]}'
    s += f', paint: "{p["paint"]}"'
    if not p["collides"]:
        s += ", collides: false"
    L.append("            " + s + "),")
L.append("        ],")
L.append("        // each building's key light (one a storey, the art's PointLights; colour 0-1, lux at 3 m, range m)")
L.append("        lights: [")
for x, y, z, (r, g, b), lux, rng in LIGHTS:
    L.append(f"            (at: ({fmt(x)}, {fmt(y)}, {fmt(z)}), colour: ({fmt(r)}, {fmt(g)}, {fmt(b)}), lux: {fmt(lux)}, "
             f"range: {fmt(rng)}),")
L.append("        ],")
L.append("        // the raid's drop pods (MAP.md 10.1: three a zone) and extracts (MAP.md 9), as builder markers")
L.append("        spawns: [")
for id, x, y, z, yaw in DROPS:
    for k, (dx, dy) in enumerate([(-6, -4), (6, -4), (0, 6)]):
        L.append(f'            (id: "pl_raid_{id}_{"abc"[k]}", position: [{fmt(x + dx)}, {fmt(y + dy)}, {fmt(z)}], '
                 f'yaw_deg: {fmt(yaw)}, mode: "extraction", group: "{id}"),')
L.append("        ],")
L.append("        extracts: [")
for id, name, (x, y, z), (sx, sy, sz), kind, dur, cond in EXTRACTS:
    par = [f'condition: "{cond}"']
    if dur:
        par.insert(0, f"duration_seconds: {fmt(dur)}")
    L.append(f'            (id: "{id}", name: "{name}", position: [{fmt(x)}, {fmt(y)}, {fmt(z)}], shape: "box", '
             f'size_m: [{fmt(sx)}, {fmt(sy)}, {fmt(sz)}], kind: "{kind}", parameters: ({", ".join(par)}), '
             f'mode: "extraction"),')
L.append("        ],")
L.append("        // the nav graph: spawns, extracts and the hubs between them; each edge is walked both ways by the real")
L.append("        // controller (tests.rs). `cover`: a main route out of doors, with cover at least every ~25 m along it.")
L.append("        nav: (")
L.append("            nodes: [")
for id, (x, y, z, kind) in NODES.items():
    k = f', kind: "{kind}"' if kind else ""
    L.append(f'                (id: "{id}", at: ({fmt(x)}, {fmt(y)}, {fmt(z)}){k}),')
L.append("            ],")
L.append("            // open on purpose, so the cover rule skips them: drop zones, team spawn areas, the Processional")
L.append("            open: [" + ", ".join(f"({fmt(a)}, {fmt(b)}, {fmt(c)}, {fmt(d)})" for a, b, c, d in OPEN) + "],")
L.append("            edges: [")
for a, b, vias, cover in EDGES:
    v = ", ".join(f"({fmt(x)}, {fmt(y)})" for x, y in vias)
    L.append(f'                (from: "{a}", to: "{b}", via: [{v}], cover: {"true" if cover else "false"}),')
L.append("            ],")
L.append("        ),")
L.append("    ),")
fill_text = "\n".join(L) + "\n"

ron = open(RON, encoding="utf-8").read()
start = ron.find("    // THE FILL PASS")
if start >= 0:
    close = "\n            ],\n        ),\n    ),\n"
    end = ron.find(close, ron.find("        nav: (", start)) + len(close)
    ron = ron[:start] + ron[end:]
anchor = "    // The art (val_etf"
i = ron.find(anchor)
ron = ron[:i] + fill_text + ron[i:]
open(RON, "w", encoding="utf-8", newline="\n").write(ron)

# the loot file: gen_loot.py's text with the new spots
loot_src = open(os.path.join(HERE, "gen_loot.py"), encoding="utf-8").read()
tail = "text = " + loot_src.split("\ntext = ", 1)[1]
tail = tail.replace("sys.argv[1]", repr(LOOT))
exec(tail, G)
print(len(PIECES), "pieces,", len(NODES), "nodes,", len(EDGES), "edges,", n_cover, "cover pieces,", bad, "leg problems")

# A proposal for the shared interiors.ron (not written there: it is not this map's file). One volume a storey of
# every furnished building, its doors as openings, the room lamps' colour as its ambient tint. See BUILD_NOTES.
PROP = os.path.join(HERE, "interiors_plumb_line.proposal.ron")
V = ['        // SKYFOOT (plumb_line): written by art/mocks/maps/plumb_line/gen/gen_fill.py, a proposal for interiors.ron',
     '        "plumb_line": (', '            volumes: [']
for b in BUILDINGS:
    finish, ceiling, light, lux = palette(b.id)
    if not light:
        continue
    ix0, iy0, ix1, iy1 = b.inner
    for k in range(b.n):
        z0 = b.z + k * b.h
        z1 = z0 + b.h - (0.3 if k == b.n - 1 else 0.25)
        V.append("                (")
        V.append(f'                    name: "{b.id}, storey {k}",')
        V.append(f"                    min: ({fmt(ix0)}, {fmt(iy0)}, {fmt(z0)}),")
        V.append(f"                    max: ({fmt(ix1)}, {fmt(iy1)}, {fmt(z1)}),")
        V.append("                    blend_m: 2.5,")
        V.append("                    edge_blend_m: 1.5,")
        ops = []
        if k == 0:
            for s, off, w in b.doors:
                o, i = b.door_points(s, off, 0.6)
                ops.append((f"{s} door", min(o[0], i[0]) - (w / 2 if s in "sn" else 0), min(o[1], i[1]) - (w / 2 if s in "we" else 0),
                            max(o[0], i[0]) + (w / 2 if s in "sn" else 0), max(o[1], i[1]) + (w / 2 if s in "we" else 0), z0, z0 + 2.4))
            for s, b0, b1, bz in b.big:
                x0, y0, x1, y1 = b.r
                if s in "sn":
                    yy = y0 if s == "s" else y1
                    ops.append((f"{s} big door", x0 + b0, yy - 0.6, x0 + b1, yy + 0.6, z0, z0 + bz))
                else:
                    xx = x0 if s == "w" else x1
                    ops.append((f"{s} big door", xx - 0.6, y0 + b0, xx + 0.6, y0 + b1, z0, z0 + bz))
        V.append("                    openings: [")
        for n_, a, c, d, e, f, g in ops:
            V.append(f'                        (name: "{n_}", min: ({fmt(a)}, {fmt(c)}, {fmt(f)}), max: ({fmt(d)}, {fmt(e)}, {fmt(g)})),')
        V.append("                    ],")
        V.append("                    // windows all round: the sun comes in through them, the lamps carry the rest")
        V.append("                    ambient: 0.3,")
        V.append(f"                    ambient_srgb: Some(({fmt(light[0])}, {fmt(light[1])}, {fmt(light[2])})),")
        V.append("                    sun: 0.6,")
        V.append("                    occlude_sun: false,")
        V.append("                    fog_start_m: 120.0,")
        V.append("                    fog_end_m: 600.0,")
        V.append("                    fog_brightness: 0.6,")
        V.append("                ),")
V += ["            ],", "        ),"]
open(PROP, "w", encoding="utf-8", newline="\n").write("\n".join(V) + "\n")
print(sum(1 for l in V if l.strip().startswith("name: \"") and "storey" in l), "interior volumes proposed")
