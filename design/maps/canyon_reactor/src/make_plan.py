"""Draws plan.svg / plan.png and section.svg / section.png for the canyon reactor, and prints the tables MAP.md uses
(travel times, ziplines, jet hops, sightlines).

    cd "F:/git/val etf/design/maps/canyon_reactor/src"
    PYTHONIOENCODING=utf-8 python make_plan.py

PNG rendering uses headless Chrome (cairosvg is not installed on this PC).
"""
import heapq
import math
import os
import subprocess

import numpy as np

from layout import *  # noqa: F401,F403

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
CHROME = r"C:/Program Files/Google/Chrome/Application/chrome.exe"

SPRINT = 7.0

# ================================================================================================ numbers

def node(n):
    _, x, y, z = NODES[n]
    return np.array([x, y, z], float)


def zip_time(a, b):
    """Seconds on a zipline from a to b (movement.ron zipline: 11 - 15 * dir.z, clamped to 8..13 m/s)."""
    d = b - a
    L = float(np.linalg.norm(d))
    v = min(max(11.0 - 15.0 * d[2] / L, 8.0), 13.0)
    return L / v + 1.0, L, v


def edge_cost(a, b, kind):
    pa, pb = node(a), node(b)
    h = float(np.linalg.norm(pb[:2] - pa[:2]))
    dz = pb[2] - pa[2]
    if kind in ("walk", "vent", "ventdry", "ford"):
        t = h * 1.15 / SPRINT + max(dz, 0) * 0.7 + max(-dz, 0) * 0.2
        if kind == "ford":
            t *= 1.6  # wading the shallows at about 60 % speed
        return t
    if kind == "zip":
        return zip_time(pa, pb)[0]
    if kind == "tram":
        g = TRAMS["gorge"]
        span = math.dist(g["a"], g["b"])
        return 30.0 + span / g["speed"] + 4.0  # average wait, the ride, easing in and out
    if kind == "jet":
        return h / SPRINT * 1.2 + 2.0
    if kind == "slide":
        L = math.hypot(h, dz)
        return L / 11.0 if dz < 0 else L / 2.5
    raise ValueError(kind)


def graph(skip=("ventdry",)):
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


def tables():
    g = graph()
    gv = graph(skip=("ventdry", "vent", "ford"))  # during a vent: the Ford and the Outfall Slot are shut
    out = []
    pois = ["core", "crestM", "uplink", "swallowS", "anvil", "tramE", "haul", "terminal", "comms", "strand", "ranch",
            "hoodoo"]
    short = {"core": "Core Hall", "crestM": "Crest", "uplink": "Uplink", "swallowS": "Swallow Row", "anvil": "Anvil",
             "tramE": "Tram East", "haul": "Haul Camp", "terminal": "Terminal", "comms": "Comms", "strand": "Strand",
             "ranch": "Ranch", "hoodoo": "Hoodoos"}
    out.append("| from \\ to | " + " | ".join(short[p] for p in pois) + " |")
    out.append("|---" * (len(pois) + 1) + "|")
    for a in pois:
        d = dijkstra(g, a)
        out.append(f"| **{short[a]}** | " + " | ".join("–" if a == b else f"{d[b]:.0f}" for b in pois) + " |")
    out.append("")
    # spawns
    out.append("| Spawn | Side | to the Core Hall | nearest POI | Extracts (s to reach the extract point) |")
    out.append("|---|---|---|---|---|")
    big = ["core", "uplink", "swallowS", "anvil", "tramE", "haul", "terminal", "comms", "strand", "ranch", "hoodoo",
           "boathouse", "mirror", "staff", "ranger", "quarry", "bonebar", "overlook"]
    ext_node = {"X1": "uplink", "X2": "liftfoot", "X3": "terminal", "X4": "adit"}
    for s in ["S1", "S2", "S3", "S7", "S8", "S4", "S5", "S6"]:
        d = dijkstra(g, s)
        near = min((p for p in big), key=lambda p: d[p])
        side = SPAWN_SIDE[s]
        ex = []
        for x in SIDE_EXTRACTS[side]:
            n = ext_node[x]
            t = d[n]
            if x == "X2":
                t = min(d["liftfoot"], d["liftshelf"])
            ex.append(f"{x} {t:.0f}")
        out.append(f"| {NODES[s][0]} | {side} | {d['core']:.0f} s | {NODES[near][0]} {d[near]:.0f} s | "
                   + "; ".join(ex) + " |")
    out.append("")
    # vent effect
    for a, b in [("strand", "outfall"), ("strand", "core"), ("swallowS", "liftfoot"), ("anvilfoot", "corkmouth")]:
        d1, d2 = dijkstra(g, a)[b], dijkstra(gv, a)[b]
        out.append(f"- {NODES[a][0]} > {NODES[b][0]}: {d1:.0f} s normally, {d2:.0f} s during a vent")
    out.append("")
    # ziplines
    out.append("| Line | From > to | Length | Drop | Down: speed, time | Up: speed, time |")
    out.append("|---|---|---|---|---|---|")
    for k, (a, b, note) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        t1, L, v1 = zip_time(pa, pb)
        t2, _, v2 = zip_time(pb, pa)
        down, up = ((v1, t1), (v2, t2)) if pb[2] < pa[2] else ((v2, t2), (v1, t1))
        out.append(f"| {k} | {NODES[a][0]} (z {pa[2]:.0f}) > {NODES[b][0]} (z {pb[2]:.0f}) | {L:.0f} m | "
                   f"{abs(pa[2]-pb[2]):.0f} m | {down[0]:.1f} m/s, {down[1]:.0f} s | {up[0]:.1f} m/s, {up[1]:.0f} s |")
    out.append("")
    g2 = TRAMS["gorge"]
    span = math.dist(g2["a"], g2["b"])
    out.append(f"Gorge Tram span {span:.0f} m: {span / g2['speed'] + 4:.0f} s a crossing.")
    o = TRAMS["overland"]
    inmap = math.dist(o["a"], o["tower"]) + math.dist(o["tower"], o["out"])
    out.append(f"Overland Tram inside the bounds: {inmap:.0f} m, {inmap / o['speed']:.0f} s from the terminal to the edge.")
    lift = math.dist(LIFT["foot"], LIFT["head"])
    out.append(f"Cliff Lift track: {lift:.0f} m (foot to head), {lift / LIFT['speed']:.0f} s at {LIFT['speed']} m/s.")
    out.append("")
    out.append("| Line | Length | What |")
    out.append("|---|---|---|")
    for k, a, b, what in SIGHTLINES:
        out.append(f"| {k} | {math.dist(a, b):.0f} m | {what} |")
    print("\n".join(out))


# ================================================================================================ drawing

S = 1.35
OX, OY = 36, 92
MAP_W, MAP_H = W_M * S, H_M * S
CW, CH = 2000, int(OY + MAP_H + 60)


def X(x):
    return OX + x * S


def Y(y):
    return OY + (H_M - y) * S


def P(p):
    return f"{X(p[0]):.1f},{Y(p[1]):.1f}"


def path(pts, close=True):
    return "M" + " L".join(P(p) for p in pts) + (" Z" if close else "")


INK = "#1E1612"
COL = dict(mesa="#EDCFA2", mesa_hi="#F3DDB6", mesa_lo="#E3BF8E", cliff="#C8704A", ledge="#E6AE76", floor="#EFE0C2",
           anvil="#DC9C68", water="#4DB6CB", res="#3C9CBA", slot="#5A2618", concrete="#F3F2EC", roof="#D6DCE0",
           zip="#7A3FD0", tram="#1E1612", jet="#F08A12", slide="#8B4A22", mover="#FFD23F", extract="#1E9E55",
           west="#138E9E", east="#E0503A", boss="#D7263D", enemy="#B3122E", power="#F2B705", path="#FFFFFF")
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

    def save(self, name, defs=""):
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" '
               f'viewBox="0 0 {self.w} {self.h}"><defs>{defs}</defs>' + "\n".join(self.o) + "</svg>")
        p = os.path.join(OUT, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(svg)
        return p


DEFS = f"""
<pattern id="hatch" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <line x1="0" y1="0" x2="0" y2="10" stroke="{COL['boss']}" stroke-width="3" stroke-opacity="0.55"/></pattern>
<marker id="arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
  <path d="M0,0 L10,5 L0,10 z" fill="{INK}"/></marker>
<marker id="arrz" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0,0 L10,5 L0,10 z" fill="{COL['zip']}"/></marker>
<marker id="arrj" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">
  <path d="M0,0 L10,5 L0,10 z" fill="{COL['jet']}"/></marker>
<marker id="arrs" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">
  <path d="M0,0 L10,5 L0,10 z" fill="{COL['slide']}"/></marker>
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
        svg.text(x, y + 4.2, label, size=10.5, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)


def rim_ticks(svg, pts, inward, every=9.0, length=7.0, width=1.4):
    """Cliff hachures: short ink ticks along a rim line, pointing down the cliff (inward is +1 or -1 normal)."""
    p = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(p, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)])
    out = []
    for t in np.arange(0, s[-1], every):
        i = min(np.searchsorted(s, t, side="right") - 1, len(p) - 2)
        f = (t - s[i]) / max(seg[i], 1e-6)
        q = p[i] + (p[i + 1] - p[i]) * f
        d = (p[i + 1] - p[i]) / max(seg[i], 1e-6)
        n = np.array([-d[1], d[0]]) * inward
        a, b = q, q + n * length / S
        out.append(f"M{P(a)} L{P(b)}")
    svg.add(f'<path d="{" ".join(out)}" stroke="{INK}" stroke-width="{width}" fill="none" stroke-opacity="0.75"/>')


def draw_plan():
    svg = Svg(CW, CH)
    svg.add(f'<rect width="{CW}" height="{CH}" fill="#FBF6EC"/>')
    # clip the map to its bounds
    svg.add(f'<clipPath id="mapclip"><rect x="{OX}" y="{OY}" width="{MAP_W}" height="{MAP_H}"/></clipPath>')
    svg.add('<g clip-path="url(#mapclip)">')
    svg.add(f'<rect x="{OX}" y="{OY}" width="{MAP_W}" height="{MAP_H}" fill="{COL["mesa"]}"/>')
    signal = [(640, 700), (744, 1000), (1200, 1000), (1200, 530), (1082, 526), (1030, 522), (985, 498), (942, 508),
              (905, 486), (870, 496), (838, 472), (806, 486), (700, 640)]
    svg.add(f'<path d="{path(signal)}" fill="{COL["mesa_hi"]}"/>')
    saddle = [(0, 0), (0, 336), (150, 336), (192, 330), (240, 322), (282, 302), (322, 300), (362, 268), (404, 276),
              (444, 250), (484, 262), (518, 244), (480, 150), (400, 0)]
    svg.add(f'<path d="{path(saddle)}" fill="{COL["mesa_lo"]}"/>')
    shore = [(0, 840), (0, 1000), (380, 1000), (392, 900), (412, 820), (300, 800), (150, 830)]
    svg.add(f'<path d="{path(shore)}" fill="{COL["mesa_lo"]}"/>')
    southrim = [(520, 0), (560, 80), (640, 130), (760, 185), (850, 270), (900, 330), (1200, 330), (1200, 0)]
    svg.add(f'<path d="{path(southrim)}" fill="{COL["mesa_lo"]}" fill-opacity="0.55"/>')
    # washes (shallow dry gullies on the mesas: cover routes)
    for w in [[(20, 480), (80, 470), (130, 440), (170, 450), (220, 420), (260, 430)],
              [(60, 760), (110, 740), (150, 700), (190, 690), (230, 650)],
              [(960, 860), (1010, 830), (1060, 840), (1110, 800), (1190, 810)],
              [(940, 420), (990, 400), (1030, 410), (1080, 360), (1140, 340), (1190, 300)],
              [(80, 200), (130, 220), (170, 200), (230, 230), (290, 210)]]:
        svg.add(f'<path d="{path(smooth(w, 8), False)}" fill="none" stroke="#C9A06E" stroke-width="5" '
                f'stroke-linecap="round"/>')
    # the gorge
    svg.add(f'<path d="{path(GORGE)}" fill="{COL["cliff"]}"/>')
    svg.add(f'<path d="{path(smooth(RESERVOIR_RIM, 8))}" fill="{COL["cliff"]}"/>')
    svg.add(f'<path d="{path(LEDGE_W_POLY)}" fill="{COL["ledge"]}"/>')
    svg.add(f'<path d="{path(LEDGE_E_POLY)}" fill="{COL["ledge"]}"/>')
    svg.add(f'<path d="{path(NECK)}" fill="{COL["ledge"]}"/>')
    svg.add(f'<path d="{path(FLOOR)}" fill="{COL["floor"]}"/>')
    svg.add(f'<path d="{path(ANVIL_POLY)}" fill="{COL["anvil"]}" stroke="{INK}" stroke-width="2"/>')
    rim_ticks(svg, np.vstack([ANVIL_POLY, ANVIL_POLY[:1]]), inward=1, every=8, length=6)
    svg.add(f'<path d="{path(WATER)}" fill="{COL["water"]}"/>')
    svg.add(f'<path d="{path(smooth(RESERVOIR, 8))}" fill="{COL["res"]}"/>')
    # rims (ink) and cliff hachures
    rw, re_ = side(RIM_W, False), side(RIM_E, True)
    keep_w = rw[:, 1] < 702
    keep_e = re_[:, 1] < 702
    for pts, inward in ((rw[keep_w], 1), (re_[keep_e], -1)):
        svg.add(f'<path d="{path(pts, False)}" fill="none" stroke="{INK}" stroke-width="2.6"/>')
        rim_ticks(svg, pts, inward)
    rr = smooth(RESERVOIR_RIM, 8)
    svg.add(f'<path d="{path(rr, False)}" fill="none" stroke="{INK}" stroke-width="2.6"/>')
    rim_ticks(svg, rr, -1)
    for poly in (LEDGE_W_POLY, LEDGE_E_POLY):
        svg.add(f'<path d="{path(poly)}" fill="none" stroke="{INK}" stroke-width="1" stroke-opacity="0.5"/>')
    # slot canyons
    for name, s in SLOTS.items():
        pts = smooth(s["pts"], 10)
        svg.add(f'<path d="{path(pts, False)}" fill="none" stroke="{COL["slot"]}" stroke-width="9" '
                f'stroke-linecap="round" stroke-linejoin="round"/>')
        svg.add(f'<path d="{path(pts, False)}" fill="none" stroke="#B9744F" stroke-width="2.2" '
                f'stroke-dasharray="5 4"/>')
    # the dam
    dam = [(462, 724), (500, 740), (545, 747), (590, 743), (632, 726), (622, 699), (470, 699)]
    svg.add(f'<path d="{path(dam)}" fill="{COL["concrete"]}" stroke="{INK}" stroke-width="2.4"/>')
    for yy in (706, 714):
        svg.add(f'<path d="M{P((474, yy))} L{P((620, yy))}" stroke="{INK}" stroke-width="1" stroke-opacity="0.35"/>')
    svg.add(f'<path d="{path(DAM_CREST, False)}" fill="none" stroke="{INK}" stroke-width="1.4" '
            f'stroke-dasharray="6 4"/>')
    x0, y0, x1, y1 = TURBINE_HALL
    svg.add(f'<path d="{path([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])}" fill="{COL["roof"]}" stroke="{INK}" '
            f'stroke-width="2.2"/>')
    for xx in range(515, 596, 20):
        svg.add(f'<circle cx="{X(xx+5):.1f}" cy="{Y(685):.1f}" r="{5*S:.1f}" fill="none" stroke="{INK}" '
                f'stroke-width="1.2"/>')
    svg.add(f'<path d="{path(smooth(SPILLWAY, 6), False)}" fill="none" stroke="{COL["water"]}" stroke-width="9"/>')
    for ix, iy in INTAKES:
        svg.add(f'<path d="M{P((ix, 742))} L{P((ix, iy))}" stroke="{INK}" stroke-width="2"/>')
        svg.add(f'<circle cx="{X(ix):.1f}" cy="{Y(iy):.1f}" r="{7*S:.1f}" fill="{COL["concrete"]}" stroke="{INK}" '
                f'stroke-width="2.2"/>')
    # the Ford: a line of stepping boulders over the shallows
    for f in np.linspace(0, 1, 7):
        p = np.array([600, 626]) + (np.array([648, 620]) - np.array([600, 626])) * f
        svg.add(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="3.6" fill="#F4ECDC" stroke="{INK}" '
                f'stroke-width="1.2"/>')
    # the Sentinels (rock fins on the floor) and the Bone Bar's wrecks
    for c, a in [((605, 596), 35), ((684, 584), 50)]:
        svg.add(f'<ellipse cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" rx="{5*S:.1f}" ry="{12*S:.1f}" '
                f'transform="rotate({a} {X(c[0]):.1f} {Y(c[1]):.1f})" fill="{COL["cliff"]}" stroke="{INK}" '
                f'stroke-width="2"/>')
    for c in [(628, 312), (650, 292), (612, 296)]:
        svg.add(f'<rect x="{X(c[0])-6:.1f}" y="{Y(c[1])-4:.1f}" width="12" height="8" fill="#E2B33C" stroke="{INK}" '
                f'stroke-width="1.4"/>')
    # the Core Hall (underground) and tunnels
    cx, cy = CORE["c"]
    svg.add(f'<circle cx="{X(cx):.1f}" cy="{Y(cy):.1f}" r="{CORE["r"]*S:.1f}" fill="#FFF1C2" fill-opacity="0.85" '
            f'stroke="{INK}" stroke-width="2.4" stroke-dasharray="7 4"/>')
    svg.add(f'<circle cx="{X(cx):.1f}" cy="{Y(cy):.1f}" r="{14*S:.1f}" fill="none" stroke="#18B6C9" '
            f'stroke-width="5"/>')
    for a, b, col, dash in [("crestE", "core", INK, "6 4"), ("portal", "core", INK, "6 4"), ("turb", "core", INK, "3 4"),
                            ("intake", "core", "#18B6C9", "8 5")]:
        pa, pb = node(a), node(b)
        svg.add(f'<path d="M{P(pa)} L{P(pb)}" stroke="{col}" stroke-width="2.4" stroke-dasharray="{dash}" '
                f'fill="none"/>')
    # paths
    road_like = {"Mesa Road switchbacks", "the Shelf", "Crest Stair", "Abutment Stair", "Quarry Ramp", "Tram Stair",
                 "Ranch Trail (switchbacks)", "Swing Bridge", "shore path", "Swallow Row", "the Steps", "Ferry Steps",
                 "the Chimney (stair tower)", "Bridge Ladder", "lift maintenance ladder"}
    for a, b, kind, note in EDGES:
        if kind != "walk" or not note or a.startswith("S") and a[1:].isdigit():
            continue
        if a in ("core",) or b in ("core",):
            continue
        pa, pb = node(a), node(b)
        w = 3.2 if note in road_like else 2.0
        svg.add(f'<path d="M{P(pa)} L{P(pb)}" stroke="{INK}" stroke-opacity="0.35" stroke-width="{w+2}" '
                f'fill="none" stroke-linecap="round"/>')
        svg.add(f'<path d="M{P(pa)} L{P(pb)}" stroke="{COL["path"]}" stroke-width="{w}" fill="none" '
                f'stroke-linecap="round"/>')
    # the Shelf road along the east ledge
    svg.add(f'<path d="{path(LEDGE_E_MID, False)}" stroke="#8F8A80" stroke-width="7" fill="none"/>')
    svg.add(f'<path d="{path(LEDGE_E_MID, False)}" stroke="#FFFFFF" stroke-width="1.2" stroke-dasharray="6 6" '
            f'fill="none"/>')
    # Swallow Row's houses
    mid = LEDGE_W_MID
    for i in range(4, len(mid) - 8, 4):
        p, q = mid[i], mid[i + 1]
        d = (q - p) / np.linalg.norm(q - p)
        n = np.array([-d[1], d[0]])
        c = p - n * 4
        corners = [c + d * 4 + n * 4, c + d * 4 - n * 5, c - d * 4 - n * 5, c - d * 4 + n * 4]
        svg.add(f'<path d="{path(corners)}" fill="#F7F3EA" stroke="{INK}" stroke-width="1.6"/>')

    def bldg(x, y, w, h, fill="#F7F3EA", rot=0):
        svg.add(f'<rect x="{X(x)-w*S/2:.1f}" y="{Y(y)-h*S/2:.1f}" width="{w*S:.1f}" height="{h*S:.1f}" fill="{fill}" '
                f'stroke="{INK}" stroke-width="1.8" transform="rotate({rot} {X(x):.1f} {Y(y):.1f})"/>')

    # Uplink Station: compound, berm, emitter ring
    svg.add(f'<rect x="{X(245):.1f}" y="{Y(722):.1f}" width="{75*S:.1f}" height="{62*S:.1f}" fill="#F5EFE2" '
            f'stroke="{INK}" stroke-width="1.6" stroke-dasharray="4 3"/>')
    svg.add(f'<path d="M{P((322, 724))} Q{P((334, 690))} {P((322, 658))}" stroke="#A0522D" stroke-width="7" '
            f'fill="none"/>')
    svg.add(f'<circle cx="{X(282):.1f}" cy="{Y(692):.1f}" r="{13*S:.1f}" fill="#DFF7FB" stroke="{INK}" '
            f'stroke-width="2.4"/>')
    svg.add(f'<circle cx="{X(282):.1f}" cy="{Y(692):.1f}" r="{5*S:.1f}" fill="#18B6C9" stroke="{INK}" '
            f'stroke-width="1.5"/>')
    bldg(260, 668, 18, 10)
    bldg(305, 712, 12, 8)
    # power line to the Uplink
    svg.add(f'<path d="{path(PYLONS, False)}" stroke="{COL["power"]}" stroke-width="3" stroke-dasharray="10 5" '
            f'fill="none"/>')
    for p in PYLONS:
        svg.add(f'<rect x="{X(p[0])-4:.1f}" y="{Y(p[1])-4:.1f}" width="8" height="8" fill="{INK}"/>')
    # Mirror Field
    for i in range(7):
        bldg(150 + i * 13, 520, 5, 46, fill="#9FD3E6")
    # Overlook, Boathouse, Ranch
    bldg(440, 712, 16, 12, rot=-10)
    bldg(398, 905, 18, 9, rot=20)
    for x, y, w, h in [(220, 156, 20, 12), (246, 140, 14, 18), (212, 132, 10, 8)]:
        bldg(x, y, w, h, fill="#F0D9C0")
    svg.add(f'<circle cx="{X(262):.1f}" cy="{Y(162):.1f}" r="5" fill="{INK}"/>')
    # Comms Array, Staff Village, Haul Camp, stations, Ranger Post, Quarry, Tram Tower
    for c, r in [((866, 806), 9), ((892, 792), 7), ((880, 780), 5)]:
        svg.add(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{r*S:.1f}" fill="#F7F3EA" stroke="{INK}" '
                f'stroke-width="1.8"/>')
    bldg(900, 812, 14, 10)
    for i in range(3):
        for j in range(3):
            bldg(985 + i * 24, 655 + j * 22, 13, 10)
    for x, y in [(850, 452), (858, 436), (846, 426)]:
        bldg(x, y, 10, 6, rot=60)
    bldg(606, 540, 10, 8, fill=COL["roof"])
    bldg(773, 572, 10, 8, fill=COL["roof"])
    bldg(838, 348, 14, 10, fill=COL["roof"], rot=10)
    bldg(1090, 390, 12, 9)
    svg.add(f'<path d="{path([(660, 120), (730, 132), (752, 96), (700, 70), (650, 84)])}" fill="#D9A877" '
            f'stroke="{INK}" stroke-width="1.6"/>')
    svg.add(f'<rect x="{X(926):.1f}" y="{Y(334):.1f}" width="{8*S:.1f}" height="{8*S:.1f}" fill="{INK}"/>')
    # Hoodoo Garden
    rng = np.random.default_rng(7)
    for i in range(14):
        x, y = 975 + rng.uniform(0, 100), 125 + rng.uniform(0, 85)
        svg.add(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="{rng.uniform(2.5, 5)*S:.1f}" fill="{COL["cliff"]}" '
                f'stroke="{INK}" stroke-width="1.5"/>')
    svg.add(f'<circle cx="{X(1060):.1f}" cy="{Y(150):.1f}" r="{6*S:.1f}" fill="#A9472A" stroke="{INK}" '
            f'stroke-width="2"/>')
    # ---------------------------------------------------------------- movement lines
    for k, (a, b, _) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        svg.add(f'<path d="M{P(pa)} L{P(pb)}" stroke="{COL["zip"]}" stroke-width="3.2" stroke-dasharray="9 5" '
                f'fill="none" marker-end="url(#arrz)"/>')
        for p in (pa, pb):
            svg.add(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="4.5" fill="{COL["zip"]}" stroke="{INK}"/>')
    g = TRAMS["gorge"]
    svg.add(f'<path d="M{P(g["a"])} L{P(g["b"])}" stroke="{INK}" stroke-width="5" fill="none"/>')
    svg.add(f'<path d="M{P(g["a"])} L{P(g["b"])}" stroke="#FFFFFF" stroke-width="1.6" fill="none"/>')
    for f in (0.38, 0.62):
        p = np.array(g["a"][:2]) + (np.array(g["b"][:2]) - np.array(g["a"][:2])) * f
        svg.add(f'<rect x="{X(p[0])-7:.1f}" y="{Y(p[1])-7:.1f}" width="14" height="14" fill="#E23D2E" '
                f'stroke="{INK}" stroke-width="2"/>')
    o = TRAMS["overland"]
    svg.add(f'<path d="M{P(o["a"])} L{P(o["tower"])} L{P(o["out"])}" stroke="{INK}" stroke-width="5" fill="none" '
            f'marker-end="url(#arr)"/>')
    svg.add(f'<path d="M{P(o["a"])} L{P(o["tower"])} L{P(o["out"])}" stroke="#FFFFFF" stroke-width="1.6" '
            f'fill="none"/>')
    p = np.array([1010, 320])
    svg.add(f'<rect x="{X(p[0])-8:.1f}" y="{Y(p[1])-8:.1f}" width="16" height="16" fill="#E23D2E" stroke="{INK}" '
            f'stroke-width="2"/>')
    # the Cliff Lift (an inclined lift up the east wall)
    svg.add(f'<path d="M{P(LIFT["foot"])} L{P(LIFT["head"])}" stroke="{INK}" stroke-width="7" fill="none"/>')
    svg.add(f'<path d="M{P(LIFT["foot"])} L{P(LIFT["head"])}" stroke="{COL["extract"]}" stroke-width="3" '
            f'fill="none"/>')
    svg.add(f'<rect x="{X(888)-9:.1f}" y="{Y(402)-9:.1f}" width="18" height="18" fill="{COL["extract"]}" '
            f'stroke="{INK}" stroke-width="2"/>')
    # jets
    for k, (c, gap, rise, _) in JETS.items():
        x, y = c
        if k == "J3":
            pts = [(1000, 180), (1012, 172), (1022, 168), (1032, 162), (1046, 156), (1060, 150)]
        elif k == "J4":
            pts = [(565, 750), (572, 766), (576, 778)]
        else:
            pts = [(x, y + 12), (x + 6, y), (x, y - 12)]
        svg.add(f'<path d="{path(smooth(pts, 6), False)}" stroke="{COL["jet"]}" stroke-width="3.5" '
                f'stroke-dasharray="2 5" stroke-linecap="round" fill="none" marker-end="url(#arrj)"/>')
    # slides
    for k, (a, b, _) in SLIDES.items():
        svg.add(f'<path d="M{P(a)} L{P(b)}" stroke="{COL["slide"]}" stroke-width="4" fill="none" '
                f'stroke-dasharray="12 4" marker-end="url(#arrs)"/>')
    # ---------------------------------------------------------------- enemies, boss
    boss = [(450, 694), (458, 735), (545, 764), (640, 752), (700, 772), (734, 742), (726, 704), (668, 670), (560, 664),
            (480, 668)]
    svg.add(f'<path d="{path(boss)}" fill="url(#hatch)" stroke="{COL["boss"]}" stroke-width="3" '
            f'stroke-dasharray="10 5"/>')
    for x, y, lab in [(694, 746, "B1"), (540, 680, "B2"), (520, 750, "B3")]:
        svg.add(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="12" fill="{COL["boss"]}" stroke="{INK}" stroke-width="2"/>')
        svg.text(X(x), Y(y) + 4.5, lab, size=11, weight="bold", fill="#FFFFFF", anchor="middle", halo=False)
    for x, y in [(632, 680), (652, 694), (514, 668), (596, 668)]:
        enemy(svg, X(x), Y(y), "T", "square")
    # dog packs and their patrols
    for pts in [[(612, 614), (700, 470), (728, 420), (700, 330), (640, 300), (560, 262), (518, 244)],
                [(806, 486), (824, 484), (870, 494), (905, 484), (942, 506)],
                [(536, 272), (518, 244), (470, 190), (430, 120), (410, 30)]]:
        svg.add(f'<path d="{path(smooth(pts, 6), False)}" stroke="{COL["enemy"]}" stroke-width="2.2" '
                f'stroke-dasharray="3 4" fill="none"/>')
    for x, y, lab in [(700, 455, "D"), (900, 492, "D"), (440, 140, "D")]:
        enemy(svg, X(x), Y(y), lab)
    # drones: one loop along the gorge at mid height
    loop = [(600, 650), (690, 575), (770, 470), (770, 360), (680, 290), (600, 300), (640, 430), (600, 560), (600, 650)]
    svg.add(f'<path d="{path(smooth(loop, 8), False)}" stroke="{COL["enemy"]}" stroke-width="1.6" '
            f'stroke-dasharray="1 5" stroke-linecap="round" fill="none"/>')
    for x, y in [(770, 410), (620, 470)]:
        enemy(svg, X(x), Y(y), "Dr")
    # the heavy walker on the Shelf
    enemy(svg, X(852), Y(380), "W")
    svg.add('</g>')
    # map frame
    svg.add(f'<rect x="{OX}" y="{OY}" width="{MAP_W}" height="{MAP_H}" fill="none" stroke="{INK}" stroke-width="3"/>')
    # ---------------------------------------------------------------- badges and labels
    for k, (_, n, _, _) in EXTRACTS.items():
        pass
    extract_badge(svg, X(250), Y(730), "X1")
    extract_badge(svg, X(904), Y(420), "X2")
    extract_badge(svg, X(812), Y(332), "X3")
    extract_badge(svg, X(510), Y(290), "X4")
    for s, (name, x, y, z) in NODES.items():
        if s in SPAWN_SIDE:
            spawn_badge(svg, X(min(max(x, 14), 1186)), Y(min(max(y, 14), 986)), s, SPAWN_SIDE[s])
    movers = [("M1", 622, 656), ("M2", 478, 752), ("M3", 690, 538), ("M4", 872, 372), ("M5", 980, 352),
              ("M6", 360, 720), ("M7", 630, 772), ("M8", 806, 548)]
    for lab, x, y in movers:
        hexagon(svg, X(x), Y(y), lab)
    for k, (a, b, _) in ZIPLINES.items():
        pa, pb = node(a), node(b)
        m = (pa + pb) / 2
        off = {"Z1": (-24, 0), "Z2": (0, -12), "Z3": (0, -10), "Z4": (-22, 8), "Z5": (0, 14)}[k]
        svg.text(X(m[0]) + off[0], Y(m[1]) + off[1], k, size=13, weight="bold", fill=COL["zip"], anchor="middle")
    for k, (c, *_r) in JETS.items():
        off = {"J1": (14, 4), "J2": (12, -12), "J3": (-8, -18), "J4": (16, 0)}[k]
        svg.text(X(c[0]) + off[0], Y(c[1]) + off[1], k, size=13, weight="bold", fill="#B85C00")
    for k, (a, b, _) in SLIDES.items():
        off = {"SL1": (-40, 12), "SL2": (-48, 30)}[k]
        svg.text(X(a[0]) + off[0], Y(a[1]) + off[1], k, size=12.5, weight="bold", fill=COL["slide"])

    L = svg.text
    big, med, sm = 17, 14.5, 12.5
    L(X(560), Y(860), "THE RESERVOIR (water z 55)", big, "bold", "#FFFFFF", "middle", halo=False)
    L(X(560), Y(838), "out of bounds: deep, cold, a kill volume", sm, fill="#E8F6FA", anchor="middle", halo=False)
    L(X(150), Y(640), "WEST MESA  z 86", big, "bold")
    L(X(1010), Y(900), "SIGNAL MESA  z 92", big, "bold")
    L(X(1040), Y(270), "EAST MESA  z 82", big, "bold")
    L(X(60), Y(270), "SADDLEBACK  z 78", big, "bold")
    L(X(120), Y(880), "Reservoir West Shore (slopes 86 to 55)", sm, style="italic")
    L(X(600), Y(28), "SOUTH RIM  z 70-76", med, "bold")
    # hot zone
    L(X(440), Y(822), "HOLLOW SUN REACTOR  (hot zone, L4)", big, "bold", COL["boss"])
    L(X(440), Y(806), "the dam, crest z 60; Core Hall z 30-55 in the rock", sm)
    L(X(723), Y(760), "Core Hall L4", med, "bold")
    L(X(725), Y(745), "(underground, z 30-55)", sm)
    L(X(500), Y(662), "Turbine Hall L3", med, "bold", anchor="end")
    L(X(500), Y(648), "z 2-20, Coolant Galleries below (z -6)", sm, anchor="end")
    L(X(592), Y(790), "Intake Towers L2", sm, "bold")
    L(X(640), Y(672), "Core Portal", sm, "bold")
    L(X(700), Y(650), "Outfall Slot", sm, "bold", COL["slot"])
    # west
    L(X(205), Y(756), "Uplink Station L3", med, "bold")
    L(X(205), Y(742), "beam station, z 86, tower to 112", sm)
    L(X(120), Y(562), "Mirror Field L1", med, "bold")
    L(X(392), Y(732), "Overlook L2", med, "bold")
    L(X(370), Y(928), "Boathouse L2", med, "bold")
    L(X(400), Y(628), "Swallow Row L2-L3", med, "bold")
    L(X(400), Y(614), "cliff village, ledge z 42", sm)
    L(X(570), Y(514), "Tram West", sm, "bold")
    L(X(612), Y(470), "The Neck", sm, "bold")
    L(X(632), Y(408), "Anvil", med, "bold")
    L(X(618), Y(394), "Lookout L2, z 56", sm)
    L(X(560), Y(320), "Bone Bar L1", med, "bold")
    L(X(560), Y(306), "flotsam after vents", sm, style="italic")
    L(X(626), Y(578), "Sentinels", sm, "bold", anchor="end")
    L(X(588), Y(632), "The Strand / Ford", sm, "bold", anchor="end")
    L(X(196), Y(356), "Dry Fork (slot)", med, "bold", COL["slot"])
    L(X(170), Y(186), "Windmill Ranch L2", med, "bold")
    L(X(474), Y(306), "Drain Adit", sm, "bold")
    L(X(330), Y(46), "Canyon Mouth", sm, "bold")
    # east
    L(X(905), Y(820), "Comms Array L3", med, "bold")
    L(X(975), Y(725), "Staff Village L2", med, "bold")
    L(X(790), Y(586), "Tram East", sm, "bold")
    L(X(870), Y(458), "Haul Camp L2", med, "bold")
    L(X(905), Y(402), "Cliff Lift", med, "bold")
    L(X(905), Y(388), "incline, floor to the Lift Head", sm)
    L(X(850), Y(318), "Overland Terminal L2", med, "bold")
    L(X(1030), Y(342), "to Redmesa (out)", sm, style="italic")
    L(X(1090), Y(374), "Ranger Post L1", sm, "bold")
    L(X(990), Y(530), "Corkscrew (slot) L2", med, "bold", COL["slot"])
    L(X(830), Y(510), "Slot Bridge", sm, "bold")
    L(X(1072), Y(208), "Hoodoo Garden L1-L2", med, "bold")
    L(X(1072), Y(134), "The Spire z 97", sm, "bold")
    L(X(640), Y(150), "South Rim Quarry L2", med, "bold")
    L(X(700), Y(238), "Swing Bridge", sm, "bold")
    L(X(772), Y(612), "The Shelf (haul road, z 40)", sm, style="italic")
    # ---------------------------------------------------------------- title, scale, north
    L(OX, 34, "THE CANYON REACTOR  (proposed name: HOLLOW SUN)", 26, "bold", halo=False)
    L(OX, 62, "Top-down plan, proposal v0.1. Design frame: x east, y north, metres; bounds 1200 x 1000 m; "
              "heights z in metres above the river at the dam's toe.", 15, halo=False)
    # scale bar
    sx, sy = X(14), OY + MAP_H - 24
    svg.add(f'<rect x="{sx-8}" y="{sy-26}" width="{300*S+40:.0f}" height="46" fill="#FFFFFF" fill-opacity="0.85" '
            f'stroke="{INK}"/>')
    for i in range(3):
        svg.add(f'<rect x="{sx + i*100*S:.1f}" y="{sy}" width="{100*S:.1f}" height="8" '
                f'fill="{INK if i % 2 == 0 else "#FFFFFF"}" stroke="{INK}"/>')
    for i in range(4):
        L(sx + i * 100 * S, sy - 6, f"{i*100} m", 12, anchor="middle", halo=False)
    # north arrow
    nx, ny = OX + MAP_W - 50, OY + 60
    svg.add(f'<circle cx="{nx}" cy="{ny}" r="30" fill="#FFFFFF" fill-opacity="0.85" stroke="{INK}" stroke-width="2"/>')
    svg.add(f'<polygon points="{nx},{ny-24} {nx+10},{ny+12} {nx},{ny+4} {nx-10},{ny+12}" fill="{INK}"/>')
    L(nx, ny + 27, "N", 15, "bold", anchor="middle", halo=False)
    # grid ticks every 100 m on the frame
    for gx in range(0, 1201, 100):
        svg.add(f'<line x1="{X(gx):.1f}" y1="{OY+MAP_H:.1f}" x2="{X(gx):.1f}" y2="{OY+MAP_H+7:.1f}" stroke="{INK}"/>')
        L(X(gx), OY + MAP_H + 21, str(gx), 11.5, anchor="middle", halo=False)
    for gy in range(0, 1001, 100):
        svg.add(f'<line x1="{OX-6}" y1="{Y(gy):.1f}" x2="{OX}" y2="{Y(gy):.1f}" stroke="{INK}"/>')
    # ---------------------------------------------------------------- legend
    lx, ly = OX + MAP_W + 18, OY
    svg.add(f'<rect x="{lx-8}" y="{ly}" width="{CW-lx-6}" height="{MAP_H}" fill="#FFFFFF" stroke="{INK}" '
            f'stroke-width="2"/>')
    y = ly + 28
    L(lx + 4, y, "LEGEND", 17, "bold", halo=False)
    y += 24
    L(lx + 4, y, "Layers (z, metres)", 13.5, "bold", halo=False)
    y += 8
    for col, name in [(COL["mesa_hi"], "Mesa tops 78-97: sniper ground"), (COL["cliff"], "Cliffs (impassable)"),
                      (COL["ledge"], "Ledges 38-46: villages, roads"), (COL["anvil"], "The Anvil butte z 56"),
                      (COL["floor"], "Canyon floor 0-8: close fights"), (COL["water"], "River (wadeable at the Ford)"),
                      (COL["res"], "Reservoir z 55 (out of bounds)")]:
        svg.add(f'<rect x="{lx+4}" y="{y}" width="26" height="15" fill="{col}" stroke="{INK}"/>')
        L(lx + 38, y + 12.5, name, 12.5, halo=False)
        y += 21
    svg.add(f'<line x1="{lx+4}" y1="{y+8}" x2="{lx+30}" y2="{y+8}" stroke="{COL["slot"]}" stroke-width="8"/>')
    L(lx + 38, y + 12.5, "Slot canyon (2-5 m wide)", 12.5, halo=False)
    y += 21
    svg.add(f'<line x1="{lx+4}" y1="{y+8}" x2="{lx+30}" y2="{y+8}" stroke="{INK}" stroke-width="2.4" '
            f'stroke-dasharray="6 4"/>')
    L(lx + 38, y + 12.5, "Underground: halls, tunnels", 12.5, halo=False)
    y += 30
    L(lx + 4, y, "Movement", 13.5, "bold", halo=False)
    y += 8
    items = [
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["zip"]}" stroke-width="3.2" '
         f'stroke-dasharray="9 5"/>', "Zipline Z1-Z5"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{INK}" stroke-width="5"/>'
         f'<rect x="{lx+11}" y="{{y7}}" width="12" height="12" fill="#E23D2E" stroke="{INK}" stroke-width="2"/>',
         "Tram (cable car) and cabin"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{INK}" stroke-width="7"/>'
         f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["extract"]}" stroke-width="3"/>',
         "Cliff Lift (inclined)"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["jet"]}" stroke-width="3.5" '
         f'stroke-dasharray="2 5" stroke-linecap="round"/>', "Jetpack hop J1-J4"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["slide"]}" stroke-width="4" '
         f'stroke-dasharray="12 4"/>', "Scree chute (slide) SL1-SL2"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="#999" stroke-width="5"/>'
         f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="#FFF" stroke-width="3"/>',
         "Road, trail, stair (schematic)"),
        (f'<line x1="{lx+4}" y1="{{y}}" x2="{lx+30}" y2="{{y}}" stroke="{COL["power"]}" stroke-width="3" '
         f'stroke-dasharray="10 5"/>', "Power line to the Uplink"),
    ]
    for shape, name in items:
        svg.add(shape.replace("{y}", f"{y+8}").replace("{y7}", f"{y+2}"))
        L(lx + 38, y + 12.5, name, 12.5, halo=False)
        y += 21
    y += 10
    L(lx + 4, y, "Movers and switches (M)", 13.5, "bold", halo=False)
    y += 6
    for lab, name in [("M1", "Coolant vent (every 6 min)"), ("M2", "Crest gantry, stop-log gates"),
                      ("M3", "Gorge Tram, 2 cabins"), ("M4", "Cliff Lift (called)"),
                      ("M5", "Overland Tram (timetable)"), ("M6", "Power: breaker > Uplink"),
                      ("M7", "Intake tunnel (dry window)"), ("M8", "Haul trucks on the Shelf")]:
        hexagon(svg, lx + 17, y + 13, lab, r=11)
        L(lx + 38, y + 18, name, 12.5, halo=False)
        y += 25
    y += 18
    L(lx + 4, y, "Extracts (X)", 13.5, "bold", halo=False)
    y += 6
    for lab, name in [("X1", "Uplink: needs power"), ("X2", "Cliff Lift: call, ride up"),
                      ("X3", "Overland Tram: timed"), ("X4", "Drain Adit: not at high water")]:
        extract_badge(svg, lx + 21, y + 14, lab)
        L(lx + 44, y + 19, name, 12.5, halo=False)
        y += 28
    y += 18
    L(lx + 4, y, "Spawns (drop pods, 3 each)", 13.5, "bold", halo=False)
    y += 8
    spawn_badge(svg, lx + 17, y + 14, "SW", "W")
    L(lx + 38, y + 19, "West side: S1 S2 S3 S7", 12.5, halo=False)
    y += 26
    spawn_badge(svg, lx + 17, y + 14, "SE", "E")
    L(lx + 38, y + 19, "East side: S4 S5 S6 S8", 12.5, halo=False)
    y += 42
    L(lx + 4, y, "Machines and the boss", 13.5, "bold", halo=False)
    y += 8
    svg.add(f'<rect x="{lx+4}" y="{y}" width="26" height="16" fill="url(#hatch)" stroke="{COL["boss"]}" '
            f'stroke-width="2"/>')
    L(lx + 38, y + 13, "KILN's ground (boss, 40 % a raid)", 12.5, halo=False)
    y += 22
    svg.add(f'<circle cx="{lx+17}" cy="{y+8}" r="10" fill="{COL["boss"]}" stroke="{INK}" stroke-width="2"/>')
    L(lx + 17, y + 12, "B", 10.5, "bold", "#FFFFFF", "middle", halo=False)
    L(lx + 38, y + 13, "Boss spawn B1-B3", 12.5, halo=False)
    y += 24
    for lab, shape, name in [("T", "square", "PICKET sentry post"), ("D", "circle", "HOUND pack (2-3)"),
                             ("Dr", "circle", "LOOKOUT drone (dotted loop)"), ("W", "circle", "TRESTLE heavy walker")]:
        enemy(svg, lx + 17, y + 8, lab, shape)
        L(lx + 38, y + 13, name, 12.5, halo=False)
        y += 23
    svg.add(f'<line x1="{lx+4}" y1="{y+8}" x2="{lx+30}" y2="{y+8}" stroke="{COL["enemy"]}" stroke-width="2.2" '
            f'stroke-dasharray="3 4"/>')
    L(lx + 38, y + 13, "Patrol route", 12.5, halo=False)
    return svg.save("plan.svg", DEFS)


# ================================================================================================ section

def draw_section():
    W, H = 2000, 1180
    svg = Svg(W, H)
    svg.add(f'<rect width="{W}" height="{H}" fill="#FBF6EC"/>')
    svg.text(40, 40, "THE CANYON REACTOR: sections (proposal v0.1). Heights to scale; the vertical is drawn about "
                     "2.3x (A-A') and 1.6x (B-B') the horizontal.", 20, "bold", halo=False)
    sky = "#CFEAF4"

    def panel(top, title, xs_m, prof, extras, zmin=-12, zmax=118):
        """prof: list of (x_m, z) ground polyline; the horizontal is drawn at hs px/m, the vertical at vs px/m."""
        x0, x1 = 110, 1700
        hs = (x1 - x0) / (xs_m[1] - xs_m[0])
        vs = 3.6
        base = top + (zmax - 0) * vs + 30

        def sx(x):
            return x0 + (x - xs_m[0]) * hs

        def sz(z):
            return base - z * vs

        svg.add(f'<rect x="{x0}" y="{sz(zmax):.1f}" width="{x1-x0}" height="{(zmax-zmin)*vs:.1f}" fill="{sky}"/>')
        svg.text(x0, top + 14, title, 17, "bold", halo=False)
        # layer bands
        for z0, z1, col, name in [(78, 98, "#F3DDB6", "MESA TOPS 78-97 m: snipers, the Uplink, the hoodoos"),
                                  (36, 47, "#E6AE76", "LEDGES 36-47 m: Swallow Row, the Shelf, the trams"),
                                  (-6, 9, "#EFE0C2", "CANYON FLOOR -6 to 9 m: slots, galleries, close fights")]:
            svg.add(f'<rect x="{x1+10}" y="{sz(z1):.1f}" width="12" height="{(z1-z0)*vs:.1f}" fill="{col}" '
                    f'stroke="{INK}"/>')
            svg.text(x1 + 28, sz((z0 + z1) / 2) + 5, name.split(":")[0], 13.5, "bold", halo=False)
            svg.text(x1 + 28, sz((z0 + z1) / 2) + 21, name.split(":")[1].strip(), 11.5, halo=False)
        # height scale
        for z in range(0, 111, 10):
            svg.add(f'<line x1="{x0-8}" y1="{sz(z):.1f}" x2="{x0}" y2="{sz(z):.1f}" stroke="{INK}"/>')
            svg.text(x0 - 12, sz(z) + 4, f"{z}", 11.5, anchor="end", halo=False)
            svg.add(f'<line x1="{x0}" y1="{sz(z):.1f}" x2="{x1}" y2="{sz(z):.1f}" stroke="#FFFFFF" '
                    f'stroke-opacity="0.55"/>')
        svg.text(x0 - 40, sz(115), "z (m)", 12, "bold", halo=False)
        ground = [(sx(x), sz(z)) for x, z in prof]
        d = "M" + " L".join(f"{a:.1f},{b:.1f}" for a, b in ground) + f" L{sx(xs_m[1]):.1f},{sz(zmin):.1f} " \
            f"L{sx(xs_m[0]):.1f},{sz(zmin):.1f} Z"
        svg.add(f'<path d="{d}" fill="{COL["cliff"]}" stroke="{INK}" stroke-width="2.6"/>')
        # strata bands (flat cel colour bands in the rock)
        for zb, col in [(70, "#D98A5C"), (50, "#B9603E"), (25, "#D07A50"), (8, "#A94F33")]:
            svg.add(f'<clipPath id="cl{top}{zb}"><path d="{d}"/></clipPath>')
            svg.add(f'<rect x="{x0}" y="{sz(zb+6):.1f}" width="{x1-x0}" height="{6*vs:.1f}" fill="{col}" '
                    f'clip-path="url(#cl{top}{zb})"/>')
        extras(svg, sx, sz)
        # horizontal scale
        for m in range(int(xs_m[0] // 100 * 100), int(xs_m[1]) + 1, 100):
            if m < xs_m[0]:
                continue
            svg.add(f'<line x1="{sx(m):.1f}" y1="{sz(zmin):.1f}" x2="{sx(m):.1f}" y2="{sz(zmin)+6:.1f}" '
                    f'stroke="{INK}"/>')
            svg.text(sx(m), sz(zmin) + 19, f"{m} m", 11, anchor="middle", halo=False)
        svg.add(f'<rect x="{x0}" y="{sz(zmax):.1f}" width="{x1-x0}" height="{(zmax-zmin)*vs:.1f}" fill="none" '
                f'stroke="{INK}" stroke-width="2"/>')
        return sx, sz

    # ---- A-A': west to east along the dam, unfolded: Uplink, Overlook, crest, Core Hall, Signal Mesa
    profA = [(0, 86), (230, 86), (300, 86), (410, 86), (425, 62), (446, 60), (462, 60), (462, 58), (632, 58),
             (632, 60), (650, 61), (660, 90), (700, 92), (900, 92), (1000, 92)]

    def extrasA(s, sx, sz):
        # the dam: crest band and body (we look downstream: the turbine hall sits in front, at the toe)
        s.add(f'<rect x="{sx(462):.1f}" y="{sz(60):.1f}" width="{sx(632)-sx(462):.1f}" height="{60*3.6:.1f}" '
              f'fill="{COL["concrete"]}" stroke="{INK}" stroke-width="2.4"/>')
        for zz in (50, 40, 28):
            s.add(f'<line x1="{sx(470):.1f}" y1="{sz(zz):.1f}" x2="{sx(624):.1f}" y2="{sz(zz):.1f}" stroke="{INK}" '
                  f'stroke-width="1.6" stroke-dasharray="8 4"/>')
            s.text(sx(626), sz(zz) - 4, f"face catwalk z {zz}", 11, anchor="end", halo=False)
        s.add(f'<rect x="{sx(505):.1f}" y="{sz(20):.1f}" width="{sx(598)-sx(505):.1f}" height="{18*3.6:.1f}" '
              f'fill="{COL["roof"]}" stroke="{INK}" stroke-width="2.2"/>')
        s.text(sx(551), sz(11), "TURBINE HALL z 2-20 (L3)", 13, "bold", anchor="middle")
        s.add(f'<rect x="{sx(505):.1f}" y="{sz(0):.1f}" width="{sx(598)-sx(505):.1f}" height="{6*3.6:.1f}" '
              f'fill="#BFEAF2" stroke="{INK}" stroke-width="2"/>')
        s.add(f'<rect x="{sx(505):.1f}" y="{sz(-4.4):.1f}" width="{sx(598)-sx(505):.1f}" height="{1.6*3.6:.1f}" '
              f'fill="#18B6C9" fill-opacity="0.6"/>')
        s.text(sx(551), sz(-2) + 3, "COOLANT GALLERIES z -6..0: flood to z -4.4..+0.6 each vent", 11.5, "bold",
               anchor="middle")
        s.text(sx(540), sz(80), "DAM CREST z 60, gantry M2", 13, "bold", anchor="middle")
        # gantry on the crest
        s.add(f'<path d="M{sx(520):.1f},{sz(60):.1f} L{sx(520):.1f},{sz(74):.1f} L{sx(560):.1f},{sz(74):.1f} '
              f'L{sx(560):.1f},{sz(60):.1f}" fill="none" stroke="#E2B33C" stroke-width="5"/>')
        # the Core Hall in the east abutment
        cx, cz = 700, 42
        s.add(f'<ellipse cx="{sx(cx):.1f}" cy="{sz(cz):.1f}" rx="{sx(722)-sx(678):.1f}" ry="{13*3.6:.1f}" '
              f'fill="#FFF1C2" stroke="{INK}" stroke-width="2.4"/>')
        s.add(f'<ellipse cx="{sx(cx):.1f}" cy="{sz(cz-2):.1f}" rx="{sx(714)-sx(686):.1f}" ry="{5*3.6:.1f}" '
              f'fill="none" stroke="#18B6C9" stroke-width="6"/>')
        s.add(f'<line x1="{sx(672):.1f}" y1="{sz(30):.1f}" x2="{sx(728):.1f}" y2="{sz(30):.1f}" stroke="{INK}" '
              f'stroke-width="3"/>')
        s.add(f'<line x1="{sx(676):.1f}" y1="{sz(40):.1f}" x2="{sx(688):.1f}" y2="{sz(40):.1f}" stroke="{INK}" '
              f'stroke-width="3"/>')
        s.text(sx(700), sz(22), "CORE HALL z 30-55 (L4)", 13, "bold", anchor="middle")
        s.text(sx(700), sz(22) + 15, "control gallery z 40", 11, anchor="middle")
        # tunnels
        s.add(f'<path d="M{sx(634):.1f},{sz(59):.1f} L{sx(676):.1f},{sz(40):.1f}" stroke="{INK}" stroke-width="3" '
              f'stroke-dasharray="7 4"/>')
        s.text(sx(640), sz(66), "crest tunnel", 11)
        s.add(f'<path d="M{sx(600):.1f},{sz(3):.1f} L{sx(640):.1f},{sz(3):.1f} L{sx(640):.1f},{sz(30):.1f} '
              f'L{sx(672):.1f},{sz(30):.1f}" fill="none" stroke="{INK}" stroke-width="3" stroke-dasharray="3 4"/>')
        s.text(sx(646), sz(12), "the Riser (stairs)", 11)
        # reservoir behind the dam (seen through) and the intake tunnel
        s.add(f'<path d="M{sx(632):.1f},{sz(52):.1f} Q{sx(652):.1f},{sz(36):.1f} {sx(680):.1f},{sz(35):.1f}" '
              f'fill="none" stroke="#18B6C9" stroke-width="4" stroke-dasharray="9 5"/>')
        s.text(sx(742), sz(60), "intake tunnel (M7): from the reservoir,", 11, fill="#0E7F8E")
        s.text(sx(742), sz(60) + 14, "dry for 90 s after each vent", 11, fill="#0E7F8E")
        # Uplink tower and beam
        s.add(f'<rect x="{sx(272):.1f}" y="{sz(112):.1f}" width="{sx(288)-sx(272):.1f}" height="{26*3.6:.1f}" '
              f'fill="#F7F3EA" stroke="{INK}" stroke-width="2.2"/>')
        s.add(f'<ellipse cx="{sx(280):.1f}" cy="{sz(110):.1f}" rx="{sx(296)-sx(264):.1f}" ry="9" fill="#DFF7FB" '
              f'stroke="{INK}" stroke-width="2"/>')
        s.add(f'<rect x="{sx(276):.1f}" y="{sz(118):.1f}" width="{sx(284)-sx(276):.1f}" height="{6*3.6:.1f}" '
              f'fill="#7FE6F2" fill-opacity="0.8"/>')
        s.text(sx(280), sz(100), "UPLINK", 12.5, "bold", anchor="middle")
        s.text(sx(205), sz(93), "beam pad z 86 (X1)", 11.5)
        s.add(f'<path d="M{sx(330):.1f},{sz(86):.1f} q4,-22 14,-24 l0,24 z" fill="#A0522D"/>')
        s.text(sx(338), sz(96), "berm", 11)
        # pylons
        for x in (330, 375, 420, 452):
            zg = 86 if x < 412 else 61
            s.add(f'<line x1="{sx(x):.1f}" y1="{sz(zg):.1f}" x2="{sx(x):.1f}" y2="{sz(zg+14):.1f}" stroke="{INK}" '
                  f'stroke-width="3"/>')
        s.add(f'<path d="M{sx(330):.1f},{sz(100):.1f} L{sx(375):.1f},{sz(100):.1f} L{sx(420):.1f},{sz(100):.1f} '
              f'L{sx(452):.1f},{sz(75):.1f} L{sx(500):.1f},{sz(64):.1f}" fill="none" stroke="{COL["power"]}" '
              f'stroke-width="3" stroke-dasharray="10 5"/>')
        s.text(sx(380), sz(104), "power line (M6)", 11.5, "bold", fill="#9A7400")
        s.text(sx(380), sz(54), "Overlook z 60", 12, "bold")
        # Signal Mesa, Z3 to the crest
        s.add(f'<path d="M{sx(735):.1f},{sz(94):.1f} L{sx(545):.1f},{sz(62):.1f}" stroke="{COL["zip"]}" '
              f'stroke-width="3" stroke-dasharray="9 5"/>')
        s.text(sx(760), sz(100), "SIGNAL MESA z 92 (Comms Array)", 13, "bold")
        s.text(sx(640), sz(84), "Z3", 13, "bold", fill=COL["zip"])
        s.text(sx(120), sz(100), "WEST MESA z 86", 13, "bold")
        # steam plume
        for i, (x, z, r) in enumerate([(528, 24, 9), (520, 32, 11), (530, 41, 12), (518, 48, 10)]):
            s.add(f'<circle cx="{sx(x):.1f}" cy="{sz(z):.1f}" r="{r*2.2:.1f}" fill="#FFFFFF" fill-opacity="0.6" '
                  f'stroke="#9FB7C0" stroke-width="1.2"/>')
        s.text(sx(472), sz(35), "vent steam (M1)", 11.5, "bold", fill="#3F6773")

    panel(70, "A-A'  West Mesa > Overlook > Dam Crest (looking downstream) > Core Hall > Signal Mesa", (0, 1000),
          profA, extrasA)

    # ---- B-B': west to east at y 420 through the Anvil and the Cliff Lift
    profB = [(380, 86), (600, 86), (628, 86), (636, 41), (652, 40), (650, 56), (660, 56), (712, 56), (716, 1), (757, 1),
             (757, -1.5), (786, -1.5), (790, 1), (812, 1), (848, 40), (856, 40), (888, 82), (1100, 82)]

    def extrasB(s, sx, sz):
        s.add(f'<rect x="{sx(757):.1f}" y="{sz(-1):.1f}" width="{sx(786)-sx(757):.1f}" height="{3*3.6:.1f}" '
              f'fill="{COL["water"]}"/>')
        s.add(f'<rect x="{sx(757):.1f}" y="{sz(-0.2):.1f}" width="{sx(786)-sx(757):.1f}" height="{0.8*3.6:.1f}" '
              f'fill="#18B6C9" fill-opacity="0.5"/>')
        s.text(sx(771), sz(-6), "river (+0.8 m in a vent)", 11.5, "bold", anchor="middle")
        # Anvil top lookout
        s.add(f'<rect x="{sx(676):.1f}" y="{sz(63):.1f}" width="{sx(692)-sx(676):.1f}" height="{7*3.6:.1f}" '
              f'fill="#F7F3EA" stroke="{INK}" stroke-width="2"/>')
        s.text(sx(684), sz(72), "ANVIL LOOKOUT z 56", 13, "bold", anchor="middle")
        s.text(sx(640), sz(34), "The Neck z 40", 12, "bold", anchor="middle")
        # the lift: incline from the floor to the Lift Head
        s.add(f'<line x1="{sx(812):.1f}" y1="{sz(1):.1f}" x2="{sx(888):.1f}" y2="{sz(82):.1f}" stroke="{INK}" '
              f'stroke-width="7"/>')
        s.add(f'<line x1="{sx(812):.1f}" y1="{sz(1):.1f}" x2="{sx(888):.1f}" y2="{sz(82):.1f}" '
              f'stroke="{COL["extract"]}" stroke-width="3"/>')
        s.add(f'<rect x="{sx(825):.1f}" y="{sz(22):.1f}" width="20" height="18" fill="#E23D2E" stroke="{INK}" '
              f'stroke-width="2" transform="rotate(-36 {sx(830):.1f} {sz(18):.1f})"/>')
        s.add(f'<rect x="{sx(884):.1f}" y="{sz(92):.1f}" width="{sx(904)-sx(884):.1f}" height="{10*3.6:.1f}" '
              f'fill="#F7F3EA" stroke="{INK}" stroke-width="2"/>')
        s.text(sx(930), sz(96), "LIFT HEAD: beam pad (X2)", 13, "bold")
        s.text(sx(868), sz(30), "CLIFF LIFT cage (M4)", 12, "bold")
        s.text(sx(858), sz(46), "THE SHELF z 40", 12.5, "bold")
        # haul camp huts
        s.add(f'<rect x="{sx(850):.1f}" y="{sz(44):.1f}" width="{sx(856)-sx(850):.1f}" height="{4*3.6:.1f}" '
              f'fill="#F7F3EA" stroke="{INK}"/>')
        # zipline Z2 from the Anvil to the Shelf
        s.add(f'<path d="M{sx(700):.1f},{sz(58):.1f} L{sx(850):.1f},{sz(42):.1f}" stroke="{COL["zip"]}" '
              f'stroke-width="3" stroke-dasharray="9 5"/>')
        s.text(sx(770), sz(54), "Z2", 13, "bold", fill=COL["zip"])
        # the drone layer
        s.add(f'<line x1="{sx(640):.1f}" y1="{sz(60):.1f}" x2="{sx(880):.1f}" y2="{sz(60):.1f}" stroke="{COL["enemy"]}" '
              f'stroke-width="1.6" stroke-dasharray="1 5"/>')
        s.text(sx(890), sz(62), "drone loop z 55-70", 11, fill=COL["enemy"])
        s.text(sx(420), sz(92), "WEST MESA z 86", 13, "bold")
        s.text(sx(950), sz(88), "EAST MESA z 82", 13, "bold")
        s.text(sx(736), sz(6), "Anvil foot", 11.5, "bold", anchor="middle")
        # fall damage note
        s.text(sx(392), sz(20), "Falls over 7 m hurt the legs (12 HP a metre; legs have 85): "
               "every layer change is a stair, ladder, lift, zipline or scree chute.", 12.5, "bold", halo=True)

    panel(620, "B-B'  West Mesa > the Neck > the Anvil > river > Cliff Lift and the Shelf > East Mesa (at y = 420)",
          (380, 1100), profB, extrasB)
    return svg.save("section.svg")


def render(svg_path, png_path, w, h):
    url = "file:///" + svg_path.replace("\\", "/")
    subprocess.run([CHROME, "--headless=new", "--hide-scrollbars", "--disable-gpu", f"--window-size={w},{h}",
                    f"--screenshot={png_path}", url], check=True, capture_output=True)


if __name__ == "__main__":
    tables()
    p = draw_plan()
    render(p, os.path.join(OUT, "plan.png"), CW, CH)
    s = draw_section()
    render(s, os.path.join(OUT, "section.png"), 2000, 1180)
    print("wrote", p, s)
