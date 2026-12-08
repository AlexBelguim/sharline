"""Draws plan.svg / plan.png and section.svg / section.png for CHARTER CROSS (the capital city centre), and prints the
tables MAP.md uses (areas, floor areas, shop fronts, travel times, what a curfew changes, ziplines, the buses,
sightlines with what blocks them).

The plan's decorations of the core (paving, fountains, ribs, machine patrols, labels) are written in the v0.1 frame
and drawn inside `core_frame()`, which moves them CORE_DX east, as layout.py moved the core. Everything read from
layout.py is in the final frame.

    cd "F:/git/val etf/design/maps/capital_city/src"
    PYTHONIOENCODING=utf-8 python make_plan.py

PNG rendering uses headless Chrome (cairosvg is not installed on this PC).
"""
import heapq
import math
import os
import subprocess
from contextlib import contextmanager

import numpy as np

from layout import *  # noqa: F401,F403

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
CHROME = r"C:/Program Files/Google/Chrome/Application/chrome.exe"

SPRINT = 7.0
GRID_DETOUR = 1.2  # street grids: a walk is about 1.2 x the straight line between two points

# ================================================================================================ numbers


def node(n):
    _, x, y, z = NODES[n]
    return np.array([x, y, z], float)


def zip_time(a, b):
    """Seconds on a zipline from a to b (movement.ron zipline: 11 - 15 * dir.z, clamped to 8..13 m/s), +1 s to hook."""
    d = b - a
    L = float(np.linalg.norm(d))
    v = min(max(11.0 - 15.0 * d[2] / L, 8.0), 13.0)
    return L / v + 1.0, L, v


def overline_ride():
    a, b = np.array(OVERLINE["a"], float), np.array(OVERLINE["b"], float)
    span = float(np.linalg.norm(a - b))
    ride = span / OVERLINE["speed"] + 2 * OVERLINE["ease_s"]
    period = 2 * (ride + OVERLINE["dwell_s"])        # one train's round trip
    headway = period / OVERLINE["trains"]            # two trains on two tracks: a departure from each station
    return span, ride, period, headway


def edge_cost(a, b, kind):
    pa, pb = node(a), node(b)
    h = float(np.linalg.norm(pb[:2] - pa[:2]))
    dz = pb[2] - pa[2]
    if kind in ("walk", "shop", "sqgate", "skyway", "alley", "vault"):
        return h * GRID_DETOUR / SPRINT + max(dz, 0) * 0.7 + max(-dz, 0) * 0.2
    if kind == "lift":
        return 15.0 + abs(dz) / 2.0 + 4.0          # an average wait, the ride, the doors
    if kind == "gondola":
        rise = GONDOLA["z"][1] - GONDOLA["z"][0]
        return 40.0 + rise / GONDOLA["speed"]       # it runs a 2 x 30 s + 2 x 12 s cycle: wait 40 s on average
    if kind == "overline":
        span, ride, period, headway = overline_ride()
        return headway / 2 + ride
    if kind == "zip":
        return zip_time(pa, pb)[0]
    if kind == "jet":
        return h / SPRINT * 1.2 + 2.0
    raise ValueError(kind)


NORMAL_SKIP = ("alley", "vault")
CURFEW_SKIP = ("shop", "sqgate", "skyway", "overline")


def graph(skip):
    g = {k: [] for k in NODES}
    for a, b, kind, _ in EDGES:
        if kind in skip:
            continue
        g[a].append((b, edge_cost(a, b, kind)))
        g[b].append((a, edge_cost(b, a, kind)))
    return g


def dijkstra(g, src):
    dist = {src: 0.0}
    q = [(0.0, src)]
    while q:
        d, u = heapq.heappop(q)
        if d > dist.get(u, 1e9):
            continue
        for v, w in g[u]:
            nd = d + w
            if nd < dist.get(v, 1e9):
                dist[v] = nd
                heapq.heappush(q, (nd, v))
    return dist


# ------------------------------------------------------------------------------------------------ sight


def obstacles():
    """(name, x0, y0, x1, y1, z0, z1) boxes that block sight, from the buildings, towers, the viaduct and its piers."""
    out = []
    for bid, (name, (x0, y0, x1, y1), h, kind, *_r) in BUILDINGS.items():
        if kind in ("open", "yard"):
            continue
        out.append((name, x0, y0, x1, y1, -20.0, float(h)))
    for tid, (name, (x0, y0, x1, y1), h) in TOWERS.items():
        out.append((name, x0, y0, x1, y1, -20.0, float(h)))
    for sc in SCREENS:
        out.append(sc)
    vx = OVERLINE_X
    out.append(("the Overline viaduct deck", vx - 6, 0, vx + 6, H_M, 10.8, 12.4))
    for y in range(15, int(H_M), 30):
        out.append(("the viaduct's piers", vx - 1.2, y - 1.2, vx + 1.2, y + 1.2, -1.0, 11.0))
    return out


OBST = obstacles()


def blocked_by(a, b, skip_m=1.5):
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    hits = []
    for t in np.arange(skip_m, L - skip_m, 0.5):
        p = a + (b - a) * (t / L)
        x, y, z = p
        for name, x0, y0, x1, y1, z0, z1 in OBST:
            if x0 <= x <= x1 and y0 <= y <= y1 and z0 <= z <= z1:
                hits.append(name)
        if (x - DOME["c"][0]) ** 2 + (y - DOME["c"][1]) ** 2 < DOME["r"] ** 2:
            d = math.hypot(x - DOME["c"][0], y - DOME["c"][1])
            if z < 14 + math.sqrt(DOME["r"] ** 2 - d * d) * (DOME["z"] - 14) / DOME["r"]:
                hits.append("the Hall's dome")
        for name, bx, by, r, z0, z1 in BLOCKERS:
            if (x - bx) ** 2 + (y - by) ** 2 < r * r and z0 <= z <= z1:
                hits.append(name)
    seen = []
    for h in hits:
        if h not in seen:
            seen.append(h)
    return L, seen


# ------------------------------------------------------------------------------------------------ areas


def raster():
    """A 1 m raster of the map: what each square metre is (for the area table)."""
    W, H = int(W_M), int(H_M)
    lab = np.full((H, W), "ground", dtype=object)

    def fill(r, v):
        x0, y0, x1, y1 = [int(round(c)) for c in r]
        lab[max(y0, 0):min(y1, H), max(x0, 0):min(x1, W)] = v

    for name, r, kind in STREETS:
        fill(r, {"road": "street", "avenue": "street", "lane": "street", "promenade": "street", "alley": "alley",
                 "plaza": "plaza", "market": "plaza", "garden": "garden"}[kind])
    for bid, (name, r, h, kind, *_r) in BUILDINGS.items():
        fill(r, {"civic": "civic", "enter": "enter", "shops": "shops", "open": "open", "shell": "sealed",
                 "tower": "sealed", "yard": "ground"}[kind])
    for r in (RIVER, CUT, WEST_CLIP, EAST_CLIP):
        fill(r, "oob")
    return lab


def tables():
    out = []
    # ---- areas
    lab = raster()
    total = lab.size
    names = [("street", "Streets, lanes and the Embankment"),
             ("plaza", "Plazas and the Saltmarket (the square, Brand Plaza)"),
             ("garden", "Assembly Gardens"), ("alley", "Back alleys (gated)"), ("ground", "Pavements, forecourts, yards, courts"),
             ("civic", "Civic buildings (enterable, hot zone)"), ("enter", "Enterable buildings"),
             ("shops", "Shophouse and tenement blocks"),
             ("open", "Open structures (car park, frame, sheds, garage, depot)"),
             ("sealed", "Sealed buildings and tower podiums"), ("oob", "Out of bounds (river, Cut, edges)")]
    out.append("| Footprint (from `layout.py`) | km² | Share |")
    out.append("|---|---|---|")
    for k, n in names:
        c = int((lab == k).sum())
        out.append(f"| {n} | {c / 1e6:.3f} | {100 * c / total:.0f} % |")
    out.append(f"| **Total** | **{total / 1e6:.3f}** | |")
    out.append("")
    # ---- floor areas of what can be entered
    out.append("| Building | Footprint m² | Floors (z) | Gross floor m² |")
    out.append("|---|---|---|---|")
    gross_all = 0.0
    for bid, (name, (x0, y0, x1, y1), h, kind, tier, floors, note) in BUILDINGS.items():
        if kind not in ("civic", "enter", "open", "shops"):
            continue
        fp = (x1 - x0) * (y1 - y0)
        fl = [(f, 1.0) if not isinstance(f, tuple) else f for f in floors]
        inner = [(z, fr) for z, fr in fl if z < h] or [(0, 1.0)]
        k = 0.5 if kind == "shops" else 1.0   # about half of the shop units open
        g = fp * sum(fr for _z, fr in inner) * k
        gross_all += g
        zs = ", ".join(f"{z:g}" + ("" if fr == 1.0 else f" ({fr:.0%})") for z, fr in inner)
        out.append(f"| {name} | {fp:,.0f} | {zs} | {g:,.0f} |")
    for nm, r in [("Metro concourse", CONCOURSE), ("Metro platform", PLATFORM), ("Treasury", TREASURY)]:
        fp = (r[2] - r[0]) * (r[3] - r[1])
        gross_all += fp
        out.append(f"| {nm} | {fp:,.0f} | {r[4]:g} | {fp:,.0f} |")
    out.append(f"| **Total** | | | **{gross_all:,.0f}** |")
    out.append("")
    # ---- shop fronts
    n = {"O": 0, "S": 0, "C": 0}
    for i, (bid, street, r, ax) in enumerate(SHOP_FRONTS):
        for s in shop_units(r, ax, i):
            n[s[1]] += 1
    tot = sum(n.values())
    out.append(f"Shop units: {tot}: {n['O']} open, {n['C']} open with a curfew shutter, {n['S']} shuttered for good.")
    out.append("")
    # ---- travel times
    g = graph(NORMAL_SKIP)
    gc = graph(CURFEW_SKIP)
    pois = ["square", "exch", "plat", "hall", "lattice", "watch", "market", "wren", "fitout", "larkspur", "arcade",
            "haldenstn", "brand", "depot", "cooper", "salt", "garage", "coldhub"]
    short = {"square": "Square", "exch": "Exchange", "plat": "Metro", "hall": "Hall", "lattice": "Lattice",
             "watch": "Watch Ho.", "market": "Market", "wren": "Wren Ct", "fitout": "Fit-Out", "larkspur": "Larkspur",
             "arcade": "Arcade", "haldenstn": "Halden Stn", "brand": "Brand Pl.", "depot": "Depot",
             "cooper": "Cooper Yds", "salt": "Saltmkt", "garage": "Bus gar.", "coldhub": "Coldline"}
    out.append("| from \\ to | " + " | ".join(short[p] for p in pois) + " |")
    out.append("|---" * (len(pois) + 1) + "|")
    for a in pois:
        d = dijkstra(g, a)
        out.append(f"| **{short[a]}** | " + " | ".join("–" if a == b else f"{d[b]:.0f}" for b in pois) + " |")
    out.append("")
    out.append("Corner to corner: " + ", ".join(
        f"{NODES[a][0]} > {NODES[b][0]} {dijkstra(g, a)[b]:.0f} s" for a, b in [("S1", "S7"), ("S3", "S5")]))
    out.append("")
    # ---- the curfew
    out.append("| Trip | Normal | In a curfew | Why |")
    out.append("|---|---|---|---|")
    for a, b, why in [("latticeF4", "larkterr", "the Skyway shuts: down to the street and up again"),
                      ("larkterr", "mercerstn", "SB4 and SB5 shut"),
                      ("lattice", "rowshops", "Lamp Alley's gate opens"),
                      ("square", "plat", "the square's stairs shut; the Exchange's stay open"),
                      ("wren", "quayshops", "Tanner Alley opens"),
                      ("hallroofE", "treasury", "the Treasury dock opens"),
                      ("blvd_e", "arcade", "the Arcade's street doors shut"),
                      ("hall", "treasury", "the time lock opens")]:
        d1, d2 = dijkstra(g, a).get(b, float("inf")), dijkstra(gc, a).get(b, float("inf"))
        f = lambda d: "shut" if d == float("inf") else f"{d:.0f} s"
        out.append(f"| {NODES[a][0]} > {NODES[b][0]} | {f(d1)} | {f(d2)} | {why} |")
    out.append("")
    # ---- spawns
    out.append("| Spawn | Side | to the Square | nearest POI | Extracts (s to the extract point) |")
    out.append("|---|---|---|---|---|")
    big = ["square", "exch", "hall", "lattice", "watch", "market", "wren", "fitout", "larkspur", "arcade", "brand",
           "depot", "carpark", "rowshops", "quayshops", "registry", "gardens", "coal", "cooper", "cooperN", "cooperK",
           "boatyard", "chandlers", "kilnterr", "kilnworks", "salt", "salthall", "garage", "kilncourt", "coldhub",
           "coldquay", "lorryyard"]
    for s in ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8"]:
        d = dijkstra(g, s)
        near = min(big, key=lambda p: d[p])
        side = SPAWN_SIDE[s]
        ex = "; ".join(f"{x} {d[EXTRACTS[x][1]]:.0f}" for x in SIDE_EXTRACTS[side])
        out.append(f"| {NODES[s][0]} | {side} | {d['square']:.0f} s | {NODES[near][0]} {d[near]:.0f} s | {ex} |")
    out.append("")
    # ---- ziplines, the Overline
    out.append("| Line | From > to | Length | Drop | Down: speed, time | Up: speed, time |")
    out.append("|---|---|---|---|---|---|")
    for k, (a, b, note) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        t1, L, v1 = zip_time(pa, pb)
        t2, _, v2 = zip_time(pb, pa)
        down, up = ((v1, t1), (v2, t2)) if pb[2] <= pa[2] else ((v2, t2), (v1, t1))
        out.append(f"| {k} | {NODES[a][0]} (z {pa[2]:g}) > {NODES[b][0]} (z {pb[2]:g}) | {L:.0f} m | "
                   f"{abs(pa[2] - pb[2]):.0f} m | {down[0]:.1f} m/s, {down[1]:.0f} s | {up[0]:.1f} m/s, {up[1]:.0f} s |")
    out.append("")
    span, ride, period, headway = overline_ride()
    out.append(f"Overline: span {span:.0f} m, a ride {ride:.0f} s, a train's round trip {period:.0f} s, "
               f"a departure from each station every {headway:.0f} s.")
    for k, (a, b, note) in SKYWAY.items():
        out.append(f"- {k}: {math.dist(a[:2], b[:2]):.0f} m, z {a[2]:g} > {b[2]:g}: {note}")
    out.append("")
    # ---- the buses
    out.append("| Bus | Loop | Length | Cruise | Stops | A lap | Passes |")
    out.append("|---|---|---|---|---|---|---|")
    for k, (name, corners, stops, note) in BUSES.items():
        L, lap = bus_lap(corners, stops)
        out.append(f"| {k} | {name} | {L:.0f} m | {BUS['speed']:g} m/s | "
                   f"{', '.join(s[2] for s in stops)} ({BUS['stop_s']:g} s each) | {lap:.0f} s | {note} |")
    out.append("")
    # ---- sightlines
    out.append("| Line | Length | What | Broken by (computed from the layout) |")
    out.append("|---|---|---|---|")
    for k, a, b, what in SIGHTLINES:
        L, hits = blocked_by(a, b)
        out.append(f"| {k} | {L:.0f} m | {what} | {', '.join(hits) if hits else '**open**'} |")
    print("\n".join(out))


def bus_lap(corners, stops):
    """A bus loop's length (corners rounded with BUS corner_r) and its lap time: cruise, a stop and start at each
    stop (accel and decel cost v / a extra seconds each), and the corners taken at half speed."""
    r = BUS["corner_r"]
    L = sum(math.dist(corners[i], corners[(i + 1) % len(corners)]) for i in range(len(corners)))
    L -= len(corners) * (2 - math.pi / 2) * r
    v, a = BUS["speed"], BUS["accel"]
    lap = L / v + len(stops) * (BUS["stop_s"] + v / a) + len(corners) * (math.pi / 2 * r) / v
    return L, lap


def shop_units(r, ax, seed):
    x0, y0, x1, y1 = r
    L = (x1 - x0) if ax == "x" else (y1 - y0)
    n = max(1, int(round(L / 9.0)))
    w = L / n
    units = []
    for i in range(n):
        s = SHOP_PATTERN[(i + seed * 5) % len(SHOP_PATTERN)]
        if ax == "x":
            units.append(((x0 + i * w, y0, x0 + (i + 1) * w, y1), s))
        else:
            units.append(((x0, y0 + i * w, x1, y0 + (i + 1) * w), s))
    return units


# ================================================================================================ drawing

S = 2.0
OX, OY = 40, 96
MAP_W, MAP_H = W_M * S, H_M * S
CW, CH = int(OX + MAP_W + 22 + 440), int(OY + MAP_H + 64)
_DX = 0.0


@contextmanager
def core_frame():
    """Draw with the v0.1 core's literal numbers: X() adds CORE_DX while inside."""
    global _DX
    _DX = CORE_DX
    try:
        yield
    finally:
        _DX = 0.0


def X(x):
    return OX + (x + _DX) * S


def Y(y):
    return OY + (H_M - y) * S


def P(p):
    return f"{X(p[0]):.1f},{Y(p[1]):.1f}"


def path(pts, close=True):
    return "M" + " L".join(P(p) for p in pts) + (" Z" if close else "")


INK = "#1E1A24"
COL = dict(ground="#E6DFCF", street="#8E98AA", lane="#A2AAB8", avenue="#8892A5", promenade="#E6D6B2",
           alley="#C3B49A", plaza="#F2E7CC", market="#EADBB8", garden="#A9C98A", river="#4DB6CB", cut="#6E7380",
           bus="#C8D63A",
           civic="#FFF1C2", enter="#FBF8F0", shops="#F2D7A6", open="#E2E2E2", shell="#B8BECB", podium="#A9B0BF",
           tower="#5F6779", viaduct="#D2D5DB", metro="#18B6C9", skyway="#7FC8F0",
           zip="#7A3FD0", jet="#F08A12", mover="#FFD23F", extract="#1E9E55", west="#138E9E", east="#E0503A",
           boss="#D7263D", enemy="#B3122E", shopO="#FFD23F", shopC="#FF8A3D", shopS="#5E6270", train="#E23D2E")
FONT = "Segoe UI, Arial, Helvetica, sans-serif"


class Svg:
    def __init__(self, w, h):
        self.w, self.h, self.o = w, h, []

    def add(self, s):
        self.o.append(s)

    def text(self, x, y, s, size=15, weight="normal", fill=INK, anchor="start", halo=True, style="normal"):
        h = 'stroke="#FFFFFF" stroke-width="3.6" stroke-linejoin="round" paint-order="stroke"' if halo else ""
        self.add(f'<text x="{x:.1f}" y="{y:.1f}" font-family="{FONT}" font-size="{size}" font-weight="{weight}" '
                 f'font-style="{style}" fill="{fill}" text-anchor="{anchor}" {h}>{s}</text>')

    def rect(self, r, fill, stroke=INK, sw=1.6, extra=""):
        x0, y0, x1, y1 = r
        self.add(f'<rect x="{X(x0):.1f}" y="{Y(y1):.1f}" width="{(x1 - x0) * S:.1f}" height="{(y1 - y0) * S:.1f}" '
                 f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}" {extra}/>')

    def save(self, name, defs=""):
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" '
               f'viewBox="0 0 {self.w} {self.h}"><defs>{defs}</defs>' + "\n".join(self.o) + "</svg>")
        p = os.path.join(OUT, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(svg)
        return p


DEFS = f"""
<pattern id="hatch" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <line x1="0" y1="0" x2="0" y2="10" stroke="{COL['boss']}" stroke-width="3" stroke-opacity="0.45"/></pattern>
<pattern id="sealed" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">
  <rect width="7" height="7" fill="{COL['tower']}"/>
  <line x1="0" y1="0" x2="0" y2="7" stroke="#8890A2" stroke-width="2"/></pattern>
<pattern id="cuthatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <rect width="8" height="8" fill="{COL['cut']}"/>
  <line x1="0" y1="0" x2="0" y2="8" stroke="#555A66" stroke-width="2"/></pattern>
<marker id="arrz" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0,0 L10,5 L0,10 z" fill="{COL['zip']}"/></marker>
<marker id="arrj" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">
  <path d="M0,0 L10,5 L0,10 z" fill="{COL['jet']}"/></marker>
"""


def hexagon(svg, x, y, label, r=13):
    pts = " ".join(f"{x + r * math.cos(math.radians(a)):.1f},{y + r * math.sin(math.radians(a)):.1f}"
                   for a in range(0, 360, 60))
    svg.add(f'<polygon points="{pts}" fill="{COL["mover"]}" stroke="{INK}" stroke-width="2"/>')
    svg.text(x, y + 4.5, label, size=11.5, weight="bold", anchor="middle", halo=False)


def extract_badge(svg, x, y, label):
    svg.add(f'<rect x="{x-17:.1f}" y="{y-12:.1f}" width="34" height="24" rx="6" fill="{COL["extract"]}" '
            f'stroke="{INK}" stroke-width="2"/>')
    svg.text(x, y + 5.5, label, size=14, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)


def spawn_badge(svg, x, y, label, side):
    c = COL["west"] if side == "W" else COL["east"]
    svg.add(f'<polygon points="{x:.1f},{y-14:.1f} {x+13:.1f},{y+9:.1f} {x-13:.1f},{y+9:.1f}" fill="{c}" '
            f'stroke="{INK}" stroke-width="2"/>')
    svg.text(x, y + 5, label[1:], size=11, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)


def enemy(svg, x, y, label, shape="circle"):
    if shape == "square":
        svg.add(f'<rect x="{x-8:.1f}" y="{y-8:.1f}" width="16" height="16" fill="{INK}" stroke="{COL["enemy"]}" '
                f'stroke-width="2.5"/>')
        svg.text(x, y + 4.5, label, size=10.5, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)
    else:
        svg.add(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="9.5" fill="{COL["enemy"]}" stroke="{INK}" stroke-width="1.8"/>')
        svg.text(x, y + 4.2, label, size=10, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)


def draw_plan():
    svg = Svg(CW, CH)
    svg.add(f'<rect width="{CW}" height="{CH}" fill="#FBF6EC"/>')
    svg.add(f'<clipPath id="mapclip"><rect x="{OX}" y="{OY}" width="{MAP_W}" height="{MAP_H}"/></clipPath>')
    svg.add('<g clip-path="url(#mapclip)">')
    svg.rect((0, 0, W_M, H_M), COL["ground"], sw=0)
    # ---- out of bounds
    svg.rect(RIVER, COL["river"], sw=0)
    for x in range(20, int(W_M), 60):
        svg.add(f'<path d="M{X(x):.1f},{Y(11):.1f} q{8*S:.1f},-6 {16*S:.1f},0 t{16*S:.1f},0" stroke="#E8F7FA" '
                f'stroke-width="1.6" fill="none"/>')
    svg.rect(CUT, "url(#cuthatch)", sw=0)
    svg.rect((642, 4, 668, 22), COL["promenade"], sw=1.6)       # the water-taxi pier
    svg.rect((70, 4, 96, 22), "#B9A987", sw=1.4)                # the Boatyard's slipway
    svg.rect((830, 6, 870, 22), COL["promenade"], sw=1.6)       # the Coldline's barge dock
    for r in (WEST_CLIP, EAST_CLIP):
        svg.rect(r, "#C9C2B2", sw=0)
    # ---- streets
    for name, r, kind in STREETS:
        c = {"road": COL["street"], "avenue": COL["avenue"], "lane": COL["lane"], "promenade": COL["promenade"],
             "alley": COL["alley"], "plaza": COL["plaza"], "market": COL["market"], "garden": COL["garden"]}[kind]
        svg.rect(r, c, sw=0)
    # the boulevard's median with its trees, lane marks
    for r in [(10, 300, 118, 312), (132, 300, 216, 312), (228, 300, 406, 312), (554, 300, 680, 312),
              (698, 300, 880, 312)]:
        svg.rect(r, "#93B77A", sw=0)
    for name, bx, by, r, z0, z1 in BLOCKERS:
        if name == "the median trees":
            svg.add(f'<circle cx="{X(bx):.1f}" cy="{Y(by):.1f}" r="{r*S:.1f}" fill="#6F9A57" stroke="{INK}" '
                    f'stroke-width="1"/>')
    for y in (293, 319, 157, 455, 47, 563, 713):
        svg.add(f'<path d="M{X(10):.1f},{Y(y):.1f} L{X(880):.1f},{Y(y):.1f}" stroke="#FFFFFF" stroke-width="1" '
                f'stroke-dasharray="8 8" stroke-opacity="0.7"/>')
    with core_frame():
        # the square: paving grid, fountains
        for x in range(290, 431, 10):
            svg.add(f'<path d="M{X(x):.1f},{Y(240):.1f} L{X(x):.1f},{Y(376):.1f}" stroke="#E0D2B0" stroke-width="1"/>')
        for y in range(240, 377, 10):
            svg.add(f'<path d="M{X(290):.1f},{Y(y):.1f} L{X(430):.1f},{Y(y):.1f}" stroke="#E0D2B0" stroke-width="1"/>')
        for c in [(316, 346), (404, 346)]:
            svg.add(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{9*S:.1f}" fill="#7FD3E0" stroke="{INK}" '
                    f'stroke-width="1.6"/>')
    # the Charter Stone, the Gate screens, the Queue and the street blockers
    svg.add(f'<circle cx="{X(STONE["c"][0]):.1f}" cy="{Y(STONE["c"][1]):.1f}" r="{STONE["plinth_r"]*S:.1f}" '
            f'fill="#D8C7A6" stroke="{INK}" stroke-width="2"/>')
    svg.add(f'<rect x="{X(STONE["c"][0] - 3):.1f}" y="{Y(STONE["c"][1] + 3):.1f}" width="{6*S:.1f}" height="{6*S:.1f}" '
            f'fill="#EEE8DC" stroke="{INK}" stroke-width="2"/>')
    for name, x0, y0, x1, y1, z0, z1 in SCREENS:
        svg.rect((x0, y0, x1, y1), "#3A3F55", sw=1.4)
    for name, bx, by, r, z0, z1 in BLOCKERS:
        if any(k in name for k in ("vans", "slewed", "crane parked", "checkpoint", "lorr", "barricade", "skip")):
            svg.add(f'<rect x="{X(bx - 4):.1f}" y="{Y(by + 2.2):.1f}" width="{8*S:.1f}" height="{4.4*S:.1f}" '
                    f'fill="#2E5FA8" stroke="{INK}" stroke-width="1.3" rx="2"/>')
        if name.startswith("the Queue"):
            w, h = (16, 4.5) if "buses" in name else (5, 2.4)
            svg.add(f'<rect x="{X(bx - w/2):.1f}" y="{Y(by + h/2):.1f}" width="{w*S:.1f}" height="{h*S:.1f}" '
                    f'fill="#F4F1EA" stroke="{INK}" stroke-width="1.3" rx="2"/>')
        if name == "the Saltmarket's stalls":
            svg.add(f'<rect x="{X(bx - 5):.1f}" y="{Y(by + 2.5):.1f}" width="{10*S:.1f}" height="{5*S:.1f}" '
                    f'fill="#E8B83A" stroke="{INK}" stroke-width="1.2"/>')
        if name == "an Embankment kiosk":
            svg.add(f'<rect x="{X(bx - 3):.1f}" y="{Y(by + 3):.1f}" width="{6*S:.1f}" height="{6*S:.1f}" '
                    f'fill="#F4F1EA" stroke="{INK}" stroke-width="1.2"/>')
    with core_frame():
        for x0, x1, y in [(300, 352, 254), (368, 420, 254), (306, 346, 266), (374, 414, 266)]:
            svg.add(f'<path d="M{X(x0):.1f},{Y(y):.1f} L{X(x1):.1f},{Y(y):.1f}" stroke="{COL["boss"]}" '
                    f'stroke-width="2.2" stroke-dasharray="3 3"/>')
        # Assembly Gardens: hedges and the reflecting pool
        svg.rect((345, 470, 375, 546), "#9FDCE6", sw=1.4)
        for x0, x1 in [(298, 338), (382, 422)]:
            for y0 in (472, 500, 528):
                svg.rect((x0, y0, x1, y0 + 18), "#7FAE68", sw=1.2)
    # ---- buildings
    for bid, (name, r, h, kind, tier, floors, note) in BUILDINGS.items():
        if kind == "yard":
            svg.rect(r, "none", stroke=INK, sw=1.4, extra='stroke-dasharray="5 4"')
            continue
        if kind == "tower":
            svg.rect(r, COL["podium"], sw=1.8)
            continue
        fill = {"civic": COL["civic"], "enter": COL["enter"], "shops": COL["shops"], "open": COL["open"],
                "shell": COL["shell"]}[kind]
        sw = 3.2 if kind in ("civic", "enter") else 1.8
        extra = 'stroke-dasharray="7 4"' if kind == "open" else ""
        svg.rect(r, fill, sw=sw, extra=extra)
    for tid, (name, r, h) in TOWERS.items():
        svg.rect(r, "url(#sealed)", sw=2.2)
    # the dome
    svg.add(f'<circle cx="{X(DOME["c"][0]):.1f}" cy="{Y(DOME["c"][1]):.1f}" r="{DOME["r"]*S:.1f}" fill="#F7E7B4" '
            f'stroke="{INK}" stroke-width="2.4"/>')
    svg.add(f'<circle cx="{X(DOME["c"][0]):.1f}" cy="{Y(DOME["c"][1]):.1f}" r="{8*S:.1f}" fill="#FFF8E0" '
            f'stroke="{INK}" stroke-width="1.6"/>')
    with core_frame():
        # Wren Court's courtyard, Exchange vault ribs, Arcade glass roof, car park ramps, the Fit-Out crane, depot
        svg.rect((150, 62, 232, 112), COL["ground"], sw=1.2)
        for x in range(300, 425, 12):
            svg.add(f'<path d="M{X(x):.1f},{Y(172):.1f} L{X(x):.1f},{Y(232):.1f}" stroke="#C9B98A" stroke-width="1.4"/>')
        for y in range(176, 280, 12):
            svg.add(f'<path d="M{X(452):.1f},{Y(y):.1f} L{X(550):.1f},{Y(y):.1f}" stroke="#9CCFD8" stroke-width="2"/>')
        for y in (360, 400):
            svg.add(f'<path d="M{X(22):.1f},{Y(y):.1f} L{X(80):.1f},{Y(y+22):.1f}" stroke="{INK}" stroke-width="1.4" '
                    f'stroke-dasharray="4 3"/>')
        for x in range(40, 95, 8):
            svg.add(f'<path d="M{X(x):.1f},{Y(476):.1f} L{X(x):.1f},{Y(540):.1f}" stroke="#B0B0B0" stroke-width="1"/>')
        svg.add(f'<circle cx="{X(130):.1f}" cy="{Y(512):.1f}" r="7" fill="#E2B33C" stroke="{INK}" stroke-width="1.6"/>')
        svg.add(f'<path d="M{X(130):.1f},{Y(512):.1f} L{X(60):.1f},{Y(540):.1f}" stroke="#E2B33C" stroke-width="3.5"/>')
        for y in (484, 500, 516, 532):
            svg.add(f'<path d="M{X(592):.1f},{Y(y):.1f} L{X(676):.1f},{Y(y):.1f}" stroke="#7A7F8A" stroke-width="1.4"/>')
        # Registry colonnade
        for x in range(384, 470, 7):
            for y in (60, 148):
                svg.add(f'<rect x="{X(x)-2:.1f}" y="{Y(y)-2:.1f}" width="4" height="4" fill="{INK}"/>')
    svg.rect(EXCHANGE_CANOPY[:4], "#E9E1CC", sw=1.4)
    # the new districts: the bus garage's bays, the Coldline's docks, the Boatyard's hulls, the lorry yard
    for x in range(508, 672, 14):
        svg.rect((x, 584, x + 4, 622), "#C8D63A", sw=1.0)
    for y in range(176, 280, 14):
        svg.rect((820, y, 826, y + 8), "#7A7F8A", sw=1.0)
    for x, y in [(72, 80), (92, 80), (72, 116), (92, 116)]:
        svg.add(f'<ellipse cx="{X(x):.1f}" cy="{Y(y):.1f}" rx="{5*S:.1f}" ry="{12*S:.1f}" fill="#F4F1EA" '
                f'stroke="{INK}" stroke-width="1.2"/>')
    for x, y in [(836, 600), (860, 600), (836, 640), (860, 640), (848, 680)]:
        svg.rect((x - 4, y - 9, x + 4, y + 9), "#D9DCE3", sw=1.2)
    # shop units
    for i, (bid, street, r, ax) in enumerate(SHOP_FRONTS):
        for ur, s in shop_units(r, ax, i):
            c = {"O": COL["shopO"], "C": COL["shopC"], "S": COL["shopS"]}[s]
            svg.rect(ur, c, sw=1.0)
    # ---- the underground (dashed): metro, passages, the Watch tunnel, the Treasury
    for r in (CONCOURSE, MARKET_PASSAGE, ARCADE_UNDERPASS, ARCADE_LOWER):
        svg.rect(r[:4], COL["metro"], stroke=COL["metro"], sw=2.4,
                 extra='fill-opacity="0.12" stroke-dasharray="8 5"')
    svg.rect(PLATFORM[:4], COL["metro"], stroke=INK, sw=2.0, extra='fill-opacity="0.35" stroke-dasharray="6 4"')
    for y in (258, 280):
        svg.add(f'<path d="M{X(0):.1f},{Y(y):.1f} L{X(W_M):.1f},{Y(y):.1f}" stroke="{COL["metro"]}" '
                f'stroke-width="3" stroke-dasharray="12 6" stroke-opacity="0.8"/>')
    svg.add(f'<path d="{path([(p[0], p[1]) for p in WATCH_TUNNEL], False)}" stroke="{COL["metro"]}" '
            f'stroke-width="3" stroke-dasharray="4 4" fill="none"/>')
    svg.rect(TREASURY[:4], "#FFD23F", stroke=COL["boss"], sw=2.4, extra='fill-opacity="0.5" stroke-dasharray="6 4"')
    svg.add(f'<path d="{path([(p[0], p[1]) for p in TREASURY_DOCK], False)}" stroke="{COL["boss"]}" '
            f'stroke-width="3" stroke-dasharray="4 4" fill="none"/>')
    for k, (x, y, _n) in METRO_ENTRANCES.items():
        svg.add(f'<rect x="{X(x)-7:.1f}" y="{Y(y)-7:.1f}" width="14" height="14" fill="#FFFFFF" '
                f'stroke="{COL["metro"]}" stroke-width="2.4"/>')
        svg.text(X(x), Y(y) + 4, "M", 10, "bold", "#0E7F8E", "middle", halo=False)
    # ---- the Overline
    vx = OVERLINE_X
    # ---- the buses (M8): their loops under the viaduct's layer
    for k, (name, corners, stops, note) in BUSES.items():
        svg.add(f'<path d="{path(corners)}" stroke="{INK}" stroke-width="6" fill="none" stroke-linejoin="round"/>')
        svg.add(f'<path d="{path(corners)}" stroke="{COL["bus"]}" stroke-width="3.6" fill="none" '
                f'stroke-dasharray="10 5" stroke-linejoin="round"/>')
        for sx_, sy_, sname in stops:
            svg.add(f'<circle cx="{X(sx_):.1f}" cy="{Y(sy_):.1f}" r="6" fill="#FFFFFF" stroke="{INK}" stroke-width="2"/>')
        bx0, by0 = corners[0]
        bx1, by1 = corners[1]
        mx, my = (bx0 + bx1) / 2 + 30, (by0 + by1) / 2
        horiz = abs(by1 - by0) < 1
        w, h = (12, 3) if horiz else (3, 12)
        svg.add(f'<rect x="{X(mx - w/2):.1f}" y="{Y(my + h/2):.1f}" width="{w*S:.1f}" height="{h*S:.1f}" rx="3" '
                f'fill="{COL["bus"]}" stroke="{INK}" stroke-width="2"/>')
    svg.rect((vx - 6, 0, vx + 6, H_M), COL["viaduct"], sw=1.6)
    svg.add(f'<path d="M{X(vx-2.5):.1f},{Y(0):.1f} L{X(vx-2.5):.1f},{Y(H_M):.1f} M{X(vx+2.5):.1f},{Y(0):.1f} '
            f'L{X(vx+2.5):.1f},{Y(H_M):.1f}" stroke="{INK}" stroke-width="1.2"/>')
    for k, (name, r) in STATIONS.items():
        svg.rect(r, "#EDEFF3", sw=2.6)
    for y in (300, 220):
        svg.add(f'<rect x="{X(vx-4):.1f}" y="{Y(y+18):.1f}" width="{8*S:.1f}" height="{36*S:.1f}" rx="4" '
                f'fill="{COL["train"]}" stroke="{INK}" stroke-width="2"/>')
    # ---- the Skyway, the gondola, lifts, the Skyport pad
    for k, (a, b, note) in SKYWAY.items():
        svg.add(f'<path d="M{P(a)} L{P(b)}" stroke="{INK}" stroke-width="11" stroke-linecap="round"/>')
        svg.add(f'<path d="M{P(a)} L{P(b)}" stroke="{COL["skyway"]}" stroke-width="7" stroke-linecap="round"/>')
    gx, gy = GONDOLA["at"]
    svg.add(f'<rect x="{X(gx)-6:.1f}" y="{Y(gy)-9:.1f}" width="12" height="18" fill="{COL["train"]}" '
            f'stroke="{INK}" stroke-width="2"/>')
    for k, ((lx, ly), zz, v) in LIFTS.items():
        svg.add(f'<rect x="{X(lx)-6:.1f}" y="{Y(ly)-6:.1f}" width="12" height="12" fill="#FFFFFF" stroke="{INK}" '
                f'stroke-width="2"/><path d="M{X(lx)-3:.1f},{Y(ly)+2:.1f} l3,-5 l3,5" fill="none" stroke="{INK}" '
                f'stroke-width="1.6"/>')
    svg.add(f'<circle cx="{X(SKYPORT[0]):.1f}" cy="{Y(SKYPORT[1]):.1f}" r="{8*S:.1f}" fill="#FFFFFF" '
            f'stroke="{COL["extract"]}" stroke-width="3"/>')
    svg.text(X(SKYPORT[0]), Y(SKYPORT[1]) + 6, "H", 16, "bold", COL["extract"], "middle", halo=False)
    # ---- movement lines
    for k, (a, b, _) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        svg.add(f'<path d="M{P(pa)} L{P(pb)}" stroke="{COL["zip"]}" stroke-width="3.2" stroke-dasharray="9 5" '
                f'fill="none" marker-end="url(#arrz)"/>')
        for p in (pa, pb):
            svg.add(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="4.5" fill="{COL["zip"]}" stroke="{INK}"/>')
    for k, (c, gap, rise, _) in JETS.items():
        x, y = c
        svg.add(f'<path d="M{X(x-6):.1f},{Y(y-5):.1f} Q{X(x):.1f},{Y(y+10):.1f} {X(x+6):.1f},{Y(y+3):.1f}" '
                f'stroke="{COL["jet"]}" stroke-width="3.5" stroke-dasharray="2 5" stroke-linecap="round" fill="none" '
                f'marker-end="url(#arrj)"/>')
    # ---- machines and the boss
    svg.add(f'<path d="{path(BOSS_ZONE)}" fill="url(#hatch)" stroke="{COL["boss"]}" stroke-width="3" '
            f'stroke-dasharray="10 5" fill-opacity="0.5"/>')
    for lab, (x, y, _n) in BOSS_SPAWNS.items():
        svg.add(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="12" fill="{COL["boss"]}" stroke="{INK}" stroke-width="2"/>')
        svg.text(X(x), Y(y) + 4.5, lab, size=11, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)
    with core_frame():
        for x, y in [(96, 214), (96, 248), (442, 396), (442, 412)]:
            enemy(svg, X(x), Y(y), "T", "square")
        for pts in [[(102, 157), (236, 157), (190, 90), (150, 31), (40, 31)],
                    [(130, 500), (102, 455), (360, 455), (360, 500)],
                    [(470, 200), (530, 200), (530, 260), (470, 260), (470, 200)]]:
            svg.add(f'<path d="{path(pts, False)}" stroke="{COL["enemy"]}" stroke-width="2.2" stroke-dasharray="3 4" '
                    f'fill="none"/>')
        for x, y in [(170, 120), (250, 455), (500, 246)]:
            enemy(svg, X(x), Y(y), "D")
        loop = [(100, 318), (360, 340), (650, 318), (650, 294), (360, 272), (100, 294), (100, 318)]
        svg.add(f'<path d="{path(loop, False)}" stroke="{COL["enemy"]}" stroke-width="1.6" stroke-dasharray="1 5" '
                f'stroke-linecap="round" fill="none"/>')
        for x, y in [(200, 336), (600, 280)]:
            enemy(svg, X(x), Y(y), "Dr")
        for x, y in [(170, 258), (520, 270)]:
            enemy(svg, X(x), Y(y), "Sk")
    # new groups: the Saltmarket beat and the Cooper Yards beat (beat dogs)
    for pts in [[(222, 645), (400, 645), (480, 645), (480, 563), (349, 563)],
                [(63, 170), (63, 550), (125, 550)]]:
        svg.add(f'<path d="{path(pts, False)}" stroke="{COL["enemy"]}" stroke-width="2.2" stroke-dasharray="3 4" '
                f'fill="none"/>')
    for x, y in [(420, 652), (63, 420)]:
        enemy(svg, X(x), Y(y), "D")
    svg.add('</g>')
    svg.add(f'<rect x="{OX}" y="{OY}" width="{MAP_W}" height="{MAP_H}" fill="none" stroke="{INK}" stroke-width="3"/>')
    # ---------------------------------------------------------------- badges and labels
    badge_at = {"X1": (480, 186), "X2": (608, 362), "X3": (450, 270), "X4": (30, 48), "X5": (730, 732)}
    for k, (x, y) in badge_at.items():
        extract_badge(svg, X(x), Y(y), k)
    for s, side in SPAWN_SIDE.items():
        _, x, y, z = NODES[s]
        spawn_badge(svg, X(min(max(x, 14), W_M - 14)), Y(min(max(y, 14), H_M - 14)), s, side)
    movers = [("M1", 498, 372), ("M2", 706, 320), ("M3", 360, 270), ("M4", 356, 380), ("M5", 406, 350),
              ("M6", 520, 414), ("M7", 572, 352), ("M8", 170, 329), ("M8", 770, 279), ("M8", 440, 580)]
    for lab, x, y in movers:
        hexagon(svg, X(x), Y(y), lab)
    for k, (a, b, _) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        m = (pa + pb) / 2
        off = {"Z1": (0, -10), "Z2": (-14, -8), "Z3": (16, 0), "Z4": (0, -10)}[k]
        svg.text(X(m[0]) + off[0], Y(m[1]) + off[1], k, size=13, weight="bold", fill=COL["zip"], anchor="middle")
    for k, (c, *_r) in JETS.items():
        svg.text(X(c[0]) + 14, Y(c[1]) - 6, k, size=12.5, weight="bold", fill="#B85C00")
    for k, (a, b, _) in SKYWAY.items():
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        off = {"SB1": (0, -14), "SB2": (0, -14), "SB3": (22, 6), "SB4": (24, 4), "SB5": (0, 22)}[k]
        svg.text(X(m[0]) + off[0], Y(m[1]) + off[1], k, size=11.5, weight="bold", fill="#1C6FA8", anchor="middle")

    L = svg.text
    big, med, sm = 16, 13.5, 11.5
    # street names
    for txt, x, y, rot in [("CHARTER BOULEVARD", 14, 288, 0), ("CHARTER BOULEVARD", 760, 288, 0),
                           ("MERCER STREET", 140, 152, 0), ("HALDEN STREET", 712, 451, 0), ("KILN STREET", 560, 556, 0),
                           ("CUT ROAD", 400, 707, 0), ("TALLOW MEWS", 590, 635.5, 0), ("TALLOW MEWS", 20, 635.5, 0),
                           ("EMBANKMENT ROAD", 520, 43, 0), ("WEST ROW", 224, 200, -90), ("RAIL ST", 679, 230, -90),
                           ("RING LANE", 814, 360, -90), ("ASSEMBLY AVE", 482, 70, -90), ("COOPER ST", 127, 380, -90),
                           ("COOPER LANE", 65, 380, -90), ("ASSEMBLY WALK", 482, 660, -90)]:
        svg.add(f'<text x="{X(x):.1f}" y="{Y(y):.1f}" font-family="{FONT}" font-size="11.5" font-weight="bold" '
                f'fill="#FFFFFF" letter-spacing="2" transform="rotate({rot} {X(x):.1f} {Y(y):.1f})">{txt}</text>')
    L(X(330), Y(10), "THE WEND (river, out of bounds)", med, "bold", "#FFFFFF", "middle", halo=False)
    L(X(150), Y(738), "THE CUT (sunken expressway, 8 m down, out of bounds)", med, "bold", "#FFFFFF", halo=False)
    L(X(230), Y(26), "Embankment z -2", sm, style="italic", fill="#7A5B2A", halo=False)
    # the new districts
    L(X(64), Y(262), "COOPER YARDS", med, "bold", anchor="middle")
    L(X(64), Y(232), "tenements L1-L2", sm, anchor="middle")
    L(X(36), Y(400), "tenements", sm, anchor="middle")
    L(X(36), Y(510), "Cooper Baths", sm, "bold", anchor="middle")
    L(X(87), Y(132), "WEND", sm, "bold", anchor="middle")
    L(X(87), Y(120), "BOATYARD", sm, "bold", anchor="middle")
    L(X(34), Y(108), "Outfall pumps", sm, anchor="middle")
    L(X(174), Y(108), "Chandlers Row", sm, "bold", anchor="middle")
    L(X(64), Y(612), "Kiln Terraces", sm, "bold", anchor="middle")
    L(X(64), Y(670), "Tallow House 85 m", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(174), Y(612), "Kiln Works", sm, "bold", anchor="middle")
    L(X(174), Y(672), "Mews workshops", sm, anchor="middle")
    L(X(346), Y(643), "THE SALTMARKET L2", big, "bold", COL["boss"], "middle")
    L(X(287), Y(684), "SALT HALL", med, "bold", anchor="middle")
    L(X(287), Y(600), "Saltmarket rows", sm, anchor="middle")
    L(X(408), Y(600), "Saltmarket rows", sm, anchor="middle")
    L(X(408), Y(680), "Saltmarket (north)", sm, anchor="middle")
    L(X(588), Y(616), "BUS GARAGE L1-L2", med, "bold", anchor="middle")
    L(X(550), Y(676), "Kiln Court", sm, "bold", anchor="middle")
    L(X(641), Y(676), "Signal House", sm, anchor="middle")
    L(X(755), Y(636), "Ringside 140 m", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(850), Y(232), "COLD-", sm, "bold", anchor="middle")
    L(X(850), Y(220), "LINE L2", sm, "bold", anchor="middle")
    L(X(850), Y(104), "Coldline", sm, "bold", anchor="middle")
    L(X(850), Y(92), "Quay", sm, "bold", anchor="middle")
    L(X(850), Y(390), "Ring Rd", sm, anchor="middle")
    L(X(850), Y(378), "garage", sm, anchor="middle")
    L(X(850), Y(510), "Ring Exch.", sm, anchor="middle")
    L(X(850), Y(660), "lorry yard", sm, style="italic", anchor="middle")
    for k, (name, corners, stops, note) in BUSES.items():
        lx_, ly_ = {"bus1": (260, 336), "bus2": (690, 270), "bus3": (440, 594)}[k]
        L(X(lx_), Y(ly_), "Route " + k[-1], sm, "bold", "#5E6A00", "middle")
    global _DX
    _DX = CORE_DX   # the core's labels below are in the v0.1 frame (as core_frame())
    # hot zone
    L(X(360), Y(362), "ASSEMBLY SQUARE", big, "bold", COL["boss"], "middle")
    L(X(360), Y(354), "the hot zone", sm, "bold", COL["boss"], "middle")
    L(X(292), Y(252), "the Queue", sm, "bold", style="italic")
    L(X(360), Y(212), "THE EXCHANGE L3", big, "bold", anchor="middle")
    L(X(360), Y(198), "beam hall, z 0-22", sm, anchor="middle")
    L(X(360), Y(444), "ASSEMBLY HALL L3", med, "bold", anchor="middle")
    L(X(360), Y(392), "TREASURY L4 (z -6)", sm, "bold", COL["boss"], "middle")
    L(X(366), Y(318), "Charter Stone", sm, "bold")
    L(X(300), Y(330), "metro concourse z -7", sm, style="italic", fill="#0E7F8E")
    L(X(436), Y(272), "platform z -13", sm, style="italic", fill="#0E7F8E")
    L(X(360), Y(536), "ASSEMBLY GARDENS", med, "bold", anchor="middle")
    # west
    L(X(18), Y(282), "WATCH HOUSE L3-L4", med, "bold")
    L(X(18), Y(180), "Watch yard", sm, style="italic")
    L(X(18), Y(450), "CAR PARK L1", med, "bold")
    L(X(110), Y(470), "FIT-OUT L2 (frame z 0-24)", med, "bold")
    L(X(112), Y(424), "ROW", med, "bold")
    L(X(112), Y(410), "SHOPS", med, "bold")
    L(X(218), Y(448), "LATTICE TOWER L3", med, "bold", anchor="middle")
    L(X(217), Y(392), "190 m, sealed above 18", sm, fill="#FFFFFF", anchor="middle", halo=False)
    L(X(112), Y(234), "MERCER", med, "bold")
    L(X(112), Y(220), "MARKET L2", med, "bold")
    L(X(235), Y(222), "Market Hall", sm, "bold", anchor="middle")
    L(X(191), Y(150), "WREN COURT L2", med, "bold", anchor="middle")
    L(X(191), Y(86), "courtyard", sm, style="italic", anchor="middle")
    L(X(307), Y(108), "Quay Shops", sm, "bold", anchor="middle")
    L(X(237), Y(508), "Wick House", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(425), Y(102), "CHARTER REGISTRY (sealed)", sm, "bold", anchor="middle")
    # east
    L(X(501), Y(448), "LARKSPUR HOTEL L3", med, "bold", anchor="middle")
    L(X(498), Y(404), "160 m, sealed above 15", sm, fill="#FFFFFF", anchor="middle", halo=False)
    L(X(501), Y(206), "GLASSHOUSE", med, "bold", anchor="middle")
    L(X(501), Y(192), "ARCADE L2-L3", med, "bold", anchor="middle")
    L(X(634), Y(214), "BRAND TOWER", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(634), Y(202), "300 m", sm, fill="#FFFFFF", anchor="middle", halo=False)
    L(X(634), Y(394), "COAL TOWER", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(634), Y(382), "180 m", sm, fill="#FFFFFF", anchor="middle", halo=False)
    L(X(634), Y(262), "Brand Plaza", sm, "bold", anchor="middle")
    L(X(500), Y(514), "Halden Row (sealed)", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(634), Y(552), "OVERLINE DEPOT L2", sm, "bold", anchor="middle")
    L(X(580), Y(502), "Halden Stn", sm, "bold")
    L(X(580), Y(132), "Mercer Stn", sm, "bold")
    L(X(517), Y(104), "Larch House", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(633), Y(104), "Quay Tower", sm, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    L(X(535), Y(13), "pier", sm, "bold", anchor="middle")
    _DX = 0.0
    # ---------------------------------------------------------------- title, scale, north
    L(OX, 34, "CHARTER CROSS  (the capital city centre, map id charter_cross)", 26, "bold", halo=False)
    L(OX, 64, "Top-down plan, proposal v0.2 (DIRECTION_LOG 59). Design frame: x east, y north, metres; bounds "
              "900 x 750 m (0.68 km²); z 0 is the street. Player ceiling z 40: only roofs of 14-24 m are reachable. "
              "Night.", 15, halo=False)
    sx, sy = X(560), Y(733)
    svg.add(f'<rect x="{sx-10}" y="{sy-26}" width="{200*S+30:.0f}" height="42" fill="#FFFFFF" fill-opacity="0.9" '
            f'stroke="{INK}"/>')
    for i in range(4):
        svg.add(f'<rect x="{sx + i*50*S:.1f}" y="{sy}" width="{50*S:.1f}" height="8" '
                f'fill="{INK if i % 2 == 0 else "#FFFFFF"}" stroke="{INK}"/>')
    for i in range(5):
        L(sx + i * 50 * S, sy - 6, f"{i*50} m", 11.5, anchor="middle", halo=False)
    nx, ny = OX + MAP_W - 46, OY + 50
    svg.add(f'<circle cx="{nx}" cy="{ny}" r="28" fill="#FFFFFF" fill-opacity="0.9" stroke="{INK}" stroke-width="2"/>')
    svg.add(f'<polygon points="{nx},{ny-22} {nx+9},{ny+11} {nx},{ny+4} {nx-9},{ny+11}" fill="{INK}"/>')
    L(nx, ny + 25, "N", 14, "bold", anchor="middle", halo=False)
    for gx in range(0, int(W_M) + 1, 100):
        svg.add(f'<line x1="{X(gx):.1f}" y1="{OY+MAP_H:.1f}" x2="{X(gx):.1f}" y2="{OY+MAP_H+7:.1f}" stroke="{INK}"/>')
        L(X(gx), OY + MAP_H + 21, str(gx), 11.5, anchor="middle", halo=False)
    for gy in range(0, int(H_M) + 1, 100):
        svg.add(f'<line x1="{OX-6}" y1="{Y(gy):.1f}" x2="{OX}" y2="{Y(gy):.1f}" stroke="{INK}"/>')
        L(OX - 9, Y(gy) + 4, str(gy), 11, anchor="end", halo=False)
    # ---------------------------------------------------------------- legend
    lx, ly = OX + MAP_W + 22, OY
    svg.add(f'<rect x="{lx-8}" y="{ly}" width="{CW-lx-4}" height="{MAP_H}" fill="#FFFFFF" stroke="{INK}" '
            f'stroke-width="2"/>')
    y = ly + 28
    L(lx + 4, y, "LEGEND", 17, "bold", halo=False)
    y += 22

    def swatch(fill, name, extra="", sw=1.2):
        nonlocal y
        svg.add(f'<rect x="{lx+4}" y="{y}" width="26" height="15" fill="{fill}" stroke="{INK}" stroke-width="{sw}" '
                f'{extra}/>')
        L(lx + 38, y + 12.5, name, 12, halo=False)
        y += 20

    def line(shape, name):
        nonlocal y
        svg.add(shape.replace("{y}", f"{y+8}").replace("{y7}", f"{y+1}"))
        L(lx + 38, y + 12.5, name, 12, halo=False)
        y += 20

    L(lx + 4, y, "Buildings", 13.5, "bold", halo=False)
    y += 8
    swatch(COL["civic"], "Civic, enterable (hot zone)", sw=2.6)
    swatch(COL["enter"], "Enterable, several floors", sw=2.6)
    swatch(COL["shops"], "Shophouses (ground + 1st floor)")
    swatch(COL["open"], "Open structure (decks, frame, shed)", 'stroke-dasharray="5 3"')
    swatch(COL["shell"], "Sealed building (no interior)")
    swatch(COL["podium"], "Sealed podium")
    swatch("url(#sealed)", "Skyscraper (sealed shell, 70-300 m)")
    y += 16
    L(lx + 4, y, "Shop units (about 9 m each)", 13.5, "bold", halo=False)
    y += 8
    swatch(COL["shopO"], "Open: walk in, loot")
    swatch(COL["shopC"], "Open; its shutter drops in a curfew")
    swatch(COL["shopS"], "Shuttered for good")
    y += 16
    L(lx + 4, y, "Ground", 13.5, "bold", halo=False)
    y += 8
    swatch(COL["street"], "Street (z 0)")
    swatch(COL["plaza"], "Plaza")
    swatch(COL["market"], "Market street (the Saltmarket), stalls")
    swatch(COL["alley"], "Back alley: its gate opens in a curfew")
    swatch(COL["garden"], "Gardens, median trees")
    swatch("url(#cuthatch)", "Out of bounds (the Cut, edges)")
    y += 16
    L(lx + 4, y, "Movement", 13.5, "bold", halo=False)
    y += 8
    line(f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{INK}" stroke-width="10"/>'
         f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["skyway"]}" stroke-width="6"/>',
         "Skyway bridge SB1-SB5 (z 11-15)")
    line(f'<rect x="{lx+4}" y="{{y7}}" width="26" height="14" fill="{COL["viaduct"]}" stroke="{INK}"/>'
         f'<rect x="{lx+9}" y="{{y7}}" width="16" height="14" fill="{COL["train"]}" stroke="{INK}"/>',
         "Overline viaduct (z 12) and a train")
    line(f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["metro"]}" stroke-width="3" '
         f'stroke-dasharray="8 4"/>', "Underground: metro, tunnels")
    line(f'<rect x="{lx+10}" y="{{y7}}" width="14" height="14" fill="#FFF" stroke="{COL["metro"]}" '
         f'stroke-width="2.4"/>', "Metro entrance E1-E5")
    line(f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["zip"]}" stroke-width="3.2" '
         f'stroke-dasharray="9 5"/>', "Zipline Z1-Z4")
    line(f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["jet"]}" stroke-width="3.5" '
         f'stroke-dasharray="2 5" stroke-linecap="round"/>', "Jetpack hop J1-J3")
    line(f'<rect x="{lx+11}" y="{{y7}}" width="12" height="14" fill="{COL["train"]}" stroke="{INK}"/>',
         "Facade cradle (gondola)")
    line(f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{INK}" stroke-width="6"/>'
         f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["bus"]}" stroke-width="3.6" '
         f'stroke-dasharray="10 5"/>', "Bus loop (M8), stops as white dots")
    y += 16
    L(lx + 4, y, "Movers and switches (M)", 13.5, "bold", halo=False)
    y += 6
    for lab, name in [("M1", "The Curfew (every 7 min)"), ("M2", "Overline, 2 trains"),
                      ("M3", "Metro train (timed, X3)"), ("M4", "Lifts (called)"), ("M5", "Facade cradle"),
                      ("M6", "Treasury time lock"), ("M7", "Skyport air taxi (X2)"), ("M8", "Empty buses, 3 loops (now)")]:
        hexagon(svg, lx + 17, y + 12, lab, r=11)
        L(lx + 38, y + 17, name, 12, halo=False)
        y += 24
    y += 14
    L(lx + 4, y, "Extracts (X) and spawns", 13.5, "bold", halo=False)
    y += 6
    for lab, name in [("X1", "Exchange: not in a curfew"), ("X2", "Skyport: called, once"),
                      ("X3", "Metro: timed train"), ("X4", "Outfall: east spawns"), ("X5", "Cut Ramp: west spawns")]:
        extract_badge(svg, lx + 21, y + 14, lab)
        L(lx + 44, y + 19, name, 12, halo=False)
        y += 27
    spawn_badge(svg, lx + 17, y + 14, "SW", "W")
    L(lx + 38, y + 19, "West pods S1-S4", 12, halo=False)
    spawn_badge(svg, lx + 160, y + 14, "SE", "E")
    L(lx + 181, y + 19, "East S5-S8", 12, halo=False)
    y += 34
    L(lx + 4, y, "Machines and the boss", 13.5, "bold", halo=False)
    y += 6
    svg.add(f'<rect x="{lx+4}" y="{y}" width="26" height="15" fill="url(#hatch)" stroke="{COL["boss"]}" '
            f'stroke-width="2"/>')
    L(lx + 38, y + 12.5, "THE BAILIFF's ground (35 %)", 12, halo=False)
    y += 21
    for lab, shape, name in [("B", "circle", "Boss spawn B1-B3"), ("T", "square", "Kerb turret (PICKET)"),
                             ("D", "circle", "Beat dogs (HOUND)"), ("Dr", "circle", "Lamp drone (LOOKOUT)"),
                             ("Sk", "circle", "Gutterbugs (SKITTER)")]:
        if lab == "B":
            svg.add(f'<circle cx="{lx+17}" cy="{y+8}" r="10" fill="{COL["boss"]}" stroke="{INK}" stroke-width="2"/>')
            L(lx + 17, y + 12, "B", 10.5, "bold", "#FFFFFF", "middle", halo=False)
        else:
            enemy(svg, lx + 17, y + 8, lab, shape)
        L(lx + 38, y + 13, name, 12, halo=False)
        y += 21
    return svg.save("plan.svg", DEFS)


# ================================================================================================ section

def draw_section():
    W, H = 2000, 1060
    svg = Svg(W, H)
    svg.add(f'<rect width="{W}" height="{H}" fill="#FBF6EC"/>')
    svg.text(40, 40, "CHARTER CROSS: sections (proposal v0.2). Heights to scale; the vertical is drawn "
                     "about 2.4x (A-A') and 2.8x (B-B') the horizontal. Towers are cut off at the frame.", 19, "bold",
             halo=False)
    sky = "#D3ECF5"
    zmin, zmax = -18, 48

    def panel(top, title, xr, vs, ground, draw):
        x0p, x1p = 110, 1700
        hs = (x1p - x0p) / (xr[1] - xr[0])
        base = top + zmax * vs + 34

        def sx(x):
            return x0p + (x - xr[0]) * hs

        def sz(z):
            return base - z * vs

        svg.add(f'<rect x="{x0p}" y="{sz(zmax):.1f}" width="{x1p-x0p}" height="{(zmax-zmin)*vs:.1f}" fill="{sky}"/>')
        svg.text(x0p, top + 16, title, 17, "bold", halo=False)
        # ground mass with the surface profile
        pts = [(sx(x), sz(z)) for x, z in ground]
        d = "M" + " L".join(f"{a:.1f},{b:.1f}" for a, b in pts) + \
            f" L{sx(xr[1]):.1f},{sz(zmin):.1f} L{sx(xr[0]):.1f},{sz(zmin):.1f} Z"
        svg.add(f'<path d="{d}" fill="#B7AC9A" stroke="{INK}" stroke-width="2.4"/>')
        for z in range(-15, 46, 5):
            svg.add(f'<line x1="{x0p-7}" y1="{sz(z):.1f}" x2="{x0p}" y2="{sz(z):.1f}" stroke="{INK}"/>')
            svg.text(x0p - 11, sz(z) + 4, f"{z}", 11, anchor="end", halo=False)
        svg.text(x0p - 44, sz(zmax - 1), "z (m)", 12, "bold", halo=False)
        draw(svg, sx, sz, vs)
        # the ceiling clip
        svg.add(f'<line x1="{x0p}" y1="{sz(CEILING_Z):.1f}" x2="{x1p}" y2="{sz(CEILING_Z):.1f}" stroke="{COL["boss"]}" '
                f'stroke-width="2.2" stroke-dasharray="12 6"/>')
        svg.text(x0p + 8, sz(CEILING_Z) - 6, "player ceiling z 40: nothing above is reachable", 12, "bold",
                 COL["boss"], "start")
        for m in range(int(xr[0] // 50 * 50), int(xr[1]) + 1, 50):
            if m < xr[0]:
                continue
            svg.add(f'<line x1="{sx(m):.1f}" y1="{sz(zmin):.1f}" x2="{sx(m):.1f}" y2="{sz(zmin)+6:.1f}" stroke="{INK}"/>')
            svg.text(sx(m), sz(zmin) + 19, f"{m}", 11, anchor="middle", halo=False)
        svg.add(f'<rect x="{x0p}" y="{sz(zmax):.1f}" width="{x1p-x0p}" height="{(zmax-zmin)*vs:.1f}" fill="none" '
                f'stroke="{INK}" stroke-width="2"/>')
        # layer legend
        for z0, z1, col, name, sub in [(14, 24, "#D6E3F0", "ROOFS 14-24 m", "podiums, the Skyway, zips"),
                                       (0, 9, "#F2D7A6", "STREET 0-9 m", "shops, lobbies, the Queue"),
                                       (-13, -4, "#BFE9F0", "UNDER -4 to -13 m", "metro, Treasury, tunnels")]:
            svg.add(f'<rect x="{x1p+10}" y="{sz(z1):.1f}" width="12" height="{(z1-z0)*vs:.1f}" fill="{col}" '
                    f'stroke="{INK}"/>')
            svg.text(x1p + 28, sz((z0 + z1) / 2) + 2, name, 13, "bold", halo=False)
            svg.text(x1p + 28, sz((z0 + z1) / 2) + 18, sub, 11.5, halo=False)
        return sx, sz

    def bld(s, sx, sz, x0, x1, z0, z1, fill, sw=2.2, label=None, sub=None, floors=(), dash=""):
        s.add(f'<rect x="{sx(x0):.1f}" y="{sz(z1):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{sz(z0)-sz(z1):.1f}" '
              f'fill="{fill}" stroke="{INK}" stroke-width="{sw}" {dash}/>')
        for f in floors:
            s.add(f'<line x1="{sx(x0):.1f}" y1="{sz(f):.1f}" x2="{sx(x1):.1f}" y2="{sz(f):.1f}" stroke="{INK}" '
                  f'stroke-width="1.4"/>')
        if label:
            s.text((sx(x0) + sx(x1)) / 2, sz(z1) - 8 if z1 < 30 else sz(min(z1, 44)) + 18, label, 12.5, "bold",
                   anchor="middle")
        if sub:
            s.text((sx(x0) + sx(x1)) / 2, sz(z1) + 16 if z1 < 30 else sz(min(z1, 44)) + 33, sub, 11, anchor="middle")

    def tower(s, sx, sz, x0, x1, zb, h, name):
        top = zmax
        s.add(f'<rect x="{sx(x0):.1f}" y="{sz(top):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{sz(zb)-sz(top):.1f}" '
              f'fill="url(#sealedS)" stroke="{INK}" stroke-width="2.2"/>')
        s.text((sx(x0) + sx(x1)) / 2, sz(top) + 20, f"{name}", 12.5, "bold", "#FFFFFF", "middle", halo=False)
        s.text((sx(x0) + sx(x1)) / 2, sz(top) + 36, f"to {h} m, sealed", 11.5, fill="#FFFFFF", anchor="middle",
               halo=False)

    def void(s, sx, sz, x0, x1, z0, z1, fill="#EAF8FB", dash='stroke-dasharray="6 4"', label=None, col="#0E7F8E"):
        s.add(f'<rect x="{sx(x0):.1f}" y="{sz(z1):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{sz(z0)-sz(z1):.1f}" '
              f'fill="{fill}" stroke="{col}" stroke-width="2.2" {dash}/>')
        if label:
            s.text((sx(x0) + sx(x1)) / 2, (sz(z0) + sz(z1)) / 2 + 4, label, 11.5, "bold", col, "middle")

    # ---- A-A': south to north along the Assembly axis (x 360)
    gA = [(0, -6), (22, -6), (22, -2), (40, -2), (40, 0), (722, 0), (722, -8), (750, -8)]

    def drawA(s, sx, sz, vs):
        s.add(f'<rect x="{sx(0):.1f}" y="{sz(-6):.1f}" width="{sx(22)-sx(0):.1f}" height="{4*vs:.1f}" '
              f'fill="{COL["river"]}"/>')
        s.text(sx(11), sz(-12), "river", 11.5, "bold", anchor="middle")
        s.text(sx(31), sz(-6), "Embankment", 10.5, anchor="middle")
        void(s, sx, sz, 214, 346, -7, -1, label="METRO CONCOURSE z -7")
        void(s, sx, sz, 250, 288, -13, -7.2, fill="#CFF1F6", label="")
        s.add(f'<rect x="{sx(262):.1f}" y="{sz(-12):.1f}" width="{sx(276)-sx(262):.1f}" height="{1*vs:.1f}" '
              f'fill="#FFFFFF" stroke="{INK}"/>')
        s.add(f'<rect x="{sx(276):.1f}" y="{sz(-9.5):.1f}" width="{sx(284)-sx(276):.1f}" height="{3.4*vs:.1f}" '
              f'fill="{COL["train"]}" stroke="{INK}" stroke-width="1.6"/>')
        s.text(sx(269), sz(-15.5), "platform z -13, train (M3)", 11.5, "bold", "#0E7F8E", "middle")
        void(s, sx, sz, 396, 432, -6, -1, fill="#FFF1B0", col=COL["boss"], label="TREASURY z -6 (M6)")
        bld(s, sx, sz, 166, 238, 0, 22, COL["civic"], label="THE EXCHANGE", sub="hall, gallery z 8, X1",
            floors=(8,))
        s.add(f'<path d="M{sx(170):.1f},{sz(22):.1f} Q{sx(202):.1f},{sz(31):.1f} {sx(234):.1f},{sz(22):.1f}" '
              f'fill="#DFF3F7" stroke="{INK}" stroke-width="2"/>')
        s.text(sx(202), sz(33), "glass vault, roof catwalk z 22 (Z2)", 11, anchor="middle")
        s.text(sx(202), sz(25), "THE EXCHANGE", 12.5, "bold", anchor="middle")
        s.add(f'<rect x="{sx(238):.1f}" y="{sz(6.6):.1f}" width="{sx(248)-sx(238):.1f}" height="{0.8*vs:.1f}" '
              f'fill="#E9E1CC" stroke="{INK}"/>')
        s.add(f'<rect x="{sx(299):.1f}" y="{sz(3.5):.1f}" width="{sx(313)-sx(299):.1f}" height="{3.5*vs:.1f}" '
              f'fill="#D8C7A6" stroke="{INK}" stroke-width="2"/>')
        s.add(f'<rect x="{sx(303):.1f}" y="{sz(14):.1f}" width="{sx(309)-sx(303):.1f}" height="{10.5*vs:.1f}" '
              f'fill="#EEE8DC" stroke="{INK}" stroke-width="2"/>')
        s.text(sx(306), sz(16), "Charter Stone 14 m", 11.5, "bold", anchor="middle")
        s.text(sx(340), sz(1), "ASSEMBLY SQUARE", 12.5, "bold", anchor="middle")
        bld(s, sx, sz, 382, 446, 0, 14, COL["civic"], floors=(6,))
        s.add(f'<path d="M{sx(388):.1f},{sz(14):.1f} A{sx(440)-sx(414):.1f},{16*vs:.1f} 0 0 1 {sx(440):.1f},'
              f'{sz(14):.1f} Z" fill="#F7E7B4" stroke="{INK}" stroke-width="2.2"/>')
        s.text(sx(414), sz(33), "ASSEMBLY HALL, dome to z 30", 12.5, "bold", anchor="middle")
        s.text(sx(414), sz(8), "chamber, gallery z 6", 11, anchor="middle")
        s.add(f'<path d="M{sx(404):.1f},{sz(0):.1f} L{sx(398):.1f},{sz(-6):.1f}" stroke="{COL["boss"]}" '
              f'stroke-width="3" stroke-dasharray="4 3"/>')
        for x in range(470, 548, 26):
            s.add(f'<rect x="{sx(x):.1f}" y="{sz(1.4):.1f}" width="{sx(x+18)-sx(x):.1f}" height="{1.4*vs:.1f}" '
                  f'fill="#7FAE68" stroke="{INK}"/>')
        s.text(sx(508), sz(4), "ASSEMBLY GARDENS", 12, "bold", anchor="middle")
        s.text(sx(736), sz(-11), "the Cut", 11.5, "bold", anchor="middle")
        # the north band beyond the axis walk: the Saltmarket's rows (x 356-461, beside the walk) and its stalls
        for y0, y1, h, name in [(576, 624, 9, "Saltmarket rows beyond"), (652, 700, 9, "")]:
            s.add(f'<rect x="{sx(y0):.1f}" y="{sz(h):.1f}" width="{sx(y1)-sx(y0):.1f}" height="{h*vs:.1f}" '
                  f'fill="#F2D7A6" fill-opacity="0.6" stroke="#8890A2" stroke-width="1.4" stroke-dasharray="5 3"/>')
            if name:
                s.text(sx((y0 + y1) / 2), sz(h + 2), name, 11, anchor="middle", fill="#5E6678")
        for y in range(630, 648, 8):
            s.add(f'<rect x="{sx(y):.1f}" y="{sz(2.8):.1f}" width="{sx(y+5)-sx(y):.1f}" height="{2.8*vs:.1f}" '
                  f'fill="#E8B83A" stroke="{INK}"/>')
        s.text(sx(638), sz(14), "THE SALTMARKET", 12, "bold", COL["boss"], "middle")
        s.text(sx(638), sz(4.5), "stalls", 10.5, anchor="middle")
        s.text(sx(676), sz(12), "Salt Hall beyond", 11, anchor="middle", fill="#5E6678")
        for x0, x1, name in [(62, 146, "Charter Registry beyond (28 m)")]:
            s.add(f'<rect x="{sx(x0):.1f}" y="{sz(28):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{28*vs:.1f}" '
                  f'fill="#D9DCE3" stroke="#8890A2" stroke-width="1.4" stroke-dasharray="5 3"/>')
            s.text(sx((x0 + x1) / 2), sz(30), name, 11, anchor="middle", fill="#5E6678")
        s.text(sx(103), sz(-3) + 2, "Assembly Avenue", 11, anchor="middle")
        for xm, lab in [(157, "Mercer St"), (455, "Halden St"), (563, "Kiln St"), (600, "Assembly Walk"),
                        (713, "Cut Rd")]:
            s.text(sx(xm), sz(-3) + 2, lab, 10.5, anchor="middle")

    panel(64, "A-A'  south > north along the Assembly axis (x = 480): river, Exchange, square (metro below), Hall "
              "(Treasury below), Gardens, the Saltmarket, the Cut", (0, 750), 5.0, gA, drawA)

    # ---- B-B': west to east at y = 410
    gB = [(0, 0), (900, 0)]

    def drawB(s, sx, sz, vs):
        # the new west: Cooper Yards' Halden blocks either side of Cooper Lane, Cooper Street
        for x0, x1 in [(14, 58), (68, 114)]:
            bld(s, sx, sz, x0, x1, 0, 16, COL["shops"], floors=(4.5,))
            s.add(f'<rect x="{sx(x0):.1f}" y="{sz(16):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{(16-4.5)*vs:.1f}" '
                  f'fill="#B8BECB" fill-opacity="0.55" stroke="{INK}" stroke-width="1.4"/>')
        s.text(sx(8), sz(21), "COOPER YARDS: tenements, flats above 4.5 boarded", 11.5, "bold")
        for xm, lab in [(63, "Cooper Ln"), (125, "Cooper St")]:
            s.text(sx(xm), sz(-2.5), lab, 10.5, anchor="middle")
        # the new east: the Ring Road garage (sealed), the Ring Road beyond
        bld(s, sx, sz, 824, 876, 0, 12, COL["shell"], label="Ring Rd garage", sub="sealed")
        bld(s, sx, sz, 880, 900, 0, 10, "#C9C2B2")
        s.text(sx(899), sz(13), "Ring Rd", 10.5, anchor="end")
        s.text(sx(20), sz(-9), "Falls over 7 m hurt the legs (12 HP a metre, legs 85): every roof has a stair, a "
               "lift, a ramp, a zipline or a cradle; podium roofs have 1.1 m parapets.", 12, "bold")
        # the core, in the v0.1 frame
        drawB_core(s, lambda x: sx(x + CORE_DX), sz, vs)

    def drawB_core(s, sx, sz, vs):
        bld(s, sx, sz, 14, 90, 0, 14, COL["open"], floors=(3.5, 7, 10.5), label="CAR PARK", sub="decks, roof z 14",
            dash='stroke-dasharray="7 4"')
        bld(s, sx, sz, 110, 150, 0, 9, COL["shops"], floors=(4.5,), label="ROW SHOPS")
        bld(s, sx, sz, 160, 276, 0, 18, COL["enter"], sw=3, floors=(6, 10, 14))
        s.text(sx(168), sz(2) - 2, "lobby atrium", 10.5)
        s.text(sx(168), sz(15.5), "floor 4 z 14", 10.5)
        tower(s, sx, sz, 178, 256, 18, 190, "LATTICE TOWER")
        s.text(sx(218), sz(19.6), "podium roof z 18", 11, "bold", anchor="middle")
        s.add(f'<rect x="{sx(277):.1f}" y="{sz(10):.1f}" width="{sx(282)-sx(277):.1f}" height="{2.2*vs:.1f}" '
              f'fill="{COL["train"]}" stroke="{INK}" stroke-width="1.6"/>')
        s.add(f'<line x1="{sx(279.5):.1f}" y1="{sz(18):.1f}" x2="{sx(279.5):.1f}" y2="{sz(0):.1f}" stroke="{INK}" '
              f'stroke-width="1" stroke-dasharray="3 3"/>')
        s.text(sx(281), sz(26), "cradle M5", 11, "bold")
        bld(s, sx, sz, 292, 428, 0, 14, COL["civic"], floors=(6,))
        s.add(f'<path d="M{sx(334):.1f},{sz(14):.1f} A{sx(386)-sx(360):.1f},{16*vs:.1f} 0 0 1 {sx(386):.1f},'
              f'{sz(14):.1f} Z" fill="#F7E7B4" stroke="{INK}" stroke-width="2.2"/>')
        s.text(sx(360), sz(33), "ASSEMBLY HALL (dome z 30)", 12.5, "bold", anchor="middle")
        s.text(sx(310), sz(15.6), "roof terrace z 14", 10.5)
        void(s, sx, sz, 332, 388, -6, -1, fill="#FFF1B0", col=COL["boss"], label="TREASURY z -6")
        s.add(f'<path d="M{sx(436):.1f},{sz(0):.1f} L{sx(420):.1f},{sz(-3):.1f} L{sx(388):.1f},{sz(-6):.1f}" '
              f'fill="none" stroke="{COL["boss"]}" stroke-width="3" stroke-dasharray="4 3"/>')
        s.text(sx(436), sz(-9), "dock ramp (curfew)", 10.5, "bold", COL["boss"], "middle")
        for x0, x1, z, lab in [(276, 292, 14, "SB1"), (428, 446, 14.5, "SB2")]:
            s.add(f'<rect x="{sx(x0):.1f}" y="{sz(z+3):.1f}" width="{sx(x1)-sx(x0):.1f}" height="{3*vs:.1f}" '
                  f'fill="{COL["skyway"]}" stroke="{INK}" stroke-width="1.8"/>')
            s.text(sx((x0 + x1) / 2), sz(z + 4.5), lab, 11.5, "bold", "#1C6FA8", "middle")
        bld(s, sx, sz, 446, 556, 0, 15, COL["enter"], sw=3, floors=(5, 10))
        s.text(sx(452), sz(2) - 2, "lobby", 10.5)
        s.text(sx(452), sz(7) - 2, "mezzanine z 5", 10.5)
        s.text(sx(452), sz(12) - 2, "ballroom z 10", 10.5)
        tower(s, sx, sz, 464, 532, 15, 160, "LARKSPUR")
        s.text(sx(500), sz(16.6), "pool terrace z 15, Skyport X2", 11, "bold", anchor="middle")
        s.add(f'<rect x="{sx(563):.1f}" y="{sz(12.4):.1f}" width="{sx(575)-sx(563):.1f}" height="{1.6*vs:.1f}" '
              f'fill="{COL["viaduct"]}" stroke="{INK}" stroke-width="1.8"/>')
        s.add(f'<rect x="{sx(568):.1f}" y="{sz(10.8):.1f}" width="{sx(570)-sx(568):.1f}" height="{10.8*vs:.1f}" '
              f'fill="{COL["viaduct"]}" stroke="{INK}"/>')
        s.add(f'<rect x="{sx(564):.1f}" y="{sz(16):.1f}" width="{sx(574)-sx(564):.1f}" height="{3.6*vs:.1f}" '
              f'fill="{COL["train"]}" stroke="{INK}" stroke-width="1.6"/>')
        s.text(sx(569), sz(18), "Overline z 12 (M2)", 11.5, "bold", anchor="middle")
        bld(s, sx, sz, 588, 678, 0, 15, COL["podium"])
        tower(s, sx, sz, 604, 664, 15, 180, "COAL TOWER")
        for xm, lab in [(102, "West Row"), (153, "Lamp Alley"), (284, "Hall Ln W"), (436, "Hall Ln E"),
                        (569, "Rail St"), (692, "Ring Ln")]:
            s.text(sx(xm), sz(-2.5), lab, 10.5, anchor="middle")

    panel(540, "B-B'  west > east at y = 410: Cooper Yards, car park, Row Shops, Lattice Tower, Assembly Hall "
               "(Treasury below), Larkspur Hotel, the Overline, Coal Tower, Ring Road garage", (0, 900), 5.0, gB, drawB)
    defs = """<pattern id="sealedS" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(-45)">
      <rect width="9" height="9" fill="#5F6779"/><line x1="0" y1="0" x2="0" y2="9" stroke="#8890A2" stroke-width="2.4"/>
      </pattern>"""
    return svg.save("section.svg", defs)


def render(svg_path, png_path, w, h):
    url = "file:///" + svg_path.replace("\\", "/")
    subprocess.run([CHROME, "--headless=new", "--hide-scrollbars", "--disable-gpu", f"--window-size={w},{h}",
                    f"--screenshot={png_path}", url], check=True, capture_output=True)


if __name__ == "__main__":
    tables()
    p = draw_plan()
    render(p, os.path.join(OUT, "plan.png"), CW, CH)
    s = draw_section()
    render(s, os.path.join(OUT, "section.png"), 2000, 1060)
    print("wrote", p, s)
