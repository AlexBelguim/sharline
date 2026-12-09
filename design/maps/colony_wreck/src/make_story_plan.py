"""Draws story_plan.svg (HULLFALL's story layout, DIRECTION_LOG 66-69), renders story_plan.png with headless
Chrome and builds story_before_after.png (today's top-down capture beside the plan) with PIL.

The wreck's numbers come from layout.py (unchanged). Everything the story pass adds is in this file: the forest's
stands, the roads, the claim line, the utilities, the small points of interest, the nests and their cones.

    python make_story_plan.py          # writes the three pictures and prints the spacing check
"""
import math
import os
import subprocess

from layout import D, EXTRACTS, H, HULLS, LANTERN, N, RIVER, SCAR_W, SPAWNS, W, q

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.abspath(os.path.join(HERE, ".."))
ROOT = os.path.abspath(os.path.join(OUT, "..", "..", ".."))
CHROME = r"C:/Program Files/Google/Chrome/Application/chrome.exe"
TOP = os.path.join(ROOT, "art", "mocks", "maps", "hullfall", "capture", "top.png")

PX, OX, OY = 1.5, 50.0, 96.0
CW, CH = 2380, 1340
MAPW, MAPH = W * PX, H * PX
LX = OX + MAPW + 24            # legend's left edge

INK = "#1d1f29"

# ------------------------------------------------------------------ the story layout's own numbers (design m)
CRATER_R, RING_IN, RING_OUT = 35.0, 45.0, 95.0
CAMP, LOOKOUT, MAST, PINEWATCH, SAWMILL = (540, 600), (430, 735), (700, 762), (905, 430), (485, 135)
LIFEBOAT, RANGER, LANDING, DISH, ROPEHEAD = (742, 196), (118, 520), (58, 198), (976, 118), (652, 702)

# the forest's stands: polygons over the old stand that covers everything else
BURN = [q(262, -34), (628, 560), (640, 610), (668, 650), (780, 684), (892, 692), (922, 626), (878, 524),
        q(60, 46), q(110, 62), q(200, 72), q(268, 52), q(268, 30), q(110, 30), q(40, 26), q(0, 10), q(40, -26),
        q(110, -30)]
ROWS = {  # id: (polygon, row bearing in design degrees, name)
    "N1": ([(432, 562), (538, 596), (562, 502), q(450, -50), q(556, -48), (332, 400), (304, 470), (292, 556),
            (330, 588)], math.degrees(math.atan2(D[1], D[0])), "BLOCK 4 (rows)"),
    "W3": ([(110, 60), (300, 40), (330, 120), (285, 160), (112, 186)], 168.0, "BLOCK 8 (rows)"),
    "S3": ([(700, 40), (880, 40), (900, 120), (850, 232), (770, 176), (690, 120)], 90.0, "BLOCK 11 (rows)"),
}
THICKETS = {  # id: (polygon, name)
    "T1": ([(520, 318), (445, 277), (390, 238), (400, 185), (450, 176), (540, 192), (548, 262)], "MILL THICKET"),
    "T2": ([(188, 600), (214, 600), (240, 470), (252, 420), (216, 420), (200, 470)], "RIM BELT"),
    "T5": ([(850, 250), (930, 236), (955, 300), (900, 350), (840, 320)], "BLOCK 10 (thicket)"),
    "T6": ([(480, 700), (628, 690), (640, 742), (500, 760)], "THE OLD BURN (thicket)"),
}
CUTS = {  # open on purpose
    "C1": ([(115, 192), (285, 166), (302, 226), (276, 290), (120, 284)], "WEST CUT (block 7)"),
    "C2": ([(905, 60), (998, 60), (998, 186), (930, 190), (900, 130)], "DISH BLOCK"),
}

ROADS_USED = {  # ploughed by the claim's trucks and the crawler
    "HAUL ROAD": [(1000, 470), (905, 430), (830, 330), (745, 232), (605, 160), (485, 128), (412, 108), (330, 138),
                  (180, 170), (58, 198)],
    "FIRE ROAD": [(905, 430), (884, 520), (930, 625), (898, 700), (780, 692), (650, 652), (548, 606)],
    "RECOVERY TRACK": [(548, 600), (600, 540), q(260, -36)],
    "MAST SPUR": [(700, 668), (716, 716), (700, 754)],
    "TAIL SPUR": [(926, 632), q(-22, -14), q(20, -18)],
    "CRATER CUT": [(700, 215), (660, 232), (626, 258), (616, 286)],
}
ROADS_OLD = {  # the district's, eleven winters unused
    "RANGER'S TRAIL": [(548, 606), (420, 572), (300, 600), (248, 610)],
    "WEST BANK TRACK": [(242, 610), (150, 560), (118, 520), (90, 380), (70, 260), (58, 198)],
    "LOOKOUT TRACK": [(500, 596), (470, 650), (446, 690), (432, 726)],
    "DISH SPUR": [(800, 296), (870, 205), (940, 150), (976, 118)],
    "MILL RIDE": [(488, 178), (481, 300), q(500, 36)],
    "CREST PATH": [(432, 736), (500, 764), (600, 770), (700, 762)],
    "SKID TRAILS": [(190, 240), (150, 215), (58, 198)],
    "RIM PATH": [(242, 612), (214, 676), (192, 733)],
}
SKID2 = [(250, 262), (190, 240)]

POWER = [(1000, 478), (905, 440), (836, 338), (752, 240), (610, 168), (500, 150)]
POWER_DOWN = [(752, 240), (700, 214)]          # the three poles the Lifeboat took down
PHONE = [(905, 440), (888, 520), (934, 624), (902, 704), (780, 696), (650, 656), (548, 610), (500, 600),
         (470, 652), (446, 692), (432, 728)]
PHONE_W = [(548, 610), (420, 576), (300, 604), (248, 614), (150, 564), (118, 524)]
CLAIM_CABLE = [q(60, 20), q(110, 36), q(250, 34), q(380, 30), q(430, 24)]
CLAIM_CABLE2 = [q(430, 24), q(410, 70), q(398, 100)]
DEADMAN = (425, 458)

ZIPS = [("Z1", LOOKOUT, (532, 612), "watch line"), ("Z2", q(521, -14), (262, 392), "first-camp ropeway"),
        ("Z3", q(70, -20), (902, 512), "cell ropeway"), ("Z4", ROPEHEAD, q(300, -8), "mast ropeway")]

GATES = {"NORTH GATE": q(262, -76), "TAIL GATE": q(-24, -12), "CUT GATE": (618, 262)}


def claim_line():
    """The claim line: 75 m either side of the scar's axis, round the first touch, out round the crater."""
    c, r = LANTERN, 60.0
    pts = [q(s, -76) for s in range(-26, 616, 20)] + [q(616, -76), q(628, -40)]
    south = [q(628, 40)] + [q(s, 76) for s in range(616, -27, -20)]
    out = []
    for p in south:
        if math.dist(p, c) < r + 6 or (q(330, 76)[0] > p[0] > q(455, 76)[0]):
            continue
        out.append(p)
    bulge = [(c[0] + r * math.cos(math.radians(a)), c[1] + r * math.sin(math.radians(a))) for a in range(184, -62, -12)]
    k = next(i for i, p in enumerate(out) if p[0] > q(330, 76)[0] - 1)
    south = out[:k] + bulge + out[k:]
    cap = [q(-40, 50), q(-58, 0), q(-40, -50)]
    return pts + south + cap


CLAIM = claim_line()

# nests: id, name, eye, bearing (design deg, 0 = east, counter-clockwise), half angle, range m, z
NESTS = [
    ("N1", "Fire Lookout cab", LOOKOUT, -52.0, 10.0, 320.0, 40),
    ("N2", "Ropeway Head", ROPEHEAD, -99.0, 6.0, 232.0, 22),
    ("N3", "Tail roof hatch", q(67, 0), 214.0, 13.0, 212.0, 28),
    ("N4", "Bow bridge", q(636, 0), 214.0, 27.0, 214.0, 14),
    ("N5", "Deer Stand", (572, 222), 68.0, 21.0, 112.0, 5),
]
LANES = [  # deliberate long lanes: (a, b, label offset px)
    ((488, 180), (482, 298), (20, 30)), ((326, 140), (184, 170), (0, 20)), ((656, 656), (776, 692), (10, 18)),
]

# small points of interest: (n, name, point, tier)
SMALL = [
    (1, "The Shear", (905, 668), "L1"), (2, "Ropeway foot", (902, 512), "L1"), (3, "Bogged log truck", (760, 690), "L1"),
    (4, "The Hot Spot", (735, 628), "L1"), (5, "Pod in the pines", (660, 690), "L1"),
    (6, "Tarp camp", (285, 598), "L1"), (7, "The drive fin", (300, 470), "L1"), (8, "Bee yard", (335, 700), "L1"),
    (9, "Ranger's truck", (88, 400), "L1"), (10, "The feller", (190, 240), "L1"), (11, "Far anchor", (262, 392), "L1"),
    (12, "Spilled load", (372, 126), "L1"), (13, "Sunk pod", (352, 212), "L2"), (14, "Deer stand", (572, 222), "L1"),
    (15, "Bogged bowser", (640, 246), "L1"), (16, "The Spill", (682, 392), "L2"), (17, "Survey van", (800, 405), "L1"),
    (18, "East gate", (978, 470), "L1"), (19, "Planters' trailer", (862, 170), "L1"), (20, "The deadman", DEADMAN, "L1"), (21, "Gauging hut", (190, 735), "L1"),
]
MAJOR = [  # name, point, tier, label offset (dx, dy px), anchor
    ("THE TAIL", q(67, 0), "L3", (34, -46), "start"), ("EMBER FIELD", q(177, 0), "L2", (6, -62), "start"),
    ("HOLD AFT", q(292, 0), "L3", (38, 40), "start"), ("HOLD FORE", q(391, 2), "L3-L4", (-40, -56), "end"),
    ("THE FURROW", q(495, 0), "L2", (-52, -58), "end"), ("THE BOW", q(605, 0), "L3-L4", (-64, -40), "end"),
    ("THE LISTENER", LANTERN, "L4", (62, 30), "start"), ("RECOVERY CAMP", CAMP, "L2-L3", (-20, -62), "middle"),
    ("FIRE LOOKOUT", LOOKOUT, "L1-L2", (-40, -30), "end"), ("RIDGE MAST", MAST, "L1", (40, -18), "start"),
    ("PINEWATCH", PINEWATCH, "L2", (-40, 84), "end"), ("SAWMILL", SAWMILL, "L2", (30, 56), "start"),
    ("THE LIFEBOAT", LIFEBOAT, "L3", (26, 34), "start"), ("RANGER POST", RANGER, "L1-L2", (-10, -44), "middle"),
    ("FIRST CAMP", LANDING, "L1-L2", (10, 62), "start"), ("FREIGHT PAD", DISH, "L1", (-34, 40), "end"),
]
UNLINKED = [(896, 440), (500, 146), (124, 528), (748, 206), (285, 592)]
EXTRACT_NOTE = {"E1": "First Camp mast (always, east spawns)", "E2": "Ridge Mast (a fuel cell)",
                "E3": "the Listener (woken)", "E4": "Bow crew pad (no pack, dies 20:00)",
                "E5": "Freight Pad dish (always, west spawns)", "E6": "Lifeboat (PRY JAW)"}
ROUTES = [  # main routes from the spawns
    [(8, 650), (150, 620), (242, 610), (300, 600), (420, 572), (500, 520), q(470, -34)],
    [(8, 380), (88, 380), (70, 260), (120, 186), (330, 138), (412, 108), (486, 176), (481, 300)],
    [(300, 8), (350, 100), (412, 108)],
    [(900, 792), (905, 700), (924, 640), q(20, -18)],
    [(992, 300), (905, 420), (800, 405), (682, 392), (650, 350)],
    [(810, 8), (780, 140), (742, 196), (700, 215), (626, 258)],
]


# ------------------------------------------------------------------ svg helpers
def X(x):
    return OX + x * PX


def Y(y):
    return OY + (H - y) * PX


def P(p):
    return f"{X(p[0]):.1f},{Y(p[1]):.1f}"


def attrs(kw):
    return " ".join(f'{k.replace("_", "-")}="{v}"' for k, v in kw.items())


def poly(pts, **kw):
    return f'<polygon points="{" ".join(P(p) for p in pts)}" {attrs(kw)}/>'


def line(pts, **kw):
    return f'<polyline points="{" ".join(P(p) for p in pts)}" fill="none" {attrs(kw)}/>'


def text(x, y, s, size=13, weight="normal", fill=INK, anchor="middle", halo=True, italic=False, rot=0):
    st_ = "paint-order:stroke;stroke:#ffffff;stroke-width:3.5px;stroke-linejoin:round;" if halo else ""
    it = ' font-style="italic"' if italic else ""
    tr = f' transform="rotate({rot} {x:.1f} {y:.1f})"' if rot else ""
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
            f'text-anchor="{anchor}" style="{st_}"{it}{tr}>{s}</text>')


def mtext(p, s, dx=0, dy=0, **kw):
    return text(X(p[0]) + dx, Y(p[1]) + dy, s, **kw)


def badge(x, y, tier):
    col = {"L1": "#6b7386", "L2": "#2d7fc1", "L3": "#e0701a", "L4": "#c2203a"}[tier.split("-")[-1]]
    w = 9 + 7.2 * len(tier)
    return (f'<rect x="{x:.1f}" y="{y - 11:.1f}" width="{w:.1f}" height="15" rx="3" fill="{col}"/>'
            + text(x + w / 2, y + 0.5, tier, 10.5, "bold", "#ffffff", halo=False))


def width_at(s):
    for (s0, w0), (s1, w1) in zip(SCAR_W, SCAR_W[1:]):
        if s0 <= s <= s1:
            return w0 + (w1 - w0) * (s - s0) / max(1e-6, s1 - s0)
    return SCAR_W[-1][1]


def scar_poly(extra=0.0):
    left, right = [], []
    for s in range(0, 646, 5):
        w = width_at(s) + extra
        left.append(q(s, -w))
        right.append(q(s, w))
    return left + right[::-1]


def offset_line(pts, d):
    out = []
    for i, p in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(len(pts) - 1, i + 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        l = math.hypot(dx, dy)
        out.append((p[0] - dy / l * d, p[1] + dx / l * d))
    return out


def wedge(c, bearing, half, rng, n=14):
    pts = [c]
    for i in range(n + 1):
        a = math.radians(bearing - half + 2 * half * i / n)
        pts.append((c[0] + rng * math.cos(a), c[1] + rng * math.sin(a)))
    return pts


def blob(c, r, n=14, wob=0.16, seed=1):
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n
        rr = r * (1 + wob * math.sin(3 * a + seed) + 0.5 * wob * math.cos(5 * a + seed))
        pts.append((c[0] + rr * math.cos(a), c[1] + rr * math.sin(a)))
    return pts


def centroid(pts):
    return (sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts))


def plen(pts):
    return sum(math.dist(a, b) for a, b in zip(pts, pts[1:]))


SVGROT = math.degrees(math.atan2(-D[1], D[0]))      # the scar's axis on the page (y down)


def build_svg():
    s = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{CW}" height="{CH}" viewBox="0 0 {CW} {CH}" '
         f'font-family="Segoe UI, Arial, sans-serif">']
    rowpat = "".join(
        f'<pattern id="rows{k}" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate({-b:.1f})">'
        f'<rect width="9" height="9" fill="#5f9f62"/><line x1="0" y1="4.5" x2="9" y2="4.5" stroke="#3f7a4b" '
        f'stroke-width="3.2" stroke-dasharray="3.4 1.1"/></pattern>' for k, (_, b, _) in ROWS.items())
    s.append(f"""<defs>
<pattern id="old" width="26" height="26" patternUnits="userSpaceOnUse">
  <rect width="26" height="26" fill="#6aa56a"/><circle cx="6" cy="7" r="4.6" fill="#5a9760"/>
  <circle cx="19" cy="18" r="5.0" fill="#5a9760"/><circle cx="18" cy="5" r="2.4" fill="#4c8754"/>
  <circle cx="7" cy="20" r="2.6" fill="#4c8754"/></pattern>
<pattern id="thick" width="8" height="8" patternUnits="userSpaceOnUse">
  <rect width="8" height="8" fill="#2f6a44"/><circle cx="2" cy="2" r="1.7" fill="#3f8052"/>
  <circle cx="6" cy="6" r="1.7" fill="#3f8052"/></pattern>
<pattern id="burnt" width="18" height="18" patternUnits="userSpaceOnUse">
  <rect width="18" height="18" fill="#c9c0b4"/><circle cx="4" cy="5" r="1.6" fill="#6e625b"/>
  <circle cx="13" cy="12" r="1.6" fill="#6e625b"/><line x1="9" y1="2" x2="12" y2="7" stroke="#8a7d74" stroke-width="1.1"/></pattern>
<pattern id="cut" width="16" height="16" patternUnits="userSpaceOnUse">
  <rect width="16" height="16" fill="#c4d79a"/><circle cx="4" cy="5" r="1.5" fill="#9a8460"/>
  <circle cx="12" cy="12" r="1.5" fill="#9a8460"/></pattern>
<pattern id="open" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(35)">
  <line x1="0" y1="0" x2="0" y2="12" stroke="#5c7fb0" stroke-width="1.1" opacity="0.6"/></pattern>
<pattern id="glass" width="14" height="14" patternUnits="userSpaceOnUse">
  <rect width="14" height="14" fill="#a6ddd5"/><path d="M0 7 L6 4 L14 9 M6 4 L8 0" stroke="#6bb8b0" stroke-width="1" fill="none"/></pattern>
{rowpat}
<marker id="arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#b3202e"/></marker>
<marker id="arg" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">
  <path d="M0 0 L10 5 L0 10 z" fill="#1f7a3c"/></marker>
<clipPath id="mapclip"><rect x="{OX}" y="{OY}" width="{MAPW}" height="{MAPH}"/></clipPath>
</defs>""")
    s.append(f'<rect width="{CW}" height="{CH}" fill="#f6f4ee"/>')
    s.append(text(OX, 40, "HULLFALL: the story layout (proposal for approval, DIRECTION_LOG 66-69)", 28, "bold",
                  anchor="start", halo=False))
    s.append(text(OX, 70, "1000 x 800 m, x east, y north, metres, to scale. The wreck, the scar, the gorge and the "
                  "crater stay where they are built; the forest, the roads, the perimeter, the cover and the views "
                  "change. Wind from the west.", 15.5, anchor="start", halo=False, fill="#444"))
    s.append('<g clip-path="url(#mapclip)">')
    s.append(f'<rect x="{OX}" y="{OY}" width="{MAPW}" height="{MAPH}" fill="url(#old)"/>')

    # the ridge: banded
    for off, col in [(0, "#86b377"), (30, "#9cc487"), (60, "#b1d298")]:
        pts = [(280, 800)]
        for x in range(280, 1001, 40):
            y = 690 + off + 14 * math.sin(x / 70.0) + (0 if x > 340 else (340 - x) * 0.9)
            pts.append((x, min(800, y)))
        pts.append((1000, 800))
        s.append(poly(pts, fill=col, opacity="0.38"))

    # stands
    s.append(poly(BURN, fill="url(#burnt)", stroke="#8a7d74", stroke_width="1.2"))
    for k, (pts, _b, _n) in ROWS.items():
        s.append(poly(pts, fill=f"url(#rows{k})", stroke="#3f7a4b", stroke_width="1"))
    for pts, _n in THICKETS.values():
        s.append(poly(pts, fill="url(#thick)", stroke="#2b1d12", stroke_width="2.6", stroke_linejoin="round"))
    for pts, _n in CUTS.values():
        s.append(poly(pts, fill="url(#cut)", stroke="#8c9a62", stroke_width="1"))
        s.append(poly(pts, fill="url(#open)"))
    # the Screen: the unburnt old stand between the camp and the holds
    scr = [(566, 600), (628, 566), (632, 528), q(330, -40), (566, 506)]
    s.append(poly(scr, fill="#2f6a44", fill_opacity="0.45", stroke="#2b1d12", stroke_width="2.6", stroke_linejoin="round"))

    # clearings of the places
    for c, r in [(CAMP, 50), (PINEWATCH, 60), (SAWMILL, 50), (RANGER, 28), (LANDING, 38), (LIFEBOAT, 16),
                 (LOOKOUT, 20), (MAST, 20), (ROPEHEAD, 10)]:
        s.append(poly(blob(c, r, seed=c[0] % 7), fill="#b9d992", stroke="#7aa868", stroke_width="1"))

    # the blowdown ring round the crater: trunks lying away from it
    c = LANTERN
    s.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{RING_OUT * PX:.1f}" fill="#b9d992" stroke="#7aa868"/>')
    for i in range(46):
        a = 2 * math.pi * i / 46 + 0.07 * math.sin(i * 2.3)
        r0 = RING_IN + 6 + 38 * ((i * 37) % 11) / 11.0
        r1 = r0 + 11 + (i % 3) * 2
        if r1 > RING_OUT - 2:
            r0, r1 = RING_OUT - 16, RING_OUT - 3
        a0 = (c[0] + r0 * math.cos(a), c[1] + r0 * math.sin(a))
        a1 = (c[0] + r1 * math.cos(a), c[1] + r1 * math.sin(a))
        s.append(line([a0, a1], stroke="#7a5a38", stroke_width="2.6", stroke_linecap="round"))
        s.append(f'<circle cx="{X(a0[0]):.1f}" cy="{Y(a0[1]):.1f}" r="2.3" fill="#4a3826"/>')

    # the gorge and the river
    rim = offset_line(RIVER, 17) + offset_line(RIVER, -17)[::-1]
    s.append(poly(rim, fill="#a39a90", stroke="#6f675e", stroke_width="1"))
    s.append(line(RIVER, stroke="#2ca8b6", stroke_width=10 * PX * 0.9, stroke_linejoin="round"))
    s.append(line(RIVER, stroke="#bfeee8", stroke_width="1.6", stroke_dasharray="9 8"))

    # the scar, its berms and the three dozer cuts
    s.append(poly(scar_poly(9), fill="#b98a55", stroke="#8a6238", stroke_width="1"))
    s.append(poly(scar_poly(0), fill="#dcae78"))
    s.append(poly([q(434, -34), q(560, -30), q(560, 30), q(434, 34)], fill="#c9925e"))
    # Ember Field: the search grid's tape lanes and tag rows
    for sx in range(120, 245, 25):
        s.append(line([q(sx, -17), q(sx, 17)], stroke="#f2c832", stroke_width="1.2", stroke_dasharray="3 3"))
    for t in (-17, 0, 17):
        s.append(line([q(120, t), q(245, t)], stroke="#f2c832", stroke_width="1.2", stroke_dasharray="3 3"))
    for i, (sx, t) in enumerate([(128, -9), (152, 8), (165, -10), (188, 9), (205, -8), (226, 6), (238, -12)]):
        a = q(sx, t)
        s.append(f'<rect x="{X(a[0]) - 5:.1f}" y="{Y(a[1]) - 3:.1f}" width="10" height="6" fill="#f1efe7" '
                 f'stroke="{INK}" stroke-width="0.8" transform="rotate({SVGROT + (i * 31) % 50 - 25:.0f} {X(a[0]):.1f} {Y(a[1]):.1f})"/>')
    for sx, t, r in [(120, -12, 6), (160, -2, 7), (196, -18, 6), (212, 6, 6), (228, -8, 5)]:
        a = q(sx, t)
        s.append(f'<circle cx="{X(a[0]):.1f}" cy="{Y(a[1]):.1f}" r="{r * PX * 0.8:.1f}" fill="#f08a2e" opacity="0.75"/>')
    # the crawler's swept lane and its windrows (north side of the floor)
    s.append(line([q(110, -22), q(250, -23)], stroke="#8a6238", stroke_width="3"))
    s.append(line([q(335, 22), q(470, 22)], stroke="#8a6238", stroke_width="3"))

    # hulls
    for hid, _name, s0, s1, t0, t1 in HULLS:
        s.append(poly([q(s0, t0), q(s1, t0), q(s1, t1), q(s0, t1)], fill="#f1efe7", stroke=INK, stroke_width="2.2"))
        if hid == "tail":
            for t in (-13, 0, 13):
                b = q(s0 - 5, t)
                s.append(f'<circle cx="{X(b[0]):.1f}" cy="{Y(b[1]):.1f}" r="{6 * PX:.1f}" fill="#565b6b" stroke="{INK}"/>')
        s.append(line([q(s0 + 8, t0), q(s0 + 8, t1)], stroke="#ee9834", stroke_width="4"))
    s.append(line([q(520, 0), q(560, 0)], stroke="#565b6b", stroke_width="5"))                  # keel spar
    dk = q(521, -14)
    s.append(f'<rect x="{X(dk[0]) - 6:.1f}" y="{Y(dk[1]) - 6:.1f}" width="12" height="12" fill="#f2c832" stroke="{INK}"/>')
    an = q(663, 0)
    s.append(f'<circle cx="{X(an[0]):.1f}" cy="{Y(an[1]):.1f}" r="7" fill="#8f877d" stroke="{INK}"/>')

    # the crater and the Listener
    s.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{(CRATER_R + 6) * PX:.1f}" fill="#c9a274" stroke="#8a6238"/>')
    s.append(f'<circle cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" r="{CRATER_R * PX:.1f}" fill="url(#glass)" stroke="#6bb8b0"/>')
    s.append(f'<rect x="{X(c[0]) - 19:.1f}" y="{Y(c[1]) - 6:.1f}" width="38" height="12" rx="6" fill="#f4f7f2" '
             f'stroke="{INK}" stroke-width="1.6" transform="rotate(-28 {X(c[0]):.1f} {Y(c[1]):.1f})"/>')

    # roads
    for name, pts in ROADS_USED.items():
        wd = 7 if name in ("HAUL ROAD", "FIRE ROAD") else 5
        s.append(line(pts, stroke="#7d6a4c", stroke_width=wd + 2, stroke_linejoin="round", stroke_linecap="round"))
        s.append(line(pts, stroke="#e9d9b6", stroke_width=wd, stroke_linejoin="round", stroke_linecap="round"))
    for name, pts in ROADS_OLD.items():
        s.append(line(pts, stroke="#e9d9b6", stroke_width="4.5", stroke_dasharray="2 6", stroke_linecap="round",
                      stroke_linejoin="round"))
    s.append(line(SKID2, stroke="#e9d9b6", stroke_width="4.5", stroke_dasharray="2 6", stroke_linecap="round"))
    # bridges
    for (a, b, wd) in [((224, 612), (262, 608), 5), ((392, 112), (432, 104), 9)]:
        s.append(line([a, b], stroke=INK, stroke_width=wd + 3))
        s.append(line([a, b], stroke="#c8b48a", stroke_width=wd))

    # the deer fence (the district's boundary, on the south and east edges and the west barrier)
    s.append(line([(4, 150), (4, 4), (996, 4), (996, 796)], stroke="#5a4630", stroke_width="2", stroke_dasharray="10 3 2 3"))

    # utilities
    s.append(line(POWER, stroke="#b0297e", stroke_width="1.8", stroke_dasharray="9 3 2 3"))
    s.append(line(POWER_DOWN, stroke="#b0297e", stroke_width="1.8", stroke_dasharray="2 4"))
    for pts in (PHONE, PHONE_W):
        s.append(line(pts, stroke="#6a3fb0", stroke_width="1.3", stroke_dasharray="5 3"))
    for pts in (CLAIM_CABLE, CLAIM_CABLE2):
        s.append(line(pts, stroke="#d9a400", stroke_width="2.2", stroke_dasharray="1 4", stroke_linecap="round"))
    s.append(line([DEADMAN, q(556, -10)], stroke=INK, stroke_width="1.3"))

    # the claim line and its gates
    s.append(poly(CLAIM, fill="none", stroke="#f2c832", stroke_width="3.4", stroke_dasharray="9 5"))
    s.append(poly(CLAIM, fill="none", stroke="#5a4a00", stroke_width="1", stroke_dasharray="9 5"))
    for name, g in GATES.items():
        s.append(f'<rect x="{X(g[0]) - 8:.1f}" y="{Y(g[1]) - 8:.1f}" width="16" height="16" fill="#fff" fill-opacity="0.7" '
                 f'stroke="#b3202e" stroke-width="2.4"/>')
        s.append(f'<rect x="{X(g[0]) - 3.5:.1f}" y="{Y(g[1]) - 3.5:.1f}" width="7" height="7" fill="{INK}"/>')

    # ropeways (ziplines)
    for zid, a, b, _note in ZIPS:
        s.append(line([a, b], stroke="#0f8f84", stroke_width="2.2"))
        for p in (a, b):
            s.append(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="3.4" fill="#fff" stroke="#0f8f84" stroke-width="2"/>')

    # nests' view cones
    for nid, _name, eye, bearing, half, rng, _z in NESTS:
        s.append(poly(wedge(eye, bearing, half, rng), fill="#f2a53a", fill_opacity="0.26", stroke="#c97a00",
                      stroke_width="1.1", stroke_dasharray="5 3"))

    # deliberate long lanes
    for a, b, (ldx, ldy) in LANES:
        s.append(line([a, b], stroke="#b3202e", stroke_width="2", stroke_dasharray="7 5", marker_end="url(#arr)",
                      marker_start="url(#arr)"))
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        s.append(mtext(m, f"{math.dist(a, b):.0f} m", dx=ldx, dy=ldy, size=11.5, weight="bold", fill="#b3202e"))

    # routes from the spawns
    for pts in ROUTES:
        s.append(line(pts, stroke="#1f7a3c", stroke_width="2.2", stroke_dasharray="2 5", stroke_linecap="round",
                      marker_end="url(#arg)"))

    # spawns
    for sid, (name, side, x0, y0, x1, y1, sixteen) in SPAWNS.items():
        col = "#2f6fd0" if side == "W" else "#7b3fb5"
        s.append(f'<rect x="{X(x0):.1f}" y="{Y(y1):.1f}" width="{(x1 - x0) * PX:.1f}" height="{(y1 - y0) * PX:.1f}" '
                 f'fill="{col}" fill-opacity="{0.35 if sixteen else 0.8}" stroke="{col}" stroke-width="1.5"/>')
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        horiz = (x1 - x0) > (y1 - y0)
        lx = X(cx) if horiz else (X(x1) + 8 if x0 < 500 else X(x0) - 8)
        ly = (Y(y1) - 7 if y0 < 400 else Y(y0) + 17) if horiz else Y(cy) + 4
        an = "middle" if horiz else ("start" if x0 < 500 else "end")
        if sid == "S5":
            lx, ly, an = X(998), Y(y1) - 7, "end"
        if sid == "S8":
            lx, ly, an = X(x0) - 8, Y(cy) + 4, "end"
        s.append(text(lx, ly, f"{sid} {name}" + (" (16)" if sixteen else ""), 11.5, "bold", col, an))

    # Unlinked camps
    for p in UNLINKED:
        x, y = X(p[0]), Y(p[1])
        s.append(f'<path d="M{x:.1f} {y - 6:.1f} L{x + 6:.1f} {y:.1f} L{x:.1f} {y + 6:.1f} L{x - 6:.1f} {y:.1f} z" '
                 f'fill="#8a8fa0" stroke="{INK}" stroke-width="1.2"/>')

    # small points of interest
    for n, _name, p, _tier in SMALL:
        s.append(f'<circle cx="{X(p[0]):.1f}" cy="{Y(p[1]):.1f}" r="9.5" fill="#fffaf0" stroke="#7a2e16" stroke-width="2"/>')
        s.append(text(X(p[0]), Y(p[1]) + 4, str(n), 11.5, "bold", "#7a2e16", halo=False))

    # nests
    for nid, _name, eye, *_r in NESTS:
        x, y = X(eye[0]), Y(eye[1])
        if nid == "N5":
            x += 14
        s.append(f'<path d="M{x:.1f} {y - 8:.1f} L{x + 8:.1f} {y:.1f} L{x:.1f} {y + 8:.1f} L{x - 8:.1f} {y:.1f} z" '
                 f'fill="#e08a00" stroke="{INK}" stroke-width="1.4"/>')
        s.append(text(x + 11, y - 7, nid, 12.5, "bold", "#8a4b00", "start"))

    # extracts
    ex = {k: v[1] for k, v in EXTRACTS.items()}
    ex["E6"] = (LIFEBOAT[0] - 9, LIFEBOAT[1] - 3)
    exoff = {"E1": (12, -12, "start"), "E2": (-13, 22, "end"), "E3": (14, -14, "start"), "E4": (-2, 28, "middle"),
             "E5": (-2, -18, "end"), "E6": (-13, 20, "end")}
    for eid, p in ex.items():
        x, y = X(p[0]), Y(p[1])
        s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="12" fill="none" stroke="#168a4a" stroke-width="1.6"/>')
        s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="9" fill="#1c9a54" stroke="#0c4f2a" stroke-width="1.5"/>')
        s.append(text(x, y + 4, eid[1], 11.5, "bold", "#fff", halo=False))
        dx, dy, an = exoff[eid]
        s.append(text(x + dx, y + dy, f"{eid} {EXTRACT_NOTE[eid]}", 11, "bold", "#0c5f33", an))

    # names: stands, roads, gates, zips
    spot = {"N1": (400, 520), "W3": (215, 96), "S3": (790, 78), "T1": (446, 222), "T2": (220, 510), "T5": (896, 292),
            "T6": (560, 726)}
    for k, (pts, _b, name) in ROWS.items():
        s.append(mtext(spot[k], name, size=11, italic=True, fill="#1d3f24", weight="bold"))
    for k, (pts, name) in THICKETS.items():
        rot = {"T2": 78}.get(k, 0)
        s.append(mtext(spot[k], name, size=10.5, italic=True, fill="#0f2a16", weight="bold", rot=rot))
    s.append(mtext(centroid(CUTS["C1"][0]), "WEST CUT (block 7)", dy=-58, size=11.5, italic=True, fill="#3d5a86", weight="bold"))
    s.append(mtext(centroid(CUTS["C1"][0]), "stumps, slash rows: open on purpose", dy=-44, size=10, italic=True, fill="#3d5a86"))
    s.append(mtext((952, 172), "DISH BLOCK (cut)", size=11, italic=True, fill="#3d5a86", weight="bold"))
    s.append(mtext((800, 640), "THE BURN (snags, ash)", size=12, italic=True, fill="#5e4a40", weight="bold"))
    s.append(mtext((800, 640), "stopped at the Fire Road", dy=14, size=10, italic=True, fill="#5e4a40"))
    s.append(mtext((586, 516), "THE SCREEN", size=10.5, italic=True, fill="#2b1d12", weight="bold"))
    s.append(mtext((c[0] + 62, c[1] - 58), "BLOWDOWN RING", size=10.5, italic=True, fill="#5a4026", weight="bold", anchor="start"))
    s.append(mtext((850, 760), "NORTH RIDGE +24 (old stand on the crest)", size=11.5, italic=True, fill="#3e5f36", weight="bold"))
    s.append(mtext((255, 700), "SILT RIVER GORGE", size=11, italic=True, fill="#1c6e78", weight="bold", rot=78, dx=-22))
    s.append(mtext((224, 612), "FOOTBRIDGE", dy=-10, dx=-4, size=10, weight="bold", anchor="end"))
    s.append(mtext((412, 108), "LOGGING BRIDGE", dy=22, size=10, weight="bold"))
    s.append(mtext(q(663, 0), "the Anvil + hoist", dx=-10, dy=16, size=10, italic=True, anchor="end"))
    s.append(mtext(q(521, -14), "derrick", dx=-9, dy=-8, size=10, italic=True, anchor="end"))
    road_lab = [("HAUL ROAD", (668, 196), -24), ("HAUL ROAD", (130, 180), 9), ("FIRE ROAD", (835, 700), -3),
                ("FIRE ROAD", (916, 572), 68), ("RECOVERY TRACK", (568, 568), 48), ("RANGER'S TRAIL", (362, 586), -12),
                ("WEST BANK TRACK", (98, 448), 82), ("LOOKOUT TRACK", (476, 646), 62), ("DISH SPUR", (888, 190), 40),
                ("MILL RIDE", (484, 240), 90), ("CREST PATH", (652, 770), 4), ("CRATER CUT", (668, 234), -24),
                ("MAST SPUR", (716, 706), 72)]
    for name, p, rot in road_lab:
        s.append(mtext(p, name, dy=-5, size=9.5, weight="bold", fill="#5a4a30", rot=rot))
    s.append(mtext(q(170, 76), "CLAIM LINE", dy=14, size=10.5, weight="bold", fill="#7a5c00", rot=SVGROT + 180))
    for name, g in GATES.items():
        dx, dy, an = {"NORTH GATE": (14, 14, "start"), "TAIL GATE": (12, 4, "start"), "CUT GATE": (-12, 14, "end")}[name]
        s.append(mtext(g, name, dx=dx, dy=dy, size=10.5, weight="bold", fill="#8c1220", anchor=an))
    for zid, a, b, _n in ZIPS:
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        s.append(mtext(m, zid, dx=10, dy=-4, size=11, weight="bold", fill="#0a6059"))
    s.append(mtext(((DEADMAN[0] + q(556, -10)[0]) / 2, (DEADMAN[1] + q(556, -10)[1]) / 2), "holding cable", dx=-6, dy=-6,
                   size=9, italic=True, anchor="end"))
    s.append(mtext((726, 226), "line down", size=9, italic=True, fill="#8a1f63", dy=-9))

    # major points of interest
    for name, p, tier, (dx, dy), an in MAJOR:
        x, y = X(p[0]) + dx, Y(p[1]) + dy
        s.append(text(x, y, name, 14.5, "bold", anchor=an))
        w = 9 + 7.2 * len(tier)
        bx = x + 6 + 8.3 * len(name) / (1 if an == "start" else 2) if an != "end" else x + 6
        if an == "end":
            bx = x + 6
        s.append(badge(bx, y - 1, tier))
    s.append("</g>")
    s.append(f'<rect x="{OX}" y="{OY}" width="{MAPW}" height="{MAPH}" fill="none" stroke="{INK}" stroke-width="2"/>')
    for gx in range(100, 1000, 100):
        s.append(text(X(gx), OY + MAPH + 18, str(gx), 11, fill="#666", halo=False))
    for gy in range(100, 800, 100):
        s.append(text(OX - 8, Y(gy) + 4, str(gy), 11, fill="#666", anchor="end", halo=False))

    # wind
    wx, wy = X(60), Y(770)
    s.append(f'<line x1="{wx:.0f}" y1="{wy:.0f}" x2="{wx + 60:.0f}" y2="{wy:.0f}" stroke="#3d5a86" stroke-width="5"/>')
    s.append(f'<path d="M{wx + 60:.0f} {wy - 9:.0f} L{wx + 78:.0f} {wy:.0f} L{wx + 60:.0f} {wy + 9:.0f} z" fill="#3d5a86"/>')
    s.append(text(wx + 86, wy + 4, "WIND from the west", 11, "bold", "#3d5a86", "start"))

    # ------------------------------------------------------------ legend
    lw = CW - LX - 16
    s.append(f'<rect x="{LX}" y="{OY}" width="{lw}" height="{MAPH}" fill="#ffffff" stroke="#d9d6cc"/>')
    x0, y = LX + 16, OY + 28
    s.append(text(x0, y, "LEGEND", 17, "bold", anchor="start", halo=False))
    nx, ny = LX + lw - 34, OY + 26
    s.append(f'<path d="M{nx} {ny - 10} L{nx + 9} {ny + 18} L{nx} {ny + 11} L{nx - 9} {ny + 18} z" fill="{INK}"/>')
    s.append(text(nx, ny + 34, "N", 12, "bold", halo=False))

    def sw(x, yy, kind):
        if kind == "used":
            return (f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#7d6a4c" stroke-width="8"/>'
                    f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#e9d9b6" stroke-width="6"/>')
        if kind == "old":
            return (f'<rect x="{x}" y="{yy - 6}" width="40" height="12" fill="#6aa56a"/>'
                    f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#e9d9b6" stroke-width="4.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
        if kind == "claim":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#f2c832" stroke-width="3.4" stroke-dasharray="9 5"/>'
        if kind == "gate":
            return (f'<rect x="{x + 12}" y="{yy - 8}" width="16" height="16" fill="#fff" stroke="#b3202e" stroke-width="2.4"/>'
                    f'<rect x="{x + 16.5}" y="{yy - 3.5}" width="7" height="7" fill="{INK}"/>')
        if kind == "fence":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#5a4630" stroke-width="2" stroke-dasharray="10 3 2 3"/>'
        if kind == "power":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#b0297e" stroke-width="1.8" stroke-dasharray="9 3 2 3"/>'
        if kind == "phone":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#6a3fb0" stroke-width="1.3" stroke-dasharray="5 3"/>'
        if kind == "cable":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#d9a400" stroke-width="2.2" stroke-dasharray="1 4" stroke-linecap="round"/>'
        if kind == "zip":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#0f8f84" stroke-width="2.2"/>'
        if kind == "lane":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#b3202e" stroke-width="2" stroke-dasharray="7 5"/>'
        if kind == "route":
            return f'<line x1="{x}" y1="{yy}" x2="{x + 40}" y2="{yy}" stroke="#1f7a3c" stroke-width="2.2" stroke-dasharray="2 5" stroke-linecap="round"/>'
        if kind == "nest":
            return (f'<path d="M{x} {yy} L{x + 40} {yy - 9} L{x + 40} {yy + 9} z" fill="#f2a53a" fill-opacity="0.35" stroke="#c97a00" stroke-dasharray="5 3"/>'
                    f'<path d="M{x} {yy - 6} L{x + 6} {yy} L{x} {yy + 6} L{x - 6} {yy} z" fill="#e08a00" stroke="{INK}"/>')
        if kind == "small":
            return (f'<circle cx="{x + 20}" cy="{yy}" r="9.5" fill="#fffaf0" stroke="#7a2e16" stroke-width="2"/>'
                    + text(x + 20, yy + 4, "7", 11.5, "bold", "#7a2e16", halo=False))
        if kind == "extract":
            return f'<circle cx="{x + 20}" cy="{yy}" r="9" fill="#1c9a54" stroke="#0c4f2a" stroke-width="1.5"/>'
        if kind == "unlinked":
            return f'<path d="M{x + 20} {yy - 6} L{x + 26} {yy} L{x + 20} {yy + 6} L{x + 14} {yy} z" fill="#8a8fa0" stroke="{INK}" stroke-width="1.2"/>'
        if kind in ("spw", "spe"):
            col = "#2f6fd0" if kind == "spw" else "#7b3fb5"
            return f'<rect x="{x}" y="{yy - 7}" width="40" height="14" fill="{col}" fill-opacity="0.8" stroke="{col}"/>'
        fill = {"oldst": "url(#old)", "rows": "url(#rowsN1)", "thick": "url(#thick)", "burn": "url(#burnt)",
                "cut": "url(#cut)", "ring": "#b9d992"}[kind]
        extra = ' stroke="#2b1d12" stroke-width="2.6"' if kind == "thick" else ' stroke="#888" stroke-width="0.6"'
        out = f'<rect x="{x}" y="{yy - 8}" width="40" height="16" fill="{fill}"{extra}/>'
        if kind == "cut":
            out += f'<rect x="{x}" y="{yy - 8}" width="40" height="16" fill="url(#open)"/>'
        if kind == "ring":
            out += (f'<line x1="{x + 6}" y1="{yy + 4}" x2="{x + 18}" y2="{yy - 3}" stroke="#7a5a38" stroke-width="2.6"/>'
                    f'<line x1="{x + 22}" y1="{yy + 5}" x2="{x + 35}" y2="{yy - 4}" stroke="#7a5a38" stroke-width="2.6"/>')
        return out

    left = [
        ("oldst", "Old stand: wide trunks, high crowns", "you see 60-90 m between the trunks"),
        ("rows", "Plantation rows: the district's planting", "130 m along a row, 25-35 m across the rows"),
        ("thick", "Thicket: young trees, crowns to the ground", "blocks ground views (10-20 m); bullets pass"),
        ("cut", "Cut block: stumps and slash rows", "open on purpose, 130-190 m"),
        ("burn", "The Burn: snags and ash", "open, 120-180 m, less under the smoke"),
        ("ring", "Blowdown ring: trunks lying away from the crater", "cover along each trunk, none across"),
        ("used", "Road in use (the claim's trucks, the crawler)", ""),
        ("old", "The district's track, unused for eleven winters", "also the rides and the skid trails"),
        ("claim", "The claim line: lamp stakes and the patrol's path", "75 m off the scar; round the crater"),
        ("gate", "Claim gate: mesh panels, a light tower, a sentry post", ""),
        ("fence", "The district's deer fence (the map's edge)", ""),
    ]
    right = [
        ("power", "Power: pole line, East Gate to the mill", "three poles down at the Lifeboat"),
        ("phone", "Fire phone: one wire, hamlet to lookout to ranger", "cut at the Shear"),
        ("cable", "The claim's cable: the Tail's cells to the Listener", ""),
        ("zip", "Ropeway Z1-Z4 (zipline), each in its own cut", ""),
        ("nest", "Sniper nest N1-N5 and its view cone", "a place with a story, a way up and a blind side"),
        ("lane", "Deliberate long lane, with its length", ""),
        ("small", "Small point of interest 1-21", "list below"),
        ("unlinked", "Unlinked camp (an AI player starts here)", ""),
        ("route", "Main route from a spawn", ""),
        ("extract", "Extract E1-E6 (beam station)", "E6 needs the PRY JAW"),
        ("spw", "Drop zone, west side S1-S3, S7", ""),
        ("spe", "Drop zone, east side S4-S6, S8", ""),
    ]
    for col, items in ((x0, left), (x0 + 390, right)):
        yy = y + 30
        for kind, a, b in items:
            s.append(sw(col, yy, kind))
            s.append(text(col + 52, yy + 2, a, 12.5, anchor="start", halo=False))
            if b:
                s.append(text(col + 52, yy + 16, b, 10.5, anchor="start", halo=False, fill="#666"))
            yy += 33
    y = y + 30 + 33 * 12 + 6
    s.append(badge(x0, y, "L1") + badge(x0 + 30, y, "L2") + badge(x0 + 60, y, "L3") + badge(x0 + 90, y, "L4"))
    s.append(text(x0 + 126, y + 1, "Loot tier of a place (unchanged from today)", 12.5, anchor="start", halo=False))

    y += 34
    s.append(text(x0, y, "SNIPER NESTS (height, longest view in clear weather)", 14, "bold", anchor="start", halo=False))
    nest_lines = [
        "N1 Fire Lookout cab z 40: shutters bolted on three sides since the Hush. Down the watch line's cut: the camp's",
        "     yard, the North Gate, Hold Aft's north rim. Never the scar floor. 320 m. Up: the open stair, or Z1.",
        "N2 Ropeway Head z 22: down the mast ropeway's cut onto Hold Aft's top deck. 230 m. Up: the Mast Spur.",
        "N3 Tail roof hatch z 28: the Ember Field as far as Hold Aft's broken end; smoke cuts it. 210 m. Up: a ladder, Z3.",
        "N4 Bow bridge z 14: over the gorge onto the West Cut and the Haul Road. 215 m at the start, 90 m after the",
        "     third settle (the windows tip down). Up: the keel walk. Blind to the riverbed under its own nose.",
        "N5 Deer Stand z 5: the south blowdown ring and the Cut Gate. 110 m. Up: one ladder. Blind behind (the thicket).",
    ]
    for i, ln in enumerate(nest_lines):
        s.append(text(x0, y + 20 + i * 16, ln, 11.2, anchor="start", halo=False))
    y += 20 + len(nest_lines) * 16 + 14
    s.append(text(x0, y, "SMALL POINTS OF INTEREST (one about every 90-130 m of a walk)", 14, "bold", anchor="start",
                  halo=False))
    for i, (n, name, _p, tier) in enumerate(SMALL):
        cx = x0 + (i % 2) * 390
        cy = y + 20 + (i // 2) * 16.5
        s.append(text(cx, cy, f"{n} {name} ({tier})", 11.5, anchor="start", halo=False))
    y += 20 + 11 * 16.5 + 14
    s.append(text(x0, y, "HOW FAR YOU SEE", 14, "bold", anchor="start", halo=False))
    for i, ln in enumerate([
            "CLEAR 520 m (today 700), RIVER MIST 70 m by the gorge and 250 m elsewhere, RAIN 150 m,",
            "SMOKE-DOWN 50 m on the scar floor for three minutes when the wind turns.",
            "In clear weather the forest itself stops the views: nowhere on the ground sees further than 190 m,",
            "no nest sees more than two places, and no nest sees an always-open extract."]):
        s.append(text(x0, y + 20 + i * 16, ln, 11.5, anchor="start", halo=False))
    y += 20 + 4 * 16 + 14
    s.append(text(x0, y, "WHAT GOES", 14, "bold", anchor="start", halo=False))
    for i, ln in enumerate([
            "All 326 generated fill pieces (crate stacks, cars and rocks every 12 m along the roads; a piece every",
            "15-20 m in the crater meadow); the even 9 m grid of pines; the two rectangles of burnt wood;",
            "the ridge's open view over the whole scar; the grey cabin block at the camp."]):
        s.append(text(x0, y + 20 + i * 16, ln, 11.5, anchor="start", halo=False))

    # scale
    sy = OY + MAPH - 46
    s.append(text(x0, sy - 14, "SCALE", 13, "bold", anchor="start", halo=False))
    for i in range(4):
        s.append(f'<rect x="{x0 + i * 50 * PX}" y="{sy}" width="{50 * PX}" height="8" fill="{INK if i % 2 == 0 else "#fff"}" '
                 f'stroke="{INK}"/>')
    for i in range(5):
        s.append(text(x0 + i * 50 * PX, sy + 24, f"{i * 50}" + (" m" if i == 4 else ""), 11, halo=False))
    s.append("</svg>")
    return "\n".join(s)


def spacing_report():
    """The spacing rule's numbers: nearest neighbours, and how far a walker is from the nearest story."""
    pts = [(n, p) for n, p, *_ in [(m[0], m[1]) for m in MAJOR]] + [(nm, p) for _n, nm, p, _t in SMALL]
    print("nearest neighbour of each small point of interest:")
    worst = 1e9
    for _n, nm, p, _t in SMALL:
        d, other = min((math.dist(p, o), on) for on, o in pts if o != p)
        worst = min(worst, d)
        print(f"  {nm:20s} {d:5.0f} m  ({other})")
    print(f"closest pair: {worst:.0f} m")
    walks = list(ROADS_USED.values()) + list(ROADS_OLD.values()) + ROUTES
    ds = []
    for pts_ in walks:
        for a, b in zip(pts_, pts_[1:]):
            n = max(1, int(math.dist(a, b) / 10))
            for i in range(n + 1):
                p = (a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n)
                ds.append(min(math.dist(p, o) for _on, o in pts))
    ds.sort()
    print(f"along the roads and routes ({len(ds)} samples): median {ds[len(ds) // 2]:.0f} m to the nearest story, "
          f"90 % within {ds[int(len(ds) * 0.9)]:.0f} m, worst {ds[-1]:.0f} m")
    for name, pts_ in {**ROADS_USED, **ROADS_OLD}.items():
        print(f"  {name:16s} {plen(pts_):5.0f} m")
    print("claim line:", round(plen(CLAIM + CLAIM[:1])), "m round")
    for nid, name, eye, bearing, half, rng, z in NESTS:
        area = math.radians(2 * half) / 2 * rng * rng
        print(f"  {nid} {name}: cone {2 * half:.0f} deg x {rng:.0f} m = {area / (W * H) * 100:.1f} % of the map")


def render():
    svg = os.path.join(OUT, "story_plan.svg")
    png = os.path.join(OUT, "story_plan.png")
    open(svg, "w", encoding="utf-8").write(build_svg())
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    f"--screenshot={png}", f"--window-size={CW},{CH}", "file:///" + svg.replace("\\", "/")],
                   check=True, capture_output=True)
    print("wrote", svg, "and", png)
    return png


def before_after(png):
    from PIL import Image, ImageDraw, ImageFont
    top = Image.open(TOP).convert("RGB")
    # the map in the capture: x 258..1345 px is 0..1000 m, y 12..880 px is 800..0 m (an orthographic shot)
    top = top.crop((258, 12, 1345, 880))
    plan = Image.open(png).convert("RGB").crop((int(OX), int(OY), int(OX + MAPW), int(OY + MAPH)))
    w, h = 1250, 1000
    top, plan = top.resize((w, h), Image.LANCZOS), plan.resize((w, h), Image.LANCZOS)
    pad, head = 24, 86
    out = Image.new("RGB", (2 * w + 3 * pad, h + head + pad), (246, 244, 238))
    try:
        big, small = ImageFont.truetype("segoeuib.ttf", 30), ImageFont.truetype("segoeui.ttf", 18)
    except OSError:
        big = small = ImageFont.load_default()
    d = ImageDraw.Draw(out)
    d.text((pad, 12), "TODAY", font=big, fill=(29, 31, 41))
    d.text((pad, 52), "capture top.png: an even grid of pines, two rectangles of burnt wood, 326 generated cover "
           "pieces along the roads and round the crater", font=small, fill=(70, 70, 70))
    d.text((2 * pad + w, 12), "THE STORY LAYOUT", font=big, fill=(29, 31, 41))
    d.text((2 * pad + w, 52), "the same wreck in a worked forest: stands, a claim line with gates, roads with a "
           "reason, 21 small stories, five nests with cones", font=small, fill=(70, 70, 70))
    out.paste(top, (pad, head))
    out.paste(plan, (2 * pad + w, head))
    for x in (pad, 2 * pad + w):
        d.rectangle((x, head, x + w - 1, head + h - 1), outline=(29, 31, 41), width=2)
    path = os.path.join(OUT, "story_before_after.png")
    out.save(path, optimize=True)
    print("wrote", path)


if __name__ == "__main__":
    spacing_report()
    before_after(render())
