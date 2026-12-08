"""Rimewell (the ice research station): the layout data, the plan and the section.

Writes ../plan.svg and ../section.svg and prints the distance tables used in ../MAP.md.
Design frame: x east, y north, z up, metres; origin at the map's south-west corner.
Render to PNG with headless Chrome (see ../MAP.md, "Files").
"""
import math, os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)

W_M, H_M = 960, 800          # map bounds (m)
SPRINT = 7.0                  # movement.ron speed.sprint
DETOUR = 1.2                  # straight line -> walked path

# ------------------------------------------------------------------ layout data
POIS = {  # name: (node x, y, loot tier)
    "The Drill": (485, 425, "L4"),
    "The Stilts": (375, 515, "L3"),
    "Power Plant": (225, 335, "L2"),
    "Cat Barn": (610, 325, "L2"),
    "Radar Knoll": (585, 135, "L3"),
    "Met Garden": (330, 215, "L1"),
    "Skiway Tower": (735, 400, "L1"),
    "The Plane": (835, 515, "L3"),
    "Hangar": (857, 283, "L2"),
    "The Ship": (308, 700, "L3"),
    "Crevasse Field": (130, 490, "L1-L2"),
    "Sea Cave": (565, 603, "L2"),
}
SPAWNS = {  # id: (name, side, x0, y0, x1, y1)
    "S1": ("Sea Ice West", "Sea", 5, 660, 25, 760),
    "S2": ("Sea Ice North", "Sea", 500, 775, 600, 795),
    "S3": ("Sea Ice East", "Sea", 880, 760, 950, 790),
    "S4": ("Ridge West", "Land", 40, 92, 140, 112),
    "S5": ("Ridge East", "Land", 690, 28, 790, 48),
    "S6": ("East Plain", "Land", 935, 330, 955, 470),
}
EXTRACTS = {  # id: (name, x, y, z, kind, for)
    "X1": ("Saddle Beacon", 300, 48, 22, "always", "Sea spawns"),
    "X2": ("Ship's Mast", 350, 700, 9, "always", "Land spawns"),
    "X3": ("Drill Floor", 485, 438, 16, "after a core pull", "everyone"),
    "X4": ("Radar Dome", 585, 135, 32, "station power on", "everyone"),
    "X5": ("Sea Cave Relay", 568, 616, 0, "a relay fuse", "everyone"),
}
TRAIN = [(610, 312), (585, 205), (340, 238), (250, 288), (292, 470), (330, 582), (620, 582), (690, 520),
         (690, 365), (650, 318), (610, 312)]
TRAIN_STOPS = [((610, 312), "Cat Barn, 25 s"), ((252, 290), "Power Plant, 15 s")]
ZIPS = {  # id: ((x, y, z), (x, y, z))
    "Z1": ((595, 178, 34), (600, 300, 22)),
    "Z2": ((490, 447, 34), (425, 522, 19)),
    "Z3": ((330, 596, 20), (330, 694, 10)),
}
HANDLINES = [
    [(440, 515), (470, 470), (478, 452)],
    [(520, 420), (570, 345), (575, 335)],
    [(455, 405), (300, 360), (285, 350)],
    [(645, 330), (735, 395)],
    [(330, 235), (300, 290), (280, 320)],
    [(380, 565), (370, 590)],
]
CREVASSES = [  # polyline, width (m)
    ([(55, 405), (78, 470), (66, 560), (80, 592)], 4),
    ([(112, 398), (138, 468), (124, 540), (130, 596)], 9),
    ([(176, 415), (198, 495), (188, 580)], 3),
    ([(215, 440), (236, 515), (228, 560)], 6),
    ([(60, 430), (120, 455)], 3),
]
SNOW_BRIDGES = [(72, 520), (130, 505), (192, 455), (230, 480)]
LADDERS = [(125, 560), (182, 535), (72, 440)]
LEADS = [  # thin ice over a refrozen crack
    [(420, 705), (470, 690), (540, 712), (610, 698), (690, 716), (760, 700)],
    [(40, 640), (90, 655), (150, 640), (230, 652)],
]
RIDGES = [
    [(440, 650), (520, 660), (600, 645), (700, 668), (800, 650), (900, 672), (955, 660)],
    [(20, 765), (120, 750), (220, 770), (300, 752)],
    [(640, 760), (720, 745), (800, 762)],
    [(405, 740), (420, 790)],
]
CAVES = [  # (polyline, width): the ice caves at sea-ice level (z 2), under the shelf
    ([(205, 500), (280, 508), (360, 498), (430, 462), (478, 442)], 10),
    ([(482, 446), (515, 520), (548, 575), (565, 603)], 11),
    ([(300, 505), (330, 560), (372, 585)], 7),
]
UTILIDOR = [(235, 345), (330, 378), (452, 408)]
SIGHTLINES = [  # from, to, label
    ((780, 140), (780, 625), "Skiway 480 m"),
    ((585, 165), (490, 405), "Knoll to drill 260 m"),
    ((350, 700), (340, 600), ""),
]

# ------------------------------------------------------------------ helpers
def dist(a, b):
    return math.hypot(a[0] - b[0], a[1] - b[1])

def walk_s(a, b):
    return dist(a, b) * DETOUR / SPRINT

def path_len(pts):
    return sum(dist(pts[i], pts[i + 1]) for i in range(len(pts) - 1))

def tables():
    print("== POI to POI (straight m / walked s at sprint, x1.2) ==")
    keys = ["The Drill", "The Stilts", "Power Plant", "Cat Barn", "Radar Knoll", "The Plane", "The Ship", "Crevasse Field"]
    for a in keys:
        row = []
        for b in keys:
            row.append("-" if a == b else "%d" % round(walk_s(POIS[a][:2], POIS[b][:2])))
        print("| %s | %s |" % (a, " | ".join(row)))
    print("== spawns ==")
    for sid, (name, side, x0, y0, x1, y1) in SPAWNS.items():
        c = ((x0 + x1) / 2, (y0 + y1) / 2)
        near = min((k for k in POIS), key=lambda k: dist(c, POIS[k][:2]))
        ex = ", ".join("%s %d s" % (xid, round(walk_s(c, (e[1], e[2])))) for xid, e in EXTRACTS.items())
        print("| %s %s | %s | drill %d s | %s %d s | %s |" % (sid, name, side, round(walk_s(c, POIS["The Drill"][:2])), near,
              round(walk_s(c, POIS[near][:2])), ex))
    ids = list(SPAWNS)
    md = min((dist(((SPAWNS[a][2] + SPAWNS[a][4]) / 2, (SPAWNS[a][3] + SPAWNS[a][5]) / 2),
                   ((SPAWNS[b][2] + SPAWNS[b][4]) / 2, (SPAWNS[b][3] + SPAWNS[b][5]) / 2)), a, b)
             for i, a in enumerate(ids) for b in ids[i + 1:])
    print("closest spawn pair: %.0f m (%s-%s)" % md)
    print("== train loop: %.0f m ==" % path_len(TRAIN))
    for z, (a, b) in ZIPS.items():
        L = math.dist(a, b)
        print("%s: %.0f m long, drop %.0f m, slope %.1f deg" % (z, L, a[2] - b[2], math.degrees(math.asin((a[2] - b[2]) / L))))
    print("diag %.0f m = %.0f s" % (math.hypot(W_M, H_M), math.hypot(W_M, H_M) / SPRINT))

# ------------------------------------------------------------------ plan.svg
S, OX, OY = 1.55, 50, 96
MAPW, MAPH = W_M * S, H_M * S
CW, CH = 2000, 1410

def P(x, y):
    return (OX + x * S, OY + (H_M - y) * S)

def pts(seq):
    return " ".join("%.1f,%.1f" % P(*p) for p in seq)

def esc(t):
    return t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")

class Svg:
    def __init__(self, w, h):
        self.w, self.h, self.e = w, h, []

    def add(self, s):
        self.e.append(s)

    def text(self, x, y, t, size=16, fill="#1d2433", weight="normal", anchor="start", halo=True, italic=False, rot=0):
        st = ' font-style="italic"' if italic else ""
        tr = ' transform="rotate(%.1f %.1f %.1f)"' % (rot, x, y) if rot else ""
        h = ' stroke="#ffffff" stroke-width="4" stroke-linejoin="round" paint-order="stroke"' if halo else ""
        self.add('<text x="%.1f" y="%.1f" font-size="%s" fill="%s" font-weight="%s" text-anchor="%s"%s%s%s>%s</text>'
                 % (x, y, size, fill, weight, anchor, st, h, tr, esc(t)))

    def save(self, path, defs=""):
        with open(path, "w", encoding="utf-8") as f:
            f.write('<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" '
                    'font-family="Segoe UI, Arial, sans-serif">\n' % (self.w, self.h, self.w, self.h))
            f.write("<defs>%s</defs>\n" % defs)
            f.write("\n".join(self.e))
            f.write("\n</svg>\n")

INK = "#1d2433"
DEFS = """
<pattern id="hatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <rect width="8" height="8" fill="#b9a6e8" fill-opacity="0.55"/><line x1="0" y1="0" x2="0" y2="8" stroke="#6a4fc0" stroke-width="2.4"/></pattern>
<pattern id="rock" width="14" height="14" patternUnits="userSpaceOnUse">
  <rect width="14" height="14" fill="#a89cae"/><path d="M0 14 L7 7 L14 14" fill="none" stroke="#8d8095" stroke-width="1.4"/></pattern>
<pattern id="seaice" width="40" height="40" patternUnits="userSpaceOnUse">
  <rect width="40" height="40" fill="#d6ecf6"/><path d="M5 12 l10 -3 M24 30 l9 2" stroke="#bcdcec" stroke-width="2"/></pattern>
<marker id="arr" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#e2660f"/></marker>
<marker id="arrR" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#c0213a"/></marker>
"""

def plan():
    s = Svg(CW, CH)
    s.add('<rect width="%d" height="%d" fill="#ffffff"/>' % (CW, CH))
    s.text(OX, 40, "RIMEWELL: the ice research station  (proposal, plan v0.1)", 30, INK, "bold", halo=False)
    s.text(OX, 72, "960 x 800 m, x east, y north, metres. Sea ice z 0, the shelf z 12, caves z 2, Brine Hall z -18, "
           "derrick crown z 48. Things below the surface are drawn dashed or hatched.", 17, "#46506a", halo=False)
    # --- ground: shelf (snow), sea ice north of the cliff
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="#f7f3ea" stroke="%s" stroke-width="2"/>'
          % (OX, OY, MAPW, MAPH, INK))
    cliff = [(0, 612), (60, 606), (120, 598), (170, 604), (240, 597), (330, 600), (420, 594), (490, 600), (560, 598),
             (640, 593), (700, 606), (780, 600), (860, 612), (960, 606)]
    s.add('<polygon points="%s" fill="url(#seaice)"/>' % pts([(0, 800)] + cliff + [(960, 800)]))
    s.add('<polyline points="%s" fill="none" stroke="#5b7fa6" stroke-width="5"/>' % pts(cliff))
    s.add('<polyline points="%s" fill="none" stroke="%s" stroke-width="1.5"/>' % (pts(cliff), INK))
    # shade band on the shelf in the cliff's lee (blue snow)
    for (x0, x1) in ((120, 165), (640, 692)):
        s.add('<polygon points="%s" fill="#b7cdf0" stroke="%s" stroke-width="1.2"/>'
              % (pts([(x0, 585), (x1, 585), (x1 + 6, 632), (x0 - 6, 632)]), INK))
    s.text(*P(142, 604), "West Drift", 13, "#2d4f86", "bold", "middle")
    s.text(*P(668, 604), "East Drift", 13, "#2d4f86", "bold", "middle")
    # --- south ridge (rock) and the knoll
    ridge = [(0, 0), (0, 92), (60, 86), (150, 78), (230, 64), (300, 52), (370, 66), (450, 80), (540, 70), (640, 60),
             (700, 54), (800, 58), (880, 70), (960, 84), (960, 0)]
    s.add('<polygon points="%s" fill="url(#rock)" stroke="%s" stroke-width="1.5"/>' % (pts(ridge), INK))
    for (x, y) in ((110, 58), (520, 35), (860, 35)):
        s.text(*P(x, y), "nunatak ridge z 25-44", 13, "#4b3f52", "normal", "middle")
    s.text(*P(300, 12), "saddle z 22", 12, "#4b3f52", "normal", "middle")
    kx, ky = P(585, 135)
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="url(#rock)" stroke="%s" stroke-width="1.5"/>'
          % (kx, ky, 78 * S, 56 * S, INK))
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#eef2fa" stroke="#8d8095" stroke-width="1"/>'
          % (kx, ky, 40 * S, 28 * S))
    # knoll road (switchback, north side)
    s.add('<polyline points="%s" fill="none" stroke="#9a8a78" stroke-width="5" stroke-dasharray="1 0"/>'
          % pts([(585, 205), (620, 186), (560, 172), (600, 160)]))
    # --- blue ice patches and the skiway
    for (x, y, rx, ry) in ((415, 325, 55, 20), (705, 470, 30, 48), (520, 250, 40, 16), (60, 330, 40, 22)):
        cx, cy = P(x, y)
        s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#8fd3ec" fill-opacity="0.8" stroke="#3d93b8" '
              'stroke-width="1.2"/>' % (cx, cy, rx * S, ry * S))
    s.text(*P(415, 322), "blue ice", 12, "#1f6a8a", "normal", "middle")
    s.text(*P(705, 470), "blue ice", 12, "#1f6a8a", "normal", "middle")
    x0, y0 = P(760, 640)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="#ece7dc" stroke="%s" stroke-width="1.2"/>'
          % (x0, y0, 40 * S, 500 * S, INK))
    s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#e8553a" stroke-width="2" stroke-dasharray="10 12"/>'
          % (*P(780, 150), *P(780, 630)))
    s.text(*P(808, 210), "SKIWAY  (groomed, 480 x 40 m)", 14, "#5a4e3c", "bold", "start", rot=-90)
    # --- grid
    for gx in range(100, W_M, 100):
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7a86a0" stroke-opacity="0.22" stroke-width="1"/>'
              % (*P(gx, 0), *P(gx, H_M)))
        s.text(P(gx, 0)[0], P(gx, 0)[1] + 18, "%d" % gx, 12, "#7a86a0", anchor="middle", halo=False)
    for gy in range(100, H_M, 100):
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7a86a0" stroke-opacity="0.22" stroke-width="1"/>'
              % (*P(0, gy), *P(W_M, gy)))
        s.text(OX - 6, P(0, gy)[1] + 4, "%d" % gy, 12, "#7a86a0", anchor="end", halo=False)
    # --- sea ice: ridges and leads
    for r in RIDGES:
        s.add('<polyline points="%s" fill="none" stroke="#7fa9c4" stroke-width="9" stroke-linejoin="round"/>' % pts(r))
        s.add('<polyline points="%s" fill="none" stroke="%s" stroke-width="1" stroke-dasharray="3 5"/>' % (pts(r), INK))
    s.text(*P(860, 690), "pressure ridges 2-4 m", 13, "#38607c", "normal", "middle")
    for l in LEADS:
        s.add('<polyline points="%s" fill="none" stroke="#1fb3d6" stroke-width="8" stroke-opacity="0.55"/>' % pts(l))
        s.add('<polyline points="%s" fill="none" stroke="#0b6f8c" stroke-width="2" stroke-dasharray="7 5"/>' % pts(l))
    s.text(*P(600, 725), "LEAD A: thin ice (breaks)", 13, "#0b6f8c", "bold", "middle")
    s.text(*P(130, 668), "LEAD B: thin ice", 13, "#0b6f8c", "bold", "middle")
    # --- caves (below), utilidor, brine hall
    for (c, w) in CAVES:
        s.add('<polyline points="%s" fill="none" stroke="#7b5bc7" stroke-opacity="0.28" stroke-width="%.1f" '
              'stroke-linejoin="round" stroke-linecap="round"/>' % (pts(c), w * S))
        s.add('<polyline points="%s" fill="none" stroke="#6a4fc0" stroke-width="2" stroke-dasharray="9 6" '
              'stroke-linejoin="round"/>' % pts(c))
    s.add('<polyline points="%s" fill="none" stroke="#6a4fc0" stroke-width="3" stroke-dasharray="3 4"/>' % pts(UTILIDOR))
    s.text(*P(330, 368), "utilidor (tunnel)", 12, "#5a3fb0", "bold", "middle", italic=True, rot=-12)
    s.text(*P(243, 469), "ICE CAVES (z 2, under the shelf)", 13, "#5a3fb0", "bold", "start", italic=True)
    # brine hall hatched
    bx, by = P(445, 455)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="url(#hatch)" stroke="#6a4fc0" stroke-width="2" '
          'stroke-dasharray="6 4"/>' % (bx, by, 72 * S, 52 * S))
    # corkscrew
    cx, cy = P(520, 470)
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="none" stroke="#6a4fc0" stroke-width="2" stroke-dasharray="4 3"/>'
          % (cx, cy, 10 * S))
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="none" stroke="#6a4fc0" stroke-width="2" stroke-dasharray="4 3"/>'
          % (cx, cy, 5 * S))
    s.text(*P(532, 452), "Corkscrew", 12, "#5a3fb0", "bold", italic=True)
    # --- crevasses
    for (c, w) in CREVASSES:
        s.add('<polyline points="%s" fill="none" stroke="#24446e" stroke-width="%.1f" stroke-linejoin="round" '
              'stroke-linecap="round"/>' % (pts(c), max(3.0, w * S)))
        s.add('<polyline points="%s" fill="none" stroke="#7fb4e6" stroke-width="1.2" stroke-linejoin="round"/>' % pts(c))
    for (x, y) in SNOW_BRIDGES:
        px, py = P(x, y)
        s.add('<rect x="%.1f" y="%.1f" width="22" height="9" rx="3" fill="#ffffff" stroke="%s" stroke-width="1.2"/>'
              % (px - 11, py - 4.5, INK))
    for (x, y) in LADDERS:
        px, py = P(x, y)
        s.add('<g stroke="#c07a12" stroke-width="2"><line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f"/>'
              '<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f"/></g>' % (px - 12, py - 3, px + 12, py - 3, px - 12, py + 3,
                                                                       px + 12, py + 3))
    s.text(*P(92, 360), "gaps 3 m jump, 4-6 m jump+jet, 9 m jet", 12, "#24446e", "normal", "middle")
    # --- traverse road and the train
    s.add('<polyline points="%s" fill="none" stroke="#8c7b66" stroke-width="12" stroke-linejoin="round" '
          'stroke-opacity="0.55"/>' % pts(TRAIN))
    s.add('<polyline points="%s" fill="none" stroke="#f7f3ea" stroke-width="4" stroke-linejoin="round"/>' % pts(TRAIN))
    s.add('<polyline points="%s" fill="none" stroke="#e2660f" stroke-width="2.4" stroke-dasharray="14 10" '
          'stroke-linejoin="round" marker-mid="url(#arr)"/>' % pts(TRAIN))
    for (p, label) in TRAIN_STOPS:
        px, py = P(*p)
        s.add('<rect x="%.1f" y="%.1f" width="14" height="14" fill="#e2660f" stroke="%s" stroke-width="1.5"/>'
              % (px - 7, py - 7, INK))
    s.text(*P(470, 248), "TRAVERSE ROAD: the snowcat train's loop (M1)", 14, "#a24a08", "bold", "middle")
    # flags along the road
    for i in range(len(TRAIN) - 1):
        a, b = TRAIN[i], TRAIN[i + 1]
        n = int(dist(a, b) // 40)
        for k in range(1, n + 1):
            t = k / (n + 1)
            x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            px, py = P(x, y)
            s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="#d22f27"/>' % (px, py - 9, px + 7, py - 6,
                                                                                            px, py - 3))
    # --- buildings
    def rect(x0, y0, x1, y1, fill, sw=1.5, rx=0):
        a, b = P(x0, y1)
        s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" rx="%s" fill="%s" stroke="%s" stroke-width="%s"/>'
              % (a, b, (x1 - x0) * S, (y1 - y0) * S, rx, fill, INK, sw))
    # drill pad
    rect(420, 368, 585, 472, "#e9e1d2", 1)
    rect(450, 395, 520, 452, "#f0b43a", 2)           # drill house
    rect(479, 432, 491, 444, "#e8553a", 2)           # derrick base
    s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="2"/>' % (*P(479, 432), *P(491, 444), INK))
    s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="2"/>' % (*P(491, 432), *P(479, 444), INK))
    for (x0, y0, x1, y1) in ((527, 400, 547, 418), (527, 424, 560, 442)):
        rect(x0, y0, x1, y1, "#c98a4b", 1.2, 4)       # brine pits
    rect(440, 386, 575, 390, "#7a7f8c", 1)           # pipe rack
    # stilts: six modules in a ring + tube bridges
    mods = [(318, 528, 342, 538), (348, 548, 372, 556), (382, 548, 406, 556), (412, 528, 436, 538),
            (382, 478, 406, 486), (348, 478, 372, 486)]
    bridges = [((342, 533), (352, 552)), ((372, 552), (382, 552)), ((406, 552), (416, 538)), ((424, 528), (400, 486)),
               ((382, 482), (372, 482)), ((350, 486), (330, 528))]
    for (a, b) in bridges:
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#5f6b80" stroke-width="7" stroke-linecap="round"/>'
              % (*P(*a), *P(*b)))
    for m in mods:
        rect(*m, "#e8553a", 1.6)
    s.text(*P(377, 517), "Undercroft", 12, "#6b4a3a", "normal", "middle", italic=True)
    # power plant + tanks
    rect(225, 320, 268, 342, "#5f8fcf", 1.8)
    for (x, y) in ((182, 300), (182, 330), (182, 360), (208, 300)):
        cx, cy = P(x, y)
        s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="#dcdfe6" stroke="%s" stroke-width="1.6"/>' % (cx, cy, 6 * S, INK))
    a, b = P(168, 375)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="none" stroke="#9a8a78" stroke-width="3" '
          'stroke-dasharray="2 3"/>' % (a, b, 54 * S, 90 * S))
    # cat barn
    rect(575, 300, 645, 350, "#3e8f7a", 1.8)
    # hangar (arch) + fuel bladders
    rect(830, 262, 885, 304, "#8d97a8", 1.8, 10)
    for (x, y) in ((900, 250), (900, 270)):
        cx, cy = P(x, y)
        s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#2e3a4c" stroke="%s"/>' % (cx, cy, 9 * S, 5 * S, INK))
    # skiway tower
    rect(728, 394, 742, 406, "#e8553a", 1.6)
    # plane: fuselage + wings, slewed
    pl = [(806, 492), (868, 538), (872, 532), (812, 486)]
    s.add('<polygon points="%s" fill="#cfd6df" stroke="%s" stroke-width="1.8"/>' % (pts(pl), INK))
    wing = [(822, 540), (852, 504), (858, 509), (829, 545)]
    wing2 = [(840, 516), (862, 486), (868, 491), (846, 521)]
    s.add('<polygon points="%s" fill="#cfd6df" stroke="%s" stroke-width="1.6"/>' % (pts([(814, 552), (866, 482), (873, 488), (821, 558)]), INK))
    s.add('<polygon points="%s" fill="#f08a24" stroke="%s" stroke-width="1.4"/>' % (pts([(862, 528), (874, 545), (879, 541), (870, 524)]), INK))
    # met garden
    rect(312, 202, 348, 230, "#efe7d6", 1.2)
    cx, cy = P(338, 220)
    s.add('<circle cx="%.1f" cy="%.1f" r="5" fill="#e8553a" stroke="%s"/>' % (cx, cy, INK))
    rect(316, 205, 328, 213, "#3e8f7a", 1.2)
    # radome
    cx, cy = P(585, 135)
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="#fbf6ea" stroke="%s" stroke-width="2.2"/>' % (cx, cy, 10 * S, INK))
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="none" stroke="#e8553a" stroke-width="3"/>' % (cx, cy, 7 * S))
    # ship: hull with the bow east, superstructure west
    hull = [(245, 690), (350, 688), (372, 700), (350, 712), (245, 710)]
    s.add('<polygon points="%s" fill="#c8382e" stroke="%s" stroke-width="2"/>' % (pts(hull), INK))
    rect(250, 692, 272, 708, "#f3efe6", 1.6)
    rect(300, 694, 320, 706, "#2e5a88", 1.2)
    # serac
    ser = [(476, 592), (500, 590), (506, 604), (482, 610)]
    s.add('<polygon points="%s" fill="#9ad8ee" stroke="%s" stroke-width="1.8"/>' % (pts(ser), INK))
    # --- hand lines
    for hl in HANDLINES:
        s.add('<polyline points="%s" fill="none" stroke="#d99a12" stroke-width="2.2" stroke-dasharray="2 5"/>' % pts(hl))
        for i in range(len(hl) - 1):
            a, b = hl[i], hl[i + 1]
            n = max(1, int(dist(a, b) // 20))
            for k in range(n + 1):
                t = k / n
                px, py = P(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                s.add('<circle cx="%.1f" cy="%.1f" r="2.6" fill="#ffd34d" stroke="#8a5a00" stroke-width="0.8"/>' % (px, py))
    # --- ziplines
    for z, (a, b) in ZIPS.items():
        pa, pb = P(a[0], a[1]), P(b[0], b[1])
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#12907f" stroke-width="3"/>' % (*pa, *pb))
        for p in (pa, pb):
            s.add('<circle cx="%.1f" cy="%.1f" r="5" fill="#ffffff" stroke="#12907f" stroke-width="2.4"/>' % p)
        mx, my = (pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2
        s.text(mx + 8, my, z, 14, "#0c6d60", "bold")
    # --- sightlines
    for (a, b, label) in SIGHTLINES[:2]:
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#c0213a" stroke-width="1.6" stroke-dasharray="5 5" '
              'marker-start="url(#arrR)" marker-end="url(#arrR)"/>' % (*P(*a), *P(*b)))
    s.text(*P(548, 275), "260 m", 13, "#c0213a", "bold", "middle")
    s.text(*P(752, 560), "480 m", 13, "#c0213a", "bold", "middle", rot=-90)
    # --- zone labels
    def label(x, y, name, tier, sub=None, anchor="middle"):
        px, py = P(x, y)
        s.text(px, py, name, 19, INK, "bold", anchor)
        tw = 30
        bx = px + (len(name) * 5.6 + 8 if anchor == "middle" else len(name) * 11.2 + 8)
        col = {"L4": "#c0213a", "L3": "#e2660f", "L2": "#2f7fbf", "L1": "#6b7a8f"}.get(tier[:2], "#6b7a8f")
        s.add('<rect x="%.1f" y="%.1f" width="%d" height="20" rx="4" fill="%s"/>' % (bx, py - 16, tw + (12 if "-" in tier else 0), col))
        s.text(bx + (tw + (12 if "-" in tier else 0)) / 2, py - 1, tier, 13, "#ffffff", "bold", "middle", halo=False)
        if sub:
            s.text(px, py + 17, sub, 13, "#46506a", "normal", anchor)
    label(470, 482, "THE DRILL", "L4", None)
    label(377, 580, "THE STILTS", "L3", "six modules on stilts, tube bridges")
    label(170, 268, "POWER PLANT", "L2", "fuel farm, BREAKER")
    label(610, 372, "CAT BARN", "L2", "snowcat depot, train stop")
    label(585, 212, "RADAR KNOLL", "L3", "the dome z 32-50, radar console")
    label(330, 190, "MET GARDEN", "L1", "met mast, balloon shed")
    label(858, 320, "HANGAR", "L2")
    label(850, 572, "THE PLANE", "L3", "ski cargo plane, slewed")
    label(308, 735, "THE SHIP", "L3", "icebreaker frozen in, deck z 9")
    label(92, 372, "CREVASSE FIELD", "L1-L2", None)
    label(728, 376, "TOWER", "L1", None)
    s.text(*P(577, 588), "SEA CAVE", 15, "#5a3fb0", "bold", "start")
    s.text(*P(490, 566), "SERAC (M3)", 13, "#1f6a8a", "bold", "middle")
    s.text(*P(480, 770), "SEA ICE  z 0", 20, "#38607c", "bold", "middle", italic=True)
    s.text(*P(250, 610), "ICE CLIFF 12 m", 13, "#2d4f86", "bold", "middle")
    s.text(*P(480, 360), "BRINE HALL below (z -18): boss arena", 13, "#5a3fb0", "bold", "middle", italic=True)
    # --- spawns
    for sid, (name, side, x0, y0, x1, y1) in SPAWNS.items():
        a, b = P(x0, y1)
        col = "#2f6fd6" if side == "Sea" else "#7a3fc0"
        s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="%s" fill-opacity="0.25" stroke="%s" '
              'stroke-width="2"/>' % (a, b, (x1 - x0) * S, (y1 - y0) * S, col, col))
        cx, cy = P((x0 + x1) / 2, (y0 + y1) / 2)
        s.add('<path d="M%.1f %.1f l9 -14 l9 14 z" fill="%s" stroke="%s" stroke-width="1.4"/>' % (cx - 9, cy + 7, col, INK))
    lab = {"S1": (32, 715, "start"), "S2": (550, 760, "middle"), "S3": (915, 748, "middle"), "S4": (90, 122, "middle"),
           "S5": (740, 54, "middle"), "S6": (925, 400, "end")}
    for sid, (x, y, anc) in lab.items():
        px, py = P(x, y)
        s.text(px, py, "%s %s" % (sid, SPAWNS[sid][0]), 14, "#2f6fd6" if SPAWNS[sid][1] == "Sea" else "#7a3fc0", "bold", anc)
    # --- extracts
    xl = {"X1": (322, 40, "start"), "X2": (368, 690, "start"), "X3": (505, 455, "start"), "X4": (608, 118, "start"),
          "X5": (550, 630, "end")}
    for xid, (name, x, y, z, kind, who) in EXTRACTS.items():
        cx, cy = P(x, y)
        s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="#2bb673" fill-opacity="0.25" stroke="#13804c" stroke-width="2.4"/>'
              % (cx, cy, 10 * S))
        s.add('<circle cx="%.1f" cy="%.1f" r="11" fill="#13804c"/>' % (cx, cy))
        s.text(cx, cy + 4.5, xid[1], 13, "#ffffff", "bold", "middle", halo=False)
        lx, ly, anc = xl[xid]
        px, py = P(lx, ly)
        s.text(px, py, "%s %s" % (xid, name), 14, "#0f6b3f", "bold", anc)
        s.text(px, py + 15, kind, 12, "#0f6b3f", "normal", anc)
    # --- boss, robots, AI players, movers
    def hexa(x, y, r, fill, label=None):
        cx, cy = P(x, y)
        ps = " ".join("%.1f,%.1f" % (cx + r * math.cos(math.radians(60 * i + 30)), cy + r * math.sin(math.radians(60 * i + 30)))
                      for i in range(6))
        s.add('<polygon points="%s" fill="%s" stroke="%s" stroke-width="1.6"/>' % (ps, fill, INK))
        if label:
            s.text(cx, cy + 4.5, label, 12, "#ffffff", "bold", "middle", halo=False)
    hexa(462, 430, 15, "#c0213a", "B")
    s.text(*P(410, 455), "BOSS: KELVIN", 14, "#c0213a", "bold", "end")
    s.text(*P(410, 444), "Brine Hall 60 %, drill floor 40 %", 12, "#c0213a", "normal", "end")
    robots = [(700, 250, "D"), (818, 382, "D"), (130, 470, "F"), (450, 748, "F"), (398, 535, "T"), (452, 418, "T"),
              (858, 290, "T"), (845, 530, "W")]
    for (x, y, k) in robots:
        hexa(x, y, 10, "#e2660f", k)
    ai = [(300, 702), (842, 505), (360, 520), (612, 330), (225, 333)]
    for (x, y) in ai:
        cx, cy = P(x, y)
        s.add('<circle cx="%.1f" cy="%.1f" r="7" fill="#ffd34d" stroke="%s" stroke-width="1.6"/>' % (cx + 14, cy - 12, INK))
    # movers: lift, serac, radar dish
    cx, cy = P(485, 438)
    s.add('<rect x="%.1f" y="%.1f" width="12" height="12" fill="#d23c9a" stroke="%s" stroke-width="1.4"/>' % (cx - 22, cy - 26, INK))
    s.text(cx - 26, cy - 30, "M2 lift", 12, "#a12a77", "bold", "end")
    s.text(*P(650, 300), "M1", 14, "#a12a77", "bold", "middle")
    cx, cy = P(585, 135)
    s.add('<path d="M%.1f %.1f a14 14 0 1 1 -14 -14" fill="none" stroke="#d23c9a" stroke-width="2.4" marker-end="url(#arr)"/>'
          % (cx + 14, cy))
    # --- legend
    LX, LY = OX + MAPW + 24, OY
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="#f6f8fb" stroke="#c9d1de"/>' % (LX - 10, LY, CW - LX - 6, MAPH))
    y = LY + 30
    s.text(LX, y, "LEGEND", 20, INK, "bold", halo=False)
    y += 14
    def leg(draw, text, sub=None):
        nonlocal y
        y += 32
        draw(LX + 18, y - 5)
        s.text(LX + 46, y, text, 15, INK, "normal", halo=False)
        if sub:
            y += 17
            s.text(LX + 46, y, sub, 12, "#5d6880", "normal", halo=False)
    leg(lambda x, yy: s.add('<rect x="%.1f" y="%.1f" width="26" height="14" fill="url(#seaice)" stroke="%s"/>' % (x - 13, yy - 7, INK)), "Sea ice (z 0)")
    leg(lambda x, yy: s.add('<rect x="%.1f" y="%.1f" width="26" height="14" fill="#f7f3ea" stroke="%s"/>' % (x - 13, yy - 7, INK)), "Shelf snow (z 11-14)")
    leg(lambda x, yy: s.add('<rect x="%.1f" y="%.1f" width="26" height="14" fill="url(#rock)" stroke="%s"/>' % (x - 13, yy - 7, INK)), "Rock: ridge and knoll")
    leg(lambda x, yy: s.add('<ellipse cx="%.1f" cy="%.1f" rx="13" ry="7" fill="#8fd3ec" stroke="#3d93b8"/>' % (x, yy)), "Blue ice: long slides, poor grip")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#24446e" stroke-width="7"/>' % (x - 13, yy, x + 13, yy)), "Crevasse (drops to the caves)",
        "white: snow bridge, orange: ladder")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#0b6f8c" stroke-width="3" stroke-dasharray="7 5"/>' % (x - 13, yy, x + 13, yy)), "Lead: thin ice, explosions break it")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7fa9c4" stroke-width="8"/>' % (x - 13, yy, x + 13, yy)), "Pressure ridge (cover)")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#6a4fc0" stroke-width="2.4" stroke-dasharray="9 6"/>' % (x - 13, yy, x + 13, yy)), "Ice caves / tunnel (below)",
        "hatched: Brine Hall, z -18")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#e2660f" stroke-width="2.4" stroke-dasharray="8 5"/>' % (x - 13, yy, x + 13, yy)), "Traverse road, flagged; train loop M1",
        "square: train stop")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#d99a12" stroke-width="2.4" stroke-dasharray="2 5"/><circle cx="%.1f" cy="%.1f" r="3" fill="#ffd34d" stroke="#8a5a00"/>' % (x - 13, yy, x + 13, yy, x, yy)), "Hand line with storm lamps")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#12907f" stroke-width="3"/><circle cx="%.1f" cy="%.1f" r="4" fill="#fff" stroke="#12907f" stroke-width="2"/>' % (x - 13, yy, x + 13, yy, x - 13, yy)), "Zipline Z1-Z3")
    leg(lambda x, yy: s.add('<circle cx="%.1f" cy="%.1f" r="10" fill="#13804c"/>' % (x, yy)), "Extract (beam station), r 10 m")
    leg(lambda x, yy: s.add('<path d="M%.1f %.1f l9 -14 l9 14 z" fill="#2f6fd6" stroke="%s"/>' % (x - 9, yy + 7, INK)), "Drop pod zone: Sea side S1-S3")
    leg(lambda x, yy: s.add('<path d="M%.1f %.1f l9 -14 l9 14 z" fill="#7a3fc0" stroke="%s"/>' % (x - 9, yy + 7, INK)), "Drop pod zone: Land side S4-S6")
    leg(lambda x, yy: hexa_abs(x, yy, 11, "#c0213a", "B"), "Boss: Kelvin, with guards")
    leg(lambda x, yy: hexa_abs(x, yy, 9, "#e2660f", ""), "Robots: D dogs, F drones,",
        "T turrets (on full power), W walker")
    leg(lambda x, yy: s.add('<circle cx="%.1f" cy="%.1f" r="7" fill="#ffd34d" stroke="%s"/>' % (x, yy, INK)), "AI scrap robots (scavs)")
    leg(lambda x, yy: s.add('<rect x="%.1f" y="%.1f" width="13" height="13" fill="#d23c9a" stroke="%s"/>' % (x - 6, yy - 6, INK)), "Movers M1-M4 (host tick)")
    leg(lambda x, yy: s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#c0213a" stroke-width="1.6" stroke-dasharray="5 5"/>' % (x - 13, yy, x + 13, yy)), "Long sightline")
    leg(lambda x, yy: s.add('<rect x="%.1f" y="%.1f" width="28" height="18" rx="4" fill="#c0213a"/>' % (x - 14, yy - 9)), "Loot tier badge L1-L4")
    y += 40
    s.text(LX, y, "MOVERS AND SWITCHES", 16, INK, "bold", halo=False)
    for t in ("M1 snowcat train, 5 m/s, ~5 min loop, rideable",
              "M2 man-rider lift in the shaft, 54 s",
              "M3 serac falls once, minute 11-14",
              "M4 radar dish turns in the dome, 20 s",
              "Switches: core pull (drill), breaker",
              "(power plant), radar console (dome),",
              "thin ice (leads), ice curtains (caves)",
              "WHITEOUT: map-wide, every 7-9 min"):
        y += 19
        s.text(LX, y, t, 13, "#3a4660", halo=False)
    nx, ny = CW - 60, LY + 48
    s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="%s"/>' % (nx, ny - 34, nx + 13, ny + 10, nx, ny,
                                                                                    nx - 13, ny + 10, INK))
    s.text(nx, ny + 30, "N", 20, INK, "bold", "middle", halo=False)
    sx, sy = LX + 6, OY + MAPH - 40
    s.text(LX, sy - 30, "SCALE", 16, INK, "bold", halo=False)
    for i in range(4):
        s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="10" fill="%s" stroke="%s"/>'
              % (sx + i * 50 * S, sy, 50 * S, INK if i % 2 == 0 else "#ffffff", INK))
    for i, t in enumerate(("0", "50", "100", "150", "200 m")):
        s.text(sx + i * 50 * S, sy + 28, t, 13, INK, "bold", "middle", halo=False)
    s.save(os.path.join(OUT, "plan.svg"), DEFS)

hexa_svg = None
def hexa_abs(cx, cy, r, fill, label):
    ps = " ".join("%.1f,%.1f" % (cx + r * math.cos(math.radians(60 * i + 30)), cy + r * math.sin(math.radians(60 * i + 30)))
                  for i in range(6))
    _cur.add('<polygon points="%s" fill="%s" stroke="%s" stroke-width="1.4"/>' % (ps, fill, INK))
    if label:
        _cur.text(cx, cy + 4.5, label, 12, "#ffffff", "bold", "middle", halo=False)

# ------------------------------------------------------------------ section.svg
def section():
    CWs, CHs = 2000, 960
    s = Svg(CWs, CHs)
    global _cur
    _cur = s
    sx, sz = 2.15, 7.5           # px per metre: horizontal, vertical (vertical exaggeration ~3.5x)
    X0, Z0 = 80, 525             # screen x of y=0, screen y of z=0
    def Q(y, z):
        return (X0 + y * sx, Z0 - z * sz)
    def poly(seq, fill, stroke=INK, sw=1.5, extra=""):
        s.add('<polygon points="%s" fill="%s" stroke="%s" stroke-width="%s" %s/>'
              % (" ".join("%.1f,%.1f" % Q(*p) for p in seq), fill, stroke, sw, extra))
    def line(seq, stroke, sw=2, dash=None, extra=""):
        d = ' stroke-dasharray="%s"' % dash if dash else ""
        s.add('<polyline points="%s" fill="none" stroke="%s" stroke-width="%s"%s %s/>'
              % (" ".join("%.1f,%.1f" % Q(*p) for p in seq), stroke, sw, d, extra))
    s.add('<rect width="%d" height="%d" fill="#ffffff"/>' % (CWs, CHs))
    s.text(X0, 40, "RIMEWELL: section south to north along x 485 (through the drill)", 28, INK, "bold", halo=False)
    s.text(X0, 70, "Horizontal 2.15 px/m, vertical 7.5 px/m (vertical exaggeration 3.5x). Things off the cut line are "
           "drawn lighter and marked 'projected'.", 16, "#46506a", halo=False)
    # sky band
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="#dff1fb"/>' % (X0, Q(0, 56)[1], 800 * sx, 56 * sz))
    # ocean
    poly([(370, -40), (800, -40), (800, -2), (600, -2), (600, -24), (400, -24)], "#1f4f8a", "#1f4f8a", 0)
    # bedrock (south), rising to the ridge
    rock = [(0, 44), (25, 40), (50, 28), (70, 20), (90, 14), (110, -4), (180, -14), (250, -26), (330, -36), (370, -40),
            (0, -40)]
    poly(rock, "#a89cae", INK, 1.5)
    # ice shelf body
    shelf = [(90, 14), (110, 12.5), (300, 12), (370, 12), (420, 12.5), (585, 12), (600, 12), (600, -24), (400, -24),
             (370, -40), (330, -36), (250, -26), (180, -14), (110, -4)]
    poly(shelf, "#cfe7f5", INK, 1.5)
    # snow surface highlight
    line([(90, 14), (110, 12.5), (300, 12), (370, 12), (420, 12.5), (585, 12), (600, 12)], "#ffffff", 5)
    line([(90, 14), (110, 12.5), (300, 12), (370, 12), (420, 12.5), (585, 12), (600, 12)], INK, 1.2)
    # sea ice
    poly([(600, 0), (800, 0), (800, -2), (600, -2)], "#d6ecf6", INK, 1.2)
    # cliff label
    s.text(*Q(604, 14), "ice cliff 12 m", 14, "#2d4f86", "bold")
    # ---- caves (z 2 floor, ceiling 8-9) north branch along the cut
    poly([(440, 2), (600, 0), (600, 7), (560, 8.5), (500, 9), (440, 8)], "#7b5bc7", INK, 1.5, 'fill-opacity="0.35"')
    s.text(*Q(520, 4.3), "ICE CAVES: floor z 2, roof z 8-9", 15, "#3c2a86", "bold", "middle")
    s.text(*Q(604, 3.0), "sea cave mouth: X5", 13, "#0f6b3f", "bold")
    # west branch (crossing the cut) as an opening
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="16" ry="22" fill="#7b5bc7" fill-opacity="0.5" stroke="%s"/>' % (*Q(430, 5), INK))
    s.text(*Q(424, -1.5), "west branch to the crevasses", 12, "#3c2a86", "normal", "end")
    # utilidor (projected)
    poly([(330, 5), (408, 5), (408, 8), (330, 8)], "#9aa3b5", INK, 1, 'fill-opacity="0.6" stroke-dasharray="4 3"')
    s.text(*Q(369, 9.6), "utilidor (projected) z 5-8", 12, "#3a4660", "normal", "middle")
    # ---- shaft and brine hall
    poly([(436, 16), (446, 16), (446, -18), (436, -18)], "#2a3550", INK, 1.2)
    poly([(400, -18), (470, -18), (470, -8), (455, -6), (420, -6), (400, -9)], "#7b5bc7", INK, 1.5, 'fill-opacity="0.45"')
    poly([(425, -18), (447, -18), (447, -24), (425, -24)], "#1f4f8a", INK, 1.2)
    s.text(*Q(397, -12.5), "BRINE HALL z -18 (boss arena)", 15, "#3c2a86", "bold", "end")
    s.add('<circle cx="%.1f" cy="%.1f" r="9" fill="#c0213a" stroke="%s"/>' % (*Q(410, -15.5), INK))
    s.text(*Q(410, -15.5 - 0.5), "B", 11, "#ffffff", "bold", "middle", halo=False)
    s.text(*Q(452, -31), "the well: open ocean below, a fall here kills", 13, "#ffffff", "bold", "start", halo=False)
    # lift cage
    for zc in (4,):
        poly([(437.5, zc), (444.5, zc), (444.5, zc + 3), (437.5, zc + 3)], "#d23c9a", INK, 1.2)
    s.text(*Q(432, -5), "M2 man-rider lift: z 16 to -18, 54 s cycle", 13, "#a12a77", "bold", "end")
    # corkscrew ramp (zigzag)
    zz = [(474, 2), (492, -2), (474, -6), (492, -10), (474, -14), (470, -18)]
    line(zz, "#6a4fc0", 3, "6 4")
    s.text(*Q(496, -9), "Corkscrew ramp (projected)", 12, "#3c2a86", "normal")
    # ---- drill house and derrick
    poly([(420, 12), (472, 12), (472, 16), (420, 16)], "#9a8a78", INK, 1.2)   # raised pad
    poly([(395, 16), (452, 16), (452, 24), (395, 24)], "#f0b43a", INK, 1.6)   # drill house
    der = [(434, 16), (448, 16), (444, 48), (438, 48)]
    poly(der, "#e8553a", INK, 1.6, 'fill-opacity="0.85"')
    for zc in range(20, 48, 4):
        line([(435 + (zc - 16) * 0.1, zc), (447 - (zc - 16) * 0.1, zc + 4)], INK, 1)
    line([(431, 34), (451, 34)], INK, 3)
    s.text(*Q(452, 34.5), "monkey board z 34 (Z2 start)", 13, INK, "bold")
    s.text(*Q(452, 48.5), "crown z 48: the beam uplink of X3", 13, "#0f6b3f", "bold")
    s.text(*Q(392, 19), "drill house: floor z 16, roof z 24", 13, INK, "bold", "end")
    # steam
    for i, y in enumerate((455, 462, 470)):
        s.add('<circle cx="%.1f" cy="%.1f" r="%d" fill="#ffffff" stroke="#9fb4c8" stroke-width="1.2"/>' % (*Q(y, 15 + i * 2.2), 12 + i * 4))
    s.text(*Q(476, 27), "brine pit steam (vents block sight)", 12, "#5b6b80", "normal")
    # ---- stilts (projected)
    for (y0, y1) in ((478, 486), (548, 556)):
        for yy in (y0 + 1, y1 - 1):
            line([(yy, 12), (yy, 15.5)], "#5d6880", 2)
        poly([(y0, 15.5), (y1, 15.5), (y1, 19), (y0, 19)], "#e8553a", INK, 1.2, 'fill-opacity="0.55"')
    line([(486, 17), (548, 17)], "#5f6b80", 6, None, 'stroke-opacity="0.6"')
    s.text(*Q(517, 21), "THE STILTS (projected): floors z 15.5, roofs z 19", 13, INK, "bold", "middle")
    # ---- radar knoll + dome (projected from x 585)
    knoll = [(70, 13), (95, 20), (115, 30), (135, 32), (155, 30), (180, 20), (200, 13)]
    poly(knoll + [(200, 12), (70, 12)], "#a89cae", "#6b5f73", 1.2, 'fill-opacity="0.55"')
    s.add('<path d="M%.1f %.1f A%.1f %.1f 0 0 1 %.1f %.1f Z" fill="#fbf6ea" fill-opacity="0.8" stroke="%s" stroke-width="1.4"/>'
          % (*Q(126, 32), 9 * sx, 16 * sz, *Q(144, 32), INK))
    s.text(*Q(135, 51), "RADAR DOME (projected from x 585)", 13, INK, "bold", "middle")
    s.text(*Q(135, 49), "floor z 32, top z 48  X4", 12, "#0f6b3f", "bold", "middle")
    # ridge label
    s.text(*Q(8, 47), "nunatak ridge z 44", 13, "#4b3f52", "bold")
    # met mast (projected)
    line([(215, 12), (215, 42)], "#5d6880", 2.5)
    s.text(*Q(218, 40), "met mast 30 m (projected)", 12, "#3a4660")
    # traverse road markers
    for y in (232, 582):
        s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="#d22f27"/>' % (*Q(y, 15.5), *Q(y + 4, 15), *Q(y, 14.5)))
        line([(y, 12), (y, 15.5)], INK, 1.2)
    s.text(*Q(232, 17), "traverse road", 12, "#a24a08", "bold", "middle")
    s.text(*Q(582, 17), "traverse road", 12, "#a24a08", "bold", "middle")
    # ---- the ship (projected), sea ice, serac
    hull = [(688, -4), (712, -4), (714, 9), (686, 9)]
    poly(hull, "#c8382e", INK, 1.6, 'fill-opacity="0.85"')
    poly([(690, 9), (708, 9), (708, 22), (690, 22)], "#f3efe6", INK, 1.2, 'fill-opacity="0.85"')
    line([(700, 22), (700, 30)], INK, 2.4)
    s.text(*Q(700, 31.5), "THE SHIP (projected): deck z 9, bridge z 19, mast z 30", 13, INK, "bold", "middle")
    s.text(*Q(715, 11), "X2 foremast", 12, "#0f6b3f", "bold")
    # zipline Z3 cliff top -> deck
    line([(596, 20), (694, 10)], "#12907f", 2.6)
    s.text(*Q(640, 18.5), "Z3", 13, "#0c6d60", "bold")
    # pressure ridge bumps
    for y in (668, 760):
        poly([(y - 5, 0), (y, 3.5), (y + 5, 0)], "#a9cde0", INK, 1)
    s.text(*Q(760, 5), "pressure ridge", 12, "#38607c", "normal", "middle")
    s.text(*Q(735, -1.2), "sea ice 2 m on the ocean", 12, "#38607c", "normal", "middle")
    # thin lead
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="4" fill="#1fb3d6"/>' % (Q(698, 0)[0], Q(698, 0)[1] - 2, 5 * sx))
    # ---- axes
    for z in range(-40, 61, 10):
        yy = Q(0, z)[1]
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7a86a0" stroke-opacity="0.18"/>' % (X0, yy, X0 + 800 * sx, yy))
        s.text(X0 - 8, yy + 4, "z %d" % z, 12, "#7a86a0", anchor="end", halo=False)
    for y in range(0, 801, 100):
        xx = Q(y, 0)[0]
        s.text(xx, Q(0, -40)[1] + 20, "y %d" % y, 12, "#7a86a0", anchor="middle", halo=False)
    s.text(X0, Q(0, -40)[1] + 46, "SOUTH (ridge)", 15, INK, "bold", halo=False)
    s.text(X0 + 800 * sx, Q(0, -40)[1] + 46, "NORTH (sea ice)", 15, INK, "bold", "end", halo=False)
    # layer key
    ky = Q(0, -40)[1] + 84
    keys = [("#dff1fb", "sky"), ("#cfe7f5", "shelf ice"), ("#a89cae", "bedrock / ridge"), ("#7b5bc7", "caves and halls"),
            ("#1f4f8a", "ocean under the ice"), ("#e8553a", "station structures")]
    kx = X0
    for col, t in keys:
        s.add('<rect x="%.1f" y="%.1f" width="24" height="16" fill="%s" stroke="%s"/>' % (kx, ky - 13, col, INK))
        s.text(kx + 32, ky, t, 14, INK, halo=False)
        kx += 290
    s.save(os.path.join(OUT, "section.svg"), DEFS)

_cur = None
if __name__ == "__main__":
    tables()
    import builtins
    _plan_svg = None
    # plan() uses hexa_abs through _cur: point it at the plan's Svg
    def run_plan():
        global _cur
        orig = Svg.__init__
        def init(self, w, h):
            orig(self, w, h)
            global _cur
            _cur = self
        Svg.__init__ = init
        plan()
        Svg.__init__ = orig
    run_plan()
    section()
    print("wrote plan.svg, section.svg")
