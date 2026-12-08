"""HULLFALL (design/maps/colony_wreck): the layout's single source of truth for the plan, the section and the
distance tables in MAP.md. A proposal: every number is a starting value.

Design frame: metres, x east, y north, z up, origin at the play area's south-west corner (as Landfall Valley).
The impact scar runs in a straight line from its first touch (s = 0) toward the south-west; `s` is metres along it,
`t` metres across it, positive to its south-east side.
"""
import math

W, H = 1000.0, 800.0            # play area
SPRINT = 7.0                    # movement.ron speed.sprint

# ---------------------------------------------------------------- the scar's axis
S0 = (870.0, 640.0)
D = (-0.829, -0.559)            # along the scar (toward the south-west)
N = (0.559, -0.829)             # across it (toward the south-east)


def q(s, t=0.0):
    """A point s metres along the scar and t across it."""
    return (S0[0] + D[0] * s + N[0] * t, S0[1] + D[1] * s + N[1] * t)


def st(p):
    """The inverse of q."""
    dx, dy = p[0] - S0[0], p[1] - S0[1]
    return (dx * D[0] + dy * D[1], dx * N[0] + dy * N[1])


# the scar's half width along s (floor at -4, walls ~30 deg, berms +3 just outside)
SCAR_W = [(0, 10), (40, 26), (110, 30), (250, 28), (440, 34), (560, 30), (640, 24), (645, 24)]

# hull sections: (id, name, s0, s1, t0, t1)
HULLS = [
    ("tail", "THE TAIL", 30, 105, -22, 22),
    ("aft", "HOLD AFT", 250, 335, -15, 15),
    ("fore", "HOLD FORE", 349, 434, -13, 17),
    ("bow", "THE BOW", 560, 649, -16, 16),
]
BOW_STAGES = [  # (stage, raid clock, pitch deg, slide m)
    (0, "start", 10, 0),
    (1, "07:00", 14, 4),
    (2, "14:00", 18, 8),
    (3, "20:00", 22, 12),
]
EMBER = (110, 245)              # the Ember Field, s range
FURROW = (434, 560)
SPAR = (520, 560)               # the keel spar under the bow's broken end
LIP_S, GORGE_W = 645.0, 34.0    # the gorge's east rim on the axis, and its width
ANVIL = (658.0, 668.0, -8.0)    # rock stack in the gorge (s0, s1, top z)

# fires in the Ember Field: (id, s, t, radius, phase s) on a 90 s cycle
FIRES = [("F1", 120, -12, 6, 0), ("F2", 140, 14, 5, 22), ("F3", 160, -2, 7, 45), ("F4", 180, 18, 5, 67),
         ("F5", 196, -18, 6, 11), ("F6", 212, 6, 6, 56), ("F7", 228, -8, 5, 33), ("F8", 240, 20, 4, 78)]

# ---------------------------------------------------------------- the river gorge (34 m wide, floor -12)
RIVER = [(200, 800), (235, 640), (265, 470), (300, 330), (321, 270), (360, 190), (420, 100), (455, 0)]


def river_x(y):
    for (x0, y0), (x1, y1) in zip(RIVER, RIVER[1:]):
        if y1 <= y <= y0:
            f = (y0 - y) / (y0 - y1)
            return x0 + f * (x1 - x0)
    return RIVER[-1][0]


def west(p):
    return p[0] < river_x(p[1])


CROSSINGS = {
    "FB": ("Gorge Footbridge", (242, 610)),
    "LB": ("Logging Bridge", (412, 108)),
    "AN": ("The Anvil (west-bound only until settle 2)", q(663, 0)),
}

# ---------------------------------------------------------------- places
LANTERN = q(391.5, 120)
POIS = {
    # id: (name, point, loot tier)
    "tail": ("The Tail", q(67.5, 0), "L3"),
    "ember": ("Ember Field", q(177, 0), "L2"),
    "aft": ("Hold Aft", q(292.5, 0), "L3"),
    "fore": ("Hold Fore", q(391.5, 2), "L3-L4"),
    "furrow": ("The Furrow", q(495, 0), "L2"),
    "bow": ("The Bow", q(605, 0), "L3"),
    "lantern": ("The Lantern", LANTERN, "L4"),
    "camp": ("Recovery Camp", (540, 600), "L2-L3"),
    "lookout": ("Fire Lookout", (430, 735), "L1-L2"),
    "pinewatch": ("Pinewatch", (905, 430), "L2"),
    "sawmill": ("Sawmill", (485, 135), "L2"),
    "lifeboat": ("The Lifeboat", (742, 196), "L3"),
    "ranger": ("Ranger Post", (118, 520), "L1-L2"),
}
EXTRACTS = {
    # id: (name, point, kind, for whom, condition)
    "E1": ("Logging Landing", (58, 198), "always", "east spawns",
           "always open: the forestry crew's survey beam mast at the landing"),
    "E2": ("Ridge Mast", (700, 762), "conditional", "everyone",
           "insert a FUEL CELL; 45 s warm-up, then open 4 min for anyone"),
    "E3": ("The Lantern", LANTERN, "event", "everyone",
           "wake the Lantern (breaker + junction, 60 s spin-up); open 90 s, once a raid"),
    "E4": ("Bow Crew Pad", q(620, 0), "conditional", "everyone",
           "no backpack; dies at the third settle (20:00)"),
    "E5": ("Supply Dish", (976, 118), "always", "west spawns",
           "always open: Pinewatch's supply receiver at the forest edge"),
}
SPAWNS = {
    # id: (name, side, rect x0, y0, x1, y1, sixteen-only)
    "S1": ("North-West Woods", "W", 0, 600, 16, 700, False),
    "S2": ("Gorge West", "W", 0, 330, 16, 430, False),
    "S3": ("South-West Pines", "W", 250, 0, 350, 16, False),
    "S4": ("North-East Woods", "E", 850, 784, 950, 800, False),
    "S5": ("East Edge", "E", 984, 250, 1000, 350, False),
    "S6": ("South-East Woods", "E", 760, 0, 860, 16, False),
    "S7": ("Far South-West", "W", 0, 40, 16, 120, True),
    "S8": ("Ridge Top", "E", 500, 784, 600, 800, True),
}
SIDE_EXTRACTS = {"W": ["E5"], "E": ["E1"]}
SHARED_EXTRACTS = ["E2", "E3", "E4"]

ZIPLINES = [  # (id, from (x, y, z), to (x, y, z), note)
    ("Z1", (430, 735, 40), (532, 612, 5), "Lookout platform to the Recovery Camp"),
    ("Z2", q(521, -14) + (24,), (262, 392, 3), "Furrow derrick across the gorge to the west bank"),
    ("Z3", q(70, -20) + (28,), (902, 512, 2), "Tail roof to the east woods"),
    ("Z4", (652, 702, 22), q(300, -8) + (16,), "ridge spur below the Mast down onto Hold Aft's top deck"),
]

ROADS = [
    ("Forest Road", [(1000, 470), (905, 430), (884, 520), (930, 625), (898, 700), (780, 692), (650, 652), (548, 606),
                     (420, 572), (300, 600), (248, 610)]),
    ("South Road", [(905, 430), (830, 330), (745, 232), (605, 160), (485, 128), (412, 108), (330, 138), (180, 170),
                    (58, 198)]),
    ("Recovery Track", [(548, 600), (600, 540), q(260, -36)]),
    ("West Bank Track", [(242, 610), (150, 560), (118, 520), (90, 380), (70, 260), (58, 198)]),
]
# the salvage crawler's loop (scripted mover): out of the camp, down into the scar, east along its north side to the
# Tail, back west along its south side to the Furrow, up the Recovery Track's spur and home.
CRAWLER = [(548, 596), (600, 540), q(260, -24), q(200, -22), q(130, -24), q(112, -2), q(130, 22), q(200, 22),
           q(300, 22), q(400, 25), q(470, 20), q(480, -20), q(420, -26), q(330, -24), q(270, -30), (600, 540),
           (548, 596)]
CRAWLER_SPEED = 2.5
CRAWLER_STOPS = 4 * 20.0

# PvE groups: (kind, point, label)
PVE = [
    ("dogs", q(170, -6), "3 dogs"), ("drone", q(200, 10), "2 drones"),
    ("turret", q(300, -15), "deck turret"), ("turret", q(420, 17), "deck turret"),
    ("dogs", q(380, 6), "2 dogs"), ("walker", q(55, 8), "cargo walker"), ("dogs", q(80, -10), "2 dogs"),
    ("walker", (556, 618), "cargo walker"), ("turret", (520, 588), "camp turret"),
    ("dogs", (650, 690), "patrol pair"), ("dogs", (760, 330), "patrol pair"),
]
AI_PLAYERS = [(540, 592), (898, 438), (490, 140), (118, 528), (742, 204)]
BOSS_LAIRS = [("crater", LANTERN, 0.5), ("bridge", q(636, 0), 0.3), ("core", q(60, 0), 0.2)]


def path_len(pts):
    return sum(math.dist(a, b) for a, b in zip(pts, pts[1:]))


def route(a, b, stage=0):
    """Shortest straight-leg route from a to b on foot, through a gorge crossing when they are on opposite banks."""
    if west(a) == west(b):
        return math.dist(a, b), ""
    best = None
    for cid, (_, c) in CROSSINGS.items():
        if cid == "AN" and west(a) and stage < 2:
            continue  # the Anvil only goes west until the bow's nose comes down to it
        d = math.dist(a, c) + math.dist(c, b)
        if best is None or d < best[0]:
            best = (d, cid)
    return best


def spawn_centre(sid):
    _, _, x0, y0, x1, y1, _ = SPAWNS[sid]
    return ((x0 + x1) / 2, (y0 + y1) / 2)


def table():
    rows = []
    for sid, (name, side, *_r, sixteen) in SPAWNS.items():
        p = spawn_centre(sid)
        cells = []
        for target in ["fore", "bow", "tail", "lantern"]:
            d, via = route(p, POIS[target][1])
            cells.append(f"{d / SPRINT:.0f} s" + (f" ({via})" if via else ""))
        ex = []
        for e in SIDE_EXTRACTS[side] + SHARED_EXTRACTS:
            d, via = route(p, EXTRACTS[e][1])
            ex.append(f"{e} {d / SPRINT:.0f} s" + (f" ({via})" if via else ""))
        rows.append((sid, name + (" (16 only)" if sixteen else ""), side, cells, ex))
    return rows


if __name__ == "__main__":
    print("bow stages:")
    for k, clock, pitch, slide in BOW_STAGES:
        th = math.radians(pitch)
        over = 4 + slide
        back = 86 - slide
        tip = (LIP_S + over * math.cos(th), -2 - over * math.sin(th))
        stern = (LIP_S - back * math.cos(th), -2 + back * math.sin(th))
        print(f"  stage {k} {clock}: pitch {pitch}, tip s {tip[0]:.1f} z {tip[1]:.1f}, stern s {stern[0]:.1f} z {stern[1]:.1f}")
    print("crawler loop:", round(path_len(CRAWLER)), "m,", round(path_len(CRAWLER) / CRAWLER_SPEED + CRAWLER_STOPS), "s")
    for zid, a, b, note in ZIPLINES:
        h = math.dist(a[:2], b[:2])
        print(f"  {zid}: {h:.0f} m across, drop {a[2] - b[2]:.0f} m, {math.degrees(math.atan2(a[2] - b[2], h)):.1f} deg, {note}")
    for p in POIS.values():
        print(" ", p[0], tuple(round(v) for v in p[1]))
    for e in EXTRACTS.values():
        print(" ", e[0], tuple(round(v) for v in e[1]))
    for row in table():
        print(row)
    print("tail-fore", math.dist(POIS['tail'][1], POIS['fore'][1]))
    print("lookout->fore", math.dist(POIS['lookout'][1], POIS['fore'][1]), "lookout->lantern",
          math.dist(POIS['lookout'][1], LANTERN), "mast->aft", math.dist((700, 762), POIS['aft'][1]))
    ids = list(SPAWNS)
    for i, a in enumerate(ids):
        for b in ids[i + 1:]:
            d = math.dist(spawn_centre(a), spawn_centre(b))
            if d < 300:
                print("  close spawns", a, b, round(d))
    print("fore->lantern", math.dist(POIS['fore'][1], LANTERN), "camp->aft", math.dist((540, 600), POIS['aft'][1]))
