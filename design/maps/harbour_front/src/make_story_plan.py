"""HARBOUR FRONT story layout (DIRECTION_LOG 66-69): the plan picture for ../STORY_LAYOUT.md.

Writes ../story_plan.svg. Render the PNG with headless Chrome, then build the before/after sheet:

    python make_story_plan.py
    chrome --headless=new --hide-scrollbars --screenshot=story_plan.png --window-size=2420,1150 file:///.../story_plan.svg
    python make_story_plan.py --before-after

Design frame: x east, y north, metres; the origin is Harbour Yard's south-west corner (LAYOUT.md). What is built today
(the yard, the street, the sheds, the block, the cranes, the ship, the truck routes, the posts) is drawn from the
numbers in game/crates/maps/harbour_front/sim/src/layout.rs and game/assets/data/new_maps/harbour_front.ron.
"""
import math, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)

X0, X1, Y0, Y1 = -24.0, 292.0, -68.0, 101.0      # the drawn window (m)
S, OX, OY = 5.6, 50, 96
MW, MH = (X1 - X0) * S, (Y1 - Y0) * S
PX = int(OX + MW + 26)                            # the legend panel's left edge
CW, CH = PX + 560, int(OY + MH + 62)
INK = "#1d2433"

def esc(t):
    return str(t).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")

def P(x, y):
    return (OX + (x - X0) * S, OY + (Y1 - y) * S)

def pts(seq):
    return " ".join("%.1f,%.1f" % P(*p) for p in seq)

class Svg:
    def __init__(self, w, h):
        self.w, self.h, self.e = w, h, []

    def add(self, s):
        self.e.append(s)

    def text(self, x, y, t, size=16, fill=INK, weight="normal", anchor="start", halo=True, italic=False, rot=0):
        st = ' font-style="italic"' if italic else ""
        tr = ' transform="rotate(%.1f %.1f %.1f)"' % (rot, x, y) if rot else ""
        h = ' stroke="#ffffff" stroke-width="3.6" stroke-linejoin="round" paint-order="stroke"' if halo else ""
        self.add('<text x="%.1f" y="%.1f" font-size="%s" fill="%s" font-weight="%s" text-anchor="%s"%s%s%s>%s</text>'
                 % (x, y, size, fill, weight, anchor, st, h, tr, esc(t)))

    def save(self, path, defs=""):
        with open(path, "w", encoding="utf-8") as f:
            f.write('<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" '
                    'font-family="Segoe UI, Arial, sans-serif">\n' % (self.w, self.h, self.w, self.h))
            f.write("<defs>%s</defs>\n" % defs)
            f.write("\n".join(self.e))
            f.write("\n</svg>\n")

DEFS = """
<pattern id="sea" width="46" height="46" patternUnits="userSpaceOnUse">
  <rect width="46" height="46" fill="#cfe8f3"/><path d="M6 14 l12 -3 M26 34 l11 2" stroke="#b3d8ea" stroke-width="2"/></pattern>
<pattern id="open" width="9" height="9" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <line x1="0" y1="0" x2="0" y2="9" stroke="#7f95bd" stroke-width="1" stroke-opacity="0.55"/></pattern>
<pattern id="grass" width="16" height="16" patternUnits="userSpaceOnUse">
  <rect width="16" height="16" fill="#cfe3b8"/><path d="M3 12 l2 -4 l2 4" fill="none" stroke="#a9c98a" stroke-width="1.2"/></pattern>
<marker id="arr" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#e2660f"/></marker>
<marker id="arrR" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#c2203b"/></marker>
<marker id="arrG" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#187a3d"/></marker>
"""

def poly(s, seq, **kw):
    a = " ".join('%s="%s"' % (k.replace("_", "-"), v) for k, v in kw.items())
    s.add('<polyline points="%s" fill="none" %s/>' % (pts(seq), a))

def gon(s, seq, **kw):
    a = " ".join('%s="%s"' % (k.replace("_", "-"), v) for k, v in kw.items())
    s.add('<polygon points="%s" %s/>' % (pts(seq), a))

def rect(s, x0, y0, x1, y1, fill, sw=1.2, rx=0, stroke=INK, extra=""):
    a, b = P(x0, y1)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" rx="%s" fill="%s" stroke="%s" stroke-width="%s" %s/>'
          % (a, b, (x1 - x0) * S, (y1 - y0) * S, rx, fill, stroke, sw, extra))

def circ(s, x, y, r_px, fill, stroke=INK, sw=1.5, extra=""):
    cx, cy = P(x, y)
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="%s" stroke="%s" stroke-width="%s" %s/>'
          % (cx, cy, r_px, fill, stroke, sw, extra))

def wedge(s, x, y, centre, half, rng, fill="#e9a23b"):
    a0, a1 = math.radians(centre - half), math.radians(centre + half)
    p0 = P(x + rng * math.cos(a0), y + rng * math.sin(a0))
    p1 = P(x + rng * math.cos(a1), y + rng * math.sin(a1))
    c = P(x, y)
    s.add('<path d="M%.1f %.1f L%.1f %.1f A%.1f %.1f 0 %d 0 %.1f %.1f Z" fill="%s" fill-opacity="0.20" stroke="%s" '
          'stroke-opacity="0.8" stroke-width="1.3" stroke-dasharray="6 4"/>'
          % (c[0], c[1], p0[0], p0[1], rng * S, rng * S, 1 if half > 90 else 0, p1[0], p1[1], fill, fill))

def badge(s, x, y, t, fill, size=12, w=None):
    cx, cy = P(x, y)
    w = w or (len(t) * 7.5 + 10)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="17" rx="3.5" fill="%s"/>' % (cx - w / 2, cy - 12.5, w, fill))
    s.text(cx, cy + 1, t, size=size, fill="#ffffff", weight="bold", anchor="middle", halo=False)

TIER = {"L1": "#6b7a90", "L2": "#2c7fb8", "L3": "#e2660f", "L4": "#c2203b"}

# ------------------------------------------------------------------ what is built today (kept)
AXIS = 52.5
BOX_W, FORTY, TWENTY = 2.44, 12.19, 6.06
CONT = ["#d9553f", "#3f7fbf", "#2f9d8f", "#e8902e"]

def yard_stacks():
    west = [(12, 24, 0, FORTY), (12, 40, 0, TWENTY), (16, 44, 1, FORTY), (30, 44, 1, FORTY), (18, 36, 1, FORTY),
            (34, 26, 0, FORTY), (16, 28, 1, TWENTY), (25, 28, 1, TWENTY), (18, 22, 1, FORTY), (39, 22, 1, TWENTY),
            (38, 56, 1, TWENTY), (16, 52, 0, TWENTY)]
    out = []
    for i, (x, y, along_x, ln) in enumerate(west):
        w, h = (ln, BOX_W) if along_x else (BOX_W, ln)
        out.append((x, y, x + w, y + h, CONT[i % 4]))
        out.append((2 * AXIS - x - w, y, 2 * AXIS - x, y + h, CONT[(i + 1) % 4]))
    out.append((AXIS - TWENTY / 2, 33.8, AXIS + TWENTY / 2, 33.8 + BOX_W, CONT[0]))
    out.append((AXIS - TWENTY / 2, 31.0, AXIS + TWENTY / 2, 31.0 + BOX_W, CONT[1]))
    return out

STACK_COLS = [119.0, 121.5, 127.0, 129.5, 135.0, 137.5]
STACK_BAYS = [3.0, 16.0, 29.0]
STACK_HIGH = [[1, 0, 2], [2, 0, 3], [3, 1, 2], [2, 2, 4], [4, 3, 1], [3, 4, 4]]
BAY_X = [148.4, 161.6, 174.8, 188.0, 201.2, 214.4]
DECK = [[2, 3, 1, 0, 2, 2, 0, 3, 2, 1], [1, 2, 3, 2, 0, 2, 3, 0, 2, 3], [3, 2, 2, 3, 0, 0, 0, 2, 3, 2],
        [2, 0, 3, 2, 2, 3, 1, 0, 2, 3], [1, 3, 2, 0, 3, 2, 3, 2, 0, 2], [2, 2, 0, 3, 2, 0, 2, 3, 1, 0]]
PORT_RUN = [(-24, -8.3), (158, -8.3), (158, 51), (227, 51), (240, 46.5), (251, 53), (240, 59.5), (227, 55), (116, 55),
            (116, -8.3)]
POSTS = [("P1", 52.5, -36.0, 7), ("P2", 52.5, -6.0, 7), ("P3", 52.5, 43.0, 6), ("P4", 121.0, 22.0, 6),
         ("P5", 175.0, 80.0, 7)]

# ------------------------------------------------------------------ the story layout's data (new or changed)
SMALL = [  # n, x, y, name
    (1, -9.0, -0.9, "Town Barrier"),
    (2, 20.0, -12.7, "The 06:10 stop"),
    (3, 28.0, -15.3, "Drop trailers"),
    (4, 82.0, -14.8, "The stranded truck"),
    (5, 100.0, -15.6, "Camera portal and kiosk"),
    (6, 163.2, -16.2, "The van that stopped"),
    (7, 25.0, -57.4, "Staff car park"),
    (8, 26.0, -50.3, "Back-door fire"),
    (9, 52.5, -58.6, "Town Steps (staff gate)"),
    (10, 70.0, -55.6, "The Bait Box canteen"),
    (11, 108.2, 5.5, "Substation B"),
    (12, 162.6, 16.0, "Charger bay"),
    (13, 131.5, 45.2, "Lashing gear line"),
    (14, 129.2, 61.0, "Gangway watch"),
    (15, 108.2, 45.5, "Empties and the reach stacker"),
    (16, 183.0, 57.6, "Chandler's van, stores hoist"),
    (17, 226.0, 45.3, "The hooked PICKET"),
    (18, 248.0, 74.0, "Bosun's store"),
    (19, 132.0, 75.0, "The mess room"),
    (20, 268.0, 37.0, "The cable on no drawing"),
]
NESTS = [  # id, x, y, [(centre deg, half deg, range m)]
    ("N1", 56.5, -3.0, [(0, 9, 105), (180, 9, 66)]),
    ("N2", 127.0, 36.0, [(160, 38, 46), (55, 30, 60)]),
    ("N3", 161.6, 47.0, [(75, 40, 48), (0, 8, 62)]),
    ("N4", 138.3, 78.0, [(0, 22, 88)]),
]
LANES = [  # (x0, y0, x1, y1, label, label dx, dy)
    (-14, -6.0, 164, -6.0, "PORT ROAD 180 m", 84, -4.5),
    (112, 53.0, 256, 53.0, "QUAY LANE 144 m", 196, 53.9),
    (141, 66.0, 226, 66.0, "deck walk 85 m", 205, 63.3),
    (116, -1, 116, 58, "70 m", 0, 0),
]
DROPS = [("D1", "Town Barrier", "W", -14, -17, -3, -12.5), ("D2", "Car park", "W", 10, -54.5, 40, -50),
         ("D3", "Berth 1 end", "W", 1.5, 44, 10.5, 50.5), ("D4", "East junction", "E", 147, -17, 157, -12.5),
         ("D5", "Forecastle", "E", 234, 72, 242, 88)]
EXTRACTS = [(1, 22.0, 58.3, "X1 Berth 1 pad (always)", 1), (2, 199.0, 38.0, "X2 Backreach pad (always)", 1),
            (3, 91.0, -26.5, "X3 Bond pad (gate override)", -1), (4, 272.0, 52.0, "X4 BERTH 0 lift (DEEP SEAL)", -1)]

def plan():
    s = Svg(CW, CH)
    s.add('<rect width="%d" height="%d" fill="#ffffff"/>' % (CW, CH))
    s.text(OX, 40, "HARBOUR FRONT: the story layout (proposal for approval, DIRECTION_LOG 66-69)", size=30, weight="bold", halo=False)
    s.text(OX, 72, "Lisle Port, to scale: x east, y north, metres. Nothing built moves; the port gets its reasons: a gate that is a gate, two "
           "different sheds, a staff side, a gear yard behind the cranes, BERTH 0 at the quay's end.", size=16.5, fill="#46506a", halo=False)
    s.add('<clipPath id="mapclip"><rect x="%d" y="%d" width="%.1f" height="%.1f"/></clipPath>' % (OX, OY, MW, MH))
    s.add('<g clip-path="url(#mapclip)">')
    # ---- ground
    rect(s, X0, Y0, X1, Y1, "url(#sea)", sw=0)
    rect(s, X0, Y0, X1, 62, "#ece7dc", sw=0)                       # the port's land (concrete)
    rect(s, X0, Y0, X1, -60, "url(#grass)", sw=0)                   # the berm and the town side
    rect(s, 0, -60, 105, -48, "#ddd6c4", sw=0)                      # the staff side (gravel)
    rect(s, X0, -18, 165, 0, "#c9c9cf", sw=0)                       # the road
    rect(s, X0, -18, 165, -12, "#d9dccb", sw=0)
    rect(s, 165, -18, X1, 0, "#d6d6da", sw=0)
    for y in (-10.5, -1.5):
        poly(s, [(X0, y), (165, y)], stroke="#9a9aa6", stroke_width=1)
    poly(s, [(X0, -6), (165, -6)], stroke="#ffffff", stroke_width=1.4, stroke_dasharray="10 9")
    rect(s, 112.6, 0, 117.6, 44, "#c9c9cf", sw=0)
    rect(s, 155.6, 0, 160.4, 44, "#c9c9cf", sw=0)
    # scenery beyond the fences (not playable)
    for (a, b, c, d) in [(-24, 14, -3, 60), (166, 2, 292, 31), (208, 33, 292, 43), (166, 33, 168.5, 43)]:
        rect(s, a, b, c, d, "#dcd9d2", sw=0.8, stroke="#b9b5aa", extra='stroke-dasharray="4 4"')
    s.text(*P(230, 15), "east yards (scenery)", size=13, fill="#8a8578", italic=True, anchor="middle", halo=False)
    s.text(*P(-13.5, 36), "west yards", size=12, fill="#8a8578", italic=True, anchor="middle", halo=False)
    for (a, b, c, d) in [(170, -56, 205, -24), (214, -56, 249, -24)]:
        rect(s, a, b, c, d, "#d3d0c6", sw=0.8, stroke="#b9b5aa")
    s.text(*P(210, -42), "sheds 3-4 (scenery)", size=13, fill="#8a8578", italic=True, anchor="middle", halo=False)
    # open on purpose
    for (a, b, c, d) in [(X0, -10.4, 165, -1.6), (118, 49.2, 256, 56.6), (156, 0, 160, 49)]:
        rect(s, a, b, c, d, "url(#open)", sw=0)

    # ---- Harbour Yard (kept as it is)
    rect(s, 0, 0, 105, 62, "#e6e1d5", sw=0)
    rect(s, 1, 20, 11, 50, "#bfe3da", sw=0.8, stroke="#2f9d8f", extra='fill-opacity="0.55"')
    rect(s, 94, 20, 104, 50, "#f6cfc2", sw=0.8, stroke="#d9553f", extra='fill-opacity="0.55"')
    rect(s, 28, 4, 77, 17, "#b7b9c2", sw=1.4)
    for (a, b, c, d, col) in yard_stacks():
        rect(s, a, b, c, d, col, sw=0.7)
    for gx in (2.0, 96.0):
        rect(s, gx, 52, gx + 7, 58, "#b7b9c2", sw=1)
    rect(s, 45.4, 19.4, 59.6, 49.6, "none", sw=3, stroke="#e8b021")
    # ---- the sheds and the court
    rect(s, 45, -48, 60, -18, "#e2ddd0", sw=0)
    rect(s, 7, -48, 45, -18, "#b8c6b0", sw=1.6)
    rect(s, 60, -48, 98, -18, "#b8c6b0", sw=1.6)
    poly(s, [(45, -48), (60, -48)], stroke=INK, stroke_width=3.2)
    for y in (-28, -38):
        poly(s, [(7, y), (45, y)], stroke="#93a58b", stroke_width=1)
        poly(s, [(60, y), (98, y)], stroke="#93a58b", stroke_width=1)
    # Freight Shed: racks, the shift room deck, the gate office corner
    for y in (-31, -25):
        rect(s, 16, y, 34, y + 1, "#7f8a99", sw=0.6)
    rect(s, 7.15, -47.85, 19, -39, "#d8c08a", sw=1, extra='fill-opacity="0.9"')
    rect(s, 37, -27, 45, -18, "#e9d7a8", sw=1.6)
    # Bonded Store: cages, the seizure cage deck, the bond pad's cage
    for x in (62, 69, 76):
        rect(s, x, -33, x + 6, -24, "none", sw=1.1, stroke="#6a4f2a", extra='stroke-dasharray="3 2"')
    rect(s, 86, -47.85, 97.85, -39, "#d8c08a", sw=1, extra='fill-opacity="0.9"')
    rect(s, 86, -31.5, 96.5, -21.5, "none", sw=1.1, stroke="#6a4f2a", extra='stroke-dasharray="3 2"')
    # ---- the gate
    for (a, b, c, d) in [(22, -6.6, 32, -5.4), (57, -6.6, 67, -5.4)]:
        rect(s, a, b, c, d, "#e6e1d5", sw=0.7)
    rect(s, 45, -12, 60, 0, "#7d8794", sw=1.6, extra='fill-opacity="0.82"')
    for (a, b, c, d) in [(60.4, -6.6, 63.4, -5.4), (47, -12, 50, -10.8), (55, -1.2, 58, 0)]:
        rect(s, a, b, c, d, "#f2d9a0", sw=0.9)
    # ---- the staff side
    for x in (10, 13, 16, 22, 25, 34, 40):
        rect(s, x, -59.6, x + 1.9, -55.3, ["#8fa3b8", "#c7b28a", "#a9b0b8", "#b98f84"][int(x) % 4], sw=0.7, rx=2)
    rect(s, 46, -59.4, 50.5, -57.6, "#c9c2ae", sw=0.8)
    rect(s, 64, -58.5, 76, -53.2, "#e7c873", sw=1.4)
    for x in (78.0, 81.0):
        rect(s, x, -57.2, x + 1.8, -55.8, "#b08d5c", sw=0.6)
    rect(s, 24, -51.2, 28, -49.2, "#8c6b45", sw=0.7, rx=3)
    # ---- the block
    for ci, x in enumerate(STACK_COLS):
        for bi, y in enumerate(STACK_BAYS):
            h = STACK_HIGH[ci][bi]
            if h:
                rect(s, x, y, x + BOX_W, y + FORTY, CONT[(ci + bi) % 4], sw=0.7, extra='fill-opacity="%.2f"' % (0.55 + 0.11 * h))
    for x in (112, 142):
        poly(s, [(x, 0.5), (x, 43.5)], stroke="#5c6470", stroke_width=2)
    for y in (22.1, 36.0):
        rect(s, 111.2, y - 3.2, 142.8, y + 3.2, "none", sw=3, stroke="#e8b021")
    rect(s, 106, 2, 110.5, 9, "#9aa6b2", sw=1.2)
    rect(s, 145, 3, 154, 19, "#d7c9a4", sw=1.4)                    # the Box Clinic
    rect(s, 147, 7.5, 153.1, 9.94, CONT[0], sw=0.7)
    rect(s, 145.5, 24, 153, 42, "#dfe6ea", sw=1.4)                 # the Cold Row
    for y in (25, 31, 37):
        rect(s, 146.2, y, 152.3, y + 4.4, "#f4f6f7", sw=0.6)
    for y in (7, 13, 19):
        rect(s, 160.9, y, 164.4, y + 2.5, "#e8b021", sw=0.7)
    # ---- the apron
    for y in (47, 59.5):
        poly(s, [(106, y), (256, y)], stroke="#5c6470", stroke_width=1.6)
    rect(s, 108, 47, 110.44, 59.19, "#8d99a8", sw=1)
    rect(s, 106, 44.3, 110.5, 46.7, "#e8b021", sw=0.7)
    for x in (122.5, 127.0, 133.5, 138.0):
        rect(s, x, 44.25, x + 2.6, 46.25, "#d0a23a", sw=0.6)
    rect(s, 128, 60.2, 130.6, 61.8, "#f2d9a0", sw=0.8)
    rect(s, 180, 56.5, 185.5, 58.6, "#f4f6f7", sw=0.8, rx=2)
    rect(s, 188, 56.7, 191, 58.6, "#5f7f52", sw=0.7)
    for cx in (161.6, 214.4):
        tx = cx - 9 - 0.8 - 2.4 - 3.6
        rect(s, tx, 44.1, tx + 6.0, 46.2, "#9fb9d6", sw=0.8)
        rect(s, cx - 10.6, 45.4, cx + 10.6, 48.6, "#6ea3d8", sw=1, extra='fill-opacity="0.55"')
        rect(s, cx - 10.6, 57.9, cx + 10.6, 61.1, "#6ea3d8", sw=1, extra='fill-opacity="0.55"')
        for lx in (cx - 9, cx + 9):
            for ly in (47, 59.5):
                rect(s, lx - 0.8, ly - 0.8, lx + 0.8, ly + 0.8, "#3f7fbf", sw=0.8)
        rect(s, cx - 2.2, 38, cx + 2.2, 100, "#6ea3d8", sw=0.8, stroke="#3f7fbf", extra='fill-opacity="0.22" stroke-dasharray="5 3"')
    # the Backreach (new ground behind the cranes)
    rect(s, 170, 32, 206, 44, "#ece7dc", sw=0)
    rect(s, 171.5, 36.5, 184.5, 40.7, "#7f8a99", sw=1)
    rect(s, 172.5, 41.4, 185.5, 43.6, "#7f8a99", sw=1, extra='fill-opacity="0.75"')
    rect(s, 186.5, 32.6, 192.5, 35.1, "#e7c873", sw=1.2)
    rect(s, 187.5, 40.6, 192, 43.4, "#9aa6b2", sw=1.1)
    # BERTH 0
    rect(s, 258, 40, 284, 64, "#8f98a3", sw=1.8)
    rect(s, 265, 46, 280, 64, "#a9d3e6", sw=1)
    rect(s, 268.5, 49, 276.5, 55, "#e8902e", sw=1)
    rect(s, 259, 41, 264, 46, "#d8c08a", sw=0.9)
    poly(s, [(258, 49), (258, 57)], stroke="#e9d7a8", stroke_width=4)
    # ---- the ship
    hull = [(125, 67), (127, 65), (238, 65), (249, 70), (255, 80), (249, 90), (238, 95), (127, 95), (125, 93)]
    gon(s, hull, fill="#aab2bc", stroke=INK, stroke_width=1.8)
    rect(s, 226, 66.5, 244, 93.5, "#98a1ac", sw=0.8)
    for bi, bx in enumerate(BAY_X):
        for r in range(10):
            h = DECK[bi][r]
            y = 67.0 + 2.5 * r
            if h:
                rect(s, bx - 6.05, y, bx + 6.05, y + 2.3, CONT[(bi + r) % 4], sw=0.5, extra='fill-opacity="%.2f"' % (0.5 + 0.15 * h))
    rect(s, 127, 70, 137, 90, "#f1ede2", sw=1.4)
    rect(s, 137, 70, 139.6, 90, "#d9d4c5", sw=0.8)
    rect(s, 127, 79, 137, 81, "#c9c2ae", sw=0.5)
    poly(s, [(133, 63.6), (156.5, 64.2)], stroke="#5c6470", stroke_width=4)
    for x in (134, 150, 174, 198, 222, 246):
        poly(s, [(x, 61.1), (x + (3 if x < 200 else -3), 65.2)], stroke="#8a6f4a", stroke_width=1)
    # ---- small fixed things on the road
    rect(s, -10.5, -1.4, -7.5, -0.1, "#f2d9a0", sw=0.8)
    for y0, y1 in ((-10.4, -6.3), (-5.7, -1.6)):
        poly(s, [(-6.5, y0), (-6.5, y1)], stroke="#c2203b", stroke_width=2.2)
        poly(s, [(163.5, y0), (163.5, y1)], stroke="#c2203b", stroke_width=2.2)
    rect(s, 18, -13.4, 22, -12.0, "#9fd3d0", sw=0.8)
    rect(s, 16.5, -16.6, 29, -14.1, CONT[1], sw=0.8)
    rect(s, 31, -16.6, 38, -14.1, "#7f8a99", sw=0.8)
    gon(s, [(74, -16.6), (86.4, -15.4), (86.2, -12.9), (73.8, -14.1)], fill=CONT[2], stroke=INK, stroke_width=0.8)
    gon(s, [(86.9, -15.3), (90.6, -14.9), (90.4, -12.5), (86.7, -12.9)], fill="#5f7f52", stroke=INK, stroke_width=0.8)
    poly(s, [(100, -11.3), (100, -0.7)], stroke="#46506a", stroke_width=3)
    rect(s, 97, -17, 99.6, -14.6, "#f2d9a0", sw=0.8)
    gon(s, [(158.6, -15.6), (163.2, -14.2), (162.6, -12.3), (158.0, -13.7)], fill="#f4f6f7", stroke=INK, stroke_width=0.8)
    rect(s, 186.2, 59.9, 188.2, 61.9, "none", sw=1.6, stroke="#8a5a00", extra='stroke-dasharray="3 2"')
    poly(s, [(187.2, 61.9), (187.2, 66.5)], stroke="#8a5a00", stroke_width=1.6, stroke_dasharray="3 2")

    # ---- the perimeter (fences), gates
    FENCE = dict(stroke="#3a3f4b", stroke_width=1.5, stroke_dasharray="7 3")
    for seq in [[(0, -60), (105, -60), (105, -18)], [(0, -60), (0, -18)], [(X0, -18), (0, -18)], [(105, -18), (165, -18)],
                [(-15, 0), (8, 0)], [(14, 0), (91, 0)], [(97, 0), (112, 0)], [(120, 0), (144, 0)], [(165, 0), (165, 32)],
                [(165, -18), (165, -10.5)], [(-15, -18), (-15, -10.5)], [(105, 0), (105, 22)], [(105, 28), (105, 50)],
                [(105, 56), (105, 62)], [(0, 0), (0, 62)], [(165, 32), (170, 32), (170, 44)], [(170, 32), (206, 32), (206, 44)],
                [(206, 44), (256, 44)], [(165, 44), (170, 44)], [(256, 44), (256, 40), (258, 40)], [(144, 0), (144, 44)],
                [(118, 44), (144, 44)]]:
        poly(s, seq, **FENCE)
    for (x, y, lab) in [(11, 0, None), (94, 0, None), (105, 25, None), (105, 53, None), (52.5, -60, None)]:
        gx, gy = P(x, y)
        s.add('<rect x="%.1f" y="%.1f" width="11" height="11" fill="#ffffff" stroke="#c2203b" stroke-width="2"/>' % (gx - 5.5, gy - 5.5))
    # ---- utilities: power
    PWR = dict(stroke="#b0308a", stroke_width=1.5, stroke_dasharray="9 3 2 3")
    poly(s, [(101.5, -66), (101.5, -19), (103.5, -17), (103.5, 3), (106, 5)], **PWR)
    poly(s, [(110.5, 7), (111.4, 9), (111.4, 46.4), (150, 46.4), (187.5, 46.4), (189, 43.4)], **PWR)
    poly(s, [(110.5, 3.5), (118.5, 1.2), (144.6, 1.2), (144.6, 24), (145.5, 26)], **PWR)
    poly(s, [(192, 41.5), (207.2, 41.5), (207.2, 43.2), (256.8, 43.2), (256.8, 39), (268, 39), (268, 40)], stroke="#b0308a",
         stroke_width=2.2, stroke_dasharray="2 3")
    for x in (118, 158, 198, 238):
        circ(s, x, 61.6, 2.6, "#c2203b", stroke="#ffffff", sw=0.8)
    # ---- the trucks' routes
    poly(s, PORT_RUN, stroke="#e2660f", stroke_width=1.8, stroke_dasharray="9 5", marker_mid="url(#arr)", stroke_opacity=0.9)
    poly(s, [(116, -8.3), (165, -8.3)], stroke="#e2660f", stroke_width=1.8, stroke_dasharray="9 5", marker_end="url(#arr)")
    poly(s, [(165, -3.7), (52.5, -3.7), (52.5, -42), (52.5, -3.7), (X0, -3.7)], stroke="#b5651d", stroke_width=1.4,
         stroke_dasharray="3 4", marker_mid="url(#arr)")

    # ---- sniper nests' view cones, then long lanes
    for (nid, x, y, cones) in NESTS:
        for (c, h, r) in cones:
            wedge(s, x, y, c, h, r)
    for (a, b, c, d, lab, lx, ly) in LANES:
        poly(s, [(a, b), (c, d)], stroke="#c2203b", stroke_width=1.6, stroke_dasharray="8 5", marker_start="url(#arrR)",
             marker_end="url(#arrR)")
        if lx or ly:
            s.text(*P(lx, ly), lab, size=12.5, fill="#c2203b", weight="bold", anchor="middle")
    s.text(P(116, 30)[0] - 5, P(116, 30)[1], "transfer lane 70 m", size=11.5, fill="#c2203b", weight="bold", anchor="middle", rot=-90)
    # ---- blocked views (thick lines on the faces that wall a zone)
    BLK = dict(stroke="#3b2a1a", stroke_width=4.2, stroke_opacity=0.85)
    for seq in [[(7, -18), (37, -18)], [(60, -18), (98, -18)], [(7, -48), (98, -48)], [(28, 17), (77, 17)], [(28, 4), (77, 4)],
                [(108, 47), (108, 59.2)], [(145, 3), (145, 19)], [(145.5, 24), (145.5, 42)], [(127, 65), (238, 65)],
                [(258, 40), (258, 49)], [(258, 57), (258, 64)], [(139.94, 16), (139.94, 41.2)], [(119, 3), (119, 15.2)],
                [(119, 29), (119, 41.2)], [(171.5, 40.7), (184.5, 40.7)]]:
        poly(s, seq, **BLK)

    # ---- main routes from the drops (raid)
    RT = dict(stroke="#187a3d", stroke_width=1.6, stroke_dasharray="2 5", marker_end="url(#arrG)")
    for seq in [[(-8, -14.5), (10, -11.3), (40, -11.3), (64, -11.4), (104, -11.3), (150, -11.3), (154, 6), (154.8, 44), (166, 43), (197, 39)],
                [(26, -52), (26, -47), (30, -34), (43, -30), (50, -24), (52, -13), (20, -1), (11, 3), (12.5, 18), (14.5, 50), (21, 57)],
                [(6, 51), (40, 54.5), (80, 54.5), (104, 53), (112, 57.5), (150, 57.2), (168, 49), (172, 43), (196, 38.5)],
                [(238, 80), (224, 67), (160, 66), (157, 64.2), (133, 63.4), (131, 60), (112, 57.5), (100, 53), (26, 57.6)],
                [(152, -14.5), (118, -11.3), (99, -11.3), (94, -17), (91.5, -24.5)]]:
        poly(s, seq, **RT)

    # ---- drops
    for (did, name, side, a, b, c, d) in DROPS:
        col = "#2f6fd0" if side == "W" else "#7a3db0"
        rect(s, a, b, c, d, col, sw=1.2, stroke=col, extra='fill-opacity="0.28"')
        cx, cy = P((a + c) / 2, (b + d) / 2)
        s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="%s" stroke="%s" stroke-width="1"/>'
              % (cx, cy - 7, cx - 6.5, cy + 5, cx + 6.5, cy + 5, col, INK))
    # ---- FRONTLINE posts
    for (pid, x, y, r) in POSTS:
        circ(s, x, y, r * S, "#f2b632", stroke="#8a5a00", sw=1.6, extra='fill-opacity="0.22" stroke-dasharray="5 3"')
        cx, cy = P(x, y)
        s.text(cx, cy + 5, pid, size=14, fill="#8a5a00", weight="bold", anchor="middle")
    # ---- extracts
    for (n, x, y, lab, side) in EXTRACTS:
        circ(s, x, y, 5 * S if n != 3 else 4 * S, "#1f9d55", stroke="#187a3d", sw=1.2, extra='fill-opacity="0.18"')
        circ(s, x, y, 10, "#1f9d55", stroke="#0e5a2d", sw=2)
        cx, cy = P(x, y)
        s.text(cx, cy + 4.5, str(n), size=13, fill="#ffffff", weight="bold", anchor="middle", halo=False)
    # ---- boss haunts
    for (x, y) in [(31, 14.6), (13, -43.5), (52.5, 20.5)]:
        cx, cy = P(x, y)
        s.add('<polygon points="%s" fill="#c2203b" stroke="%s" stroke-width="1.2"/>' % (
            " ".join("%.1f,%.1f" % (cx + 9 * math.cos(math.radians(60 * k + 30)), cy + 9 * math.sin(math.radians(60 * k + 30))) for k in range(6)), INK))
        s.text(cx, cy + 4, "B", size=11, fill="#ffffff", weight="bold", anchor="middle", halo=False)
    # ---- nests
    for (nid, x, y, cones) in NESTS:
        cx, cy = P(x, y)
        s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="#d98a1a" stroke="%s" stroke-width="1.3"/>'
              % (cx, cy - 8, cx + 8, cy, cx, cy + 8, cx - 8, cy, INK))
    # ---- small points of interest
    for (n, x, y, name) in SMALL:
        circ(s, x, y, 8.6, "#ffffff", stroke="#7a2e12", sw=1.8)
        cx, cy = P(x, y)
        s.text(cx, cy + 4, str(n), size=11, fill="#7a2e12", weight="bold", anchor="middle", halo=False)

    # ---- labels
    def label(x, y, name, tier=None, sub=None, anchor="middle", size=15.5, col=INK):
        cx, cy = P(x, y)
        s.text(cx, cy, name, size=size, weight="bold", anchor=anchor, fill=col)
        if tier:
            w = len(name) * size * 0.60
            bx = cx + (w / 2 + 16 if anchor == "middle" else (w + 16 if anchor == "start" else 16))
            s.add('<rect x="%.1f" y="%.1f" width="26" height="17" rx="3.5" fill="%s"/>' % (bx - 13, cy - 13.5, TIER[tier]))
            s.text(bx, cy - 0.5, tier, size=11.5, fill="#ffffff", weight="bold", anchor="middle", halo=False)
        if sub:
            s.text(cx, cy + 14, sub, size=11.5, anchor=anchor, fill="#46506a")

    label(52.5, 10.2, "HARBOUR YARD (Berth 1): as it is", "L2", "the old yard, its crane and the transit shed")
    label(23, -35.5, "FREIGHT SHED", "L2", "island freight; the dockers' shift room on the deck")
    label(79, -41.5, "BONDED STORE", "L3", "customs cages, the seizure cage")
    label(52.5, -27.5, "CUSTOMS", None, None, size=12)
    label(52.5, -44.5, "COURT", None, None, size=12)
    s.text(*P(41, -22.2), "GATE OFFICE", size=10.5, weight="bold", anchor="middle")
    s.text(*P(41, -24.6), "harbour master (L3)", size=9.5, anchor="middle", fill="#46506a")
    label(52.5, 2.4, "MAIN GATE", "L1", None, size=14)
    label(30, -63.5, "THE STAFF SIDE", "L1", None, size=14)
    s.text(*P(84, -63.5), "bund 4 m, trees: the town behind it", size=12, fill="#4d6b34", italic=True, anchor="middle")
    label(128, 0.5, "BLOCK B", "L2", None, size=13.5)
    s.text(*P(149.5, 20.8), "BOX CLINIC", size=11.5, weight="bold", anchor="middle")
    s.text(*P(149.2, 43.2), "COLD ROW", size=11.5, weight="bold", anchor="middle")
    label(188, 29.2, "THE BACKREACH", "L2", "hatch covers, lashers' hut, quay substation", size=14)
    label(190, 98.4, "MV SANDERLING", "L3", None, size=15)
    s.text(*P(132, 92), "accommodation", size=10.5, anchor="middle", fill="#46506a")
    s.text(*P(241, 91.5), "forecastle", size=10.5, anchor="middle", fill="#46506a")
    label(271, 67.3, "BERTH 0", "L4", None, size=15)
    s.text(*P(272, 33.4), "on no chart; door shut in FRONTLINE", size=10.5, anchor="middle", fill="#46506a")
    s.text(*P(141.5, 51.2), "BERTH 2 APRON", size=12.5, weight="bold", anchor="middle", fill="#46506a")
    s.text(*P(161.6, 41.8), "STS WEST", size=10.5, weight="bold", anchor="middle", fill="#2a5f96")
    s.text(*P(214.4, 41.6), "STS EAST", size=10.5, weight="bold", anchor="middle", fill="#2a5f96")
    s.text(*P(109.3, 62.9), "EMPTIES", size=10, weight="bold", anchor="middle", fill="#46506a")
    s.text(*P(240, 53.7), "turning circle", size=10.5, italic=True, anchor="middle", fill="#a04a08")
    s.text(*P(30, -9.4), "trucks: port run", size=10.5, italic=True, anchor="middle", fill="#a04a08")
    # nests, extracts, drops
    for (nid, x, y, dx, dy) in [("N1", 56.5, -3, 14, -4), ("N2", 127, 36, -11, -3), ("N3", 161.6, 47, 12, 10), ("N4", 138.3, 78, 9, -6)]:
        cx, cy = P(x, y)
        s.text(cx + dx, cy + dy, nid, size=13.5, fill="#8a4a00", weight="bold", anchor="middle")
    for (n, x, y, lab, side) in EXTRACTS:
        cx, cy = P(x, y)
        if n == 1:
            s.text(cx, cy - 15, lab, size=11.5, fill="#0e5a2d", weight="bold", anchor="middle")
        elif n == 2:
            s.text(cx + 2, cy + 23, lab, size=11.5, fill="#0e5a2d", weight="bold", anchor="middle")
        elif n == 3:
            s.text(cx - 2, cy + 23, lab, size=11.5, fill="#0e5a2d", weight="bold", anchor="middle")
        else:
            s.text(cx, cy + 25, "X4 BERTH 0 lift", size=11.5, fill="#0e5a2d", weight="bold", anchor="middle")
            s.text(cx, cy + 38, "(DEEP SEAL)", size=11, fill="#0e5a2d", weight="bold", anchor="middle")
    for (did, name, side, a, b, c, d) in DROPS:
        col = "#1e4fa0" if side == "W" else "#5a2a8a"
        cx, cy = P((a + c) / 2, d)
        if did == "D5":
            s.text(P(c, 0)[0] + 5, P(0, (b + d) / 2)[1] + 4, "D5", size=12, fill=col, weight="bold", anchor="start")
        elif did == "D3":
            s.text(P(c, 0)[0] + 4, P(0, 45.5)[1], "D3", size=12, fill=col, weight="bold", anchor="start")
        elif did == "D2":
            s.text(P(c, 0)[0] + 4, P(0, -53)[1], "D2", size=12, fill=col, weight="bold", anchor="start")
        else:
            s.text(cx, P(0, b)[1] + 13, did, size=12, fill=col, weight="bold", anchor="middle")
    s.text(*P(-19.5, -20.6), "to town", size=11, italic=True, anchor="middle", fill="#46506a")
    s.text(*P(177, -20.4), "to Terminal 2 (shut)", size=11, italic=True, anchor="middle", fill="#46506a")
    s.text(*P(52.5, -65.6), "path to town", size=10.5, italic=True, anchor="middle", fill="#46506a")
    s.text(*P(60, 68.5), "the bay (sea haar comes in from here)", size=13, italic=True, anchor="middle", fill="#3d7fa3")
    s.add('</g>')
    # frame, ticks
    s.add('<rect x="%d" y="%d" width="%.1f" height="%.1f" fill="none" stroke="%s" stroke-width="1.5"/>' % (OX, OY, MW, MH, INK))
    for x in range(0, 281, 40):
        px, py = P(x, Y0)
        s.text(px, py + 18, str(x), size=11.5, fill="#6b7386", anchor="middle", halo=False)
    for y in range(-40, 81, 40):
        px, py = P(X0, y)
        s.text(px - 8, py + 4, str(y), size=11.5, fill="#6b7386", anchor="end", halo=False)
    legend(s)
    s.save(os.path.join(OUT, "story_plan.svg"), DEFS)
    print("wrote story_plan.svg", CW, CH)

def legend(s):
    x0, y0, w, h = PX, OY, CW - PX - 14, MH
    s.add('<rect x="%d" y="%d" width="%d" height="%.1f" fill="#f7f8fa" stroke="#d6dae2" stroke-width="1.5"/>' % (x0, y0, w, h))
    s.text(x0 + 14, y0 + 26, "LEGEND", size=18, weight="bold", halo=False)
    # north arrow
    nx, ny = x0 + w - 30, y0 + 20
    s.add('<polygon points="%d,%d %d,%d %d,%d %d,%d" fill="%s"/>' % (nx, ny, nx + 9, ny + 30, nx, ny + 23, nx - 9, ny + 30, INK))
    s.text(nx, ny + 46, "N", size=14, weight="bold", anchor="middle", halo=False)
    col_w = (w - 28) / 2
    rows = [
        ("line", ("#3a3f4b", 1.5, "7 3"), "Perimeter fence (2.4 m mesh)", "red box: a gate"),
        ("line", ("#3b2a1a", 4.2, ""), "Blocks ground views", "shed walls, stacks 3-4 high, the hull"),
        ("line", ("#e2660f", 1.8, "9 5"), "Trucks: the port run, depot run", "CAIRN's loop; lanes stay clear"),
        ("line", ("#b0308a", 1.5, "9 3 2 3"), "Power: intake to substations", "dotted: the cable on no drawing"),
        ("line", ("#c2203b", 1.6, "8 5"), "Deliberate long lane, its length", None),
        ("line", ("#187a3d", 1.6, "2 5"), "Main route from a drop (raid)", None),
        ("box", ("url(#open)", "#7f95bd"), "Open on purpose (truck lanes)", "cover there is a truck"),
        ("post", None, "FRONTLINE post P1-P5 (kept)", None),
        ("nest", None, "Sniper nest N1-N4, view cone", "each a place: way up, blind side"),
        ("small", None, "Small point of interest 1-20", "list below"),
        ("ext", None, "Extract X1-X4 (beam pad)", "X4 needs DEEP SEAL"),
        ("drop", "#2f6fd0", "Drop zone, west side D1-D3", None),
        ("drop", "#7a3db0", "Drop zone, east side D4-D5", None),
        ("boss", None, "THE STEVEDORE's haunts", None),
        ("fire", None, "Fire main hydrant (quay)", None),
        ("tier", None, "Loot tier badge L1-L4", None),
    ]
    for i, (kind, a, text, sub) in enumerate(rows):
        cx = x0 + 14 + (i % 2) * col_w
        cy = y0 + 54 + (i // 2) * 34
        if kind == "line":
            s.add('<line x1="%d" y1="%d" x2="%d" y2="%d" stroke="%s" stroke-width="%s" stroke-dasharray="%s"/>' % (cx, cy, cx + 34, cy, a[0], a[1], a[2]))
        elif kind == "box":
            s.add('<rect x="%d" y="%d" width="34" height="14" fill="%s" stroke="%s" stroke-width="1"/>' % (cx, cy - 7, a[0], a[1]))
        elif kind == "post":
            s.add('<circle cx="%d" cy="%d" r="9" fill="#f2b632" fill-opacity="0.3" stroke="#8a5a00" stroke-width="1.6" stroke-dasharray="5 3"/>' % (cx + 17, cy))
        elif kind == "nest":
            s.add('<polygon points="%d,%d %d,%d %d,%d %d,%d" fill="#d98a1a" stroke="%s" stroke-width="1.3"/>' % (cx + 9, cy - 8, cx + 17, cy, cx + 9, cy + 8, cx + 1, cy, INK))
            s.add('<path d="M%d %d L%d %d L%d %d Z" fill="#e9a23b" fill-opacity="0.3" stroke="#e9a23b" stroke-dasharray="4 3"/>' % (cx + 17, cy, cx + 36, cy - 8, cx + 36, cy + 8))
        elif kind == "small":
            s.add('<circle cx="%d" cy="%d" r="8.6" fill="#fff" stroke="#7a2e12" stroke-width="1.8"/>' % (cx + 17, cy))
            s.text(cx + 17, cy + 4, "7", size=11, fill="#7a2e12", weight="bold", anchor="middle", halo=False)
        elif kind == "ext":
            s.add('<circle cx="%d" cy="%d" r="10" fill="#1f9d55" stroke="#0e5a2d" stroke-width="2"/>' % (cx + 17, cy))
        elif kind == "drop":
            s.add('<rect x="%d" y="%d" width="34" height="14" fill="%s" fill-opacity="0.28" stroke="%s"/>' % (cx, cy - 7, a, a))
            s.add('<polygon points="%d,%d %d,%d %d,%d" fill="%s" stroke="%s"/>' % (cx + 17, cy - 6, cx + 11, cy + 5, cx + 23, cy + 5, a, INK))
        elif kind == "boss":
            s.add('<polygon points="%s" fill="#c2203b" stroke="%s" stroke-width="1.2"/>' % (
                " ".join("%.1f,%.1f" % (cx + 17 + 9 * math.cos(math.radians(60 * k + 30)), cy + 9 * math.sin(math.radians(60 * k + 30))) for k in range(6)), INK))
        elif kind == "fire":
            s.add('<circle cx="%d" cy="%d" r="3" fill="#c2203b"/>' % (cx + 17, cy))
        elif kind == "tier":
            for k, t in enumerate(("L1", "L4")):
                s.add('<rect x="%d" y="%d" width="16" height="14" rx="3" fill="%s"/>' % (cx + k * 18, cy - 7, TIER[t]))
        s.text(cx + 46, cy + (0 if sub else 4), text, size=12.5, halo=False)
        if sub:
            s.text(cx + 46, cy + 13, sub, size=10.5, fill="#6b7386", halo=False)
    y = y0 + 54 + 8 * 34 + 14
    def head(t):
        nonlocal y
        s.text(x0 + 14, y, t, size=14, weight="bold", halo=False)
        y += 19
    def para(lines, size=11.6, gap=15.5):
        nonlocal y
        for ln in lines:
            s.text(x0 + 14, y, ln, size=size, fill="#2c3446", halo=False)
            y += gap
        y += 8
    head("SNIPER NESTS (height; longest view in clear weather)")
    para(["N1 Gate roof, 6 m: the road both ways, 105 m east, 62 m west. Up: a jet from a booth's",
          "   roof. Blind: both sheds' fronts, the court. Counter: the gate office window, the yard crane.",
          "N2 Block B gantry beams, 13 m: the block, the apron's west end, the yard's east third. 60 m.",
          "   It travels. Up: a jet from a 4-high stack. Blind: the east strip behind the Cold Row.",
          "N3 Quay crane walkways, 13.6 m: across the deck, along the quay lane. 62 m. Up: the stair",
          "   tower (loud). Blind: right under its own deck. Counter: the stern decks, the gantry beams.",
          "N4 Stern decks, 14.8 and 17.6 m: east down the deck, 88 m. Up: outside stairs, the corridor.",
          "   Blind: astern, the hull's foot, the well. Counter: the STS West walkway, the lashing bridges."])
    head("SMALL POINTS OF INTEREST (one every 25-35 m of open ground)")
    half = (len(SMALL) + 1) // 2
    yy = y
    for i, (n, _, _, name) in enumerate(SMALL):
        cx = x0 + 14 + (i // half) * col_w
        cy = yy + (i % half) * 15.5
        s.text(cx, cy, "%d %s" % (n, name), size=11.6, fill="#2c3446", halo=False)
    y = yy + half * 15.5 + 10
    head("HOW FAR YOU SEE")
    para(["CLEAR 220 m (haze beyond), SEA HAAR 55 m at the quay to 90 m at the road, SQUALL 85 m,",
          "NIGHT SHIFT lit pools 35-60 m. In clear weather the sheds (9-12 m), the stacks (to 10.4 m)",
          "and the hull (12 m) wall each strip: no place on the ground sees out of its own strip. Only",
          "N3 sees an always-open extract (X2, right below it)."])
    head("WHAT GOES, WHAT CHANGES")
    para(["The mirrored street props (second bus shelter, evenly spaced barriers); the hatch covers on",
          "the crane rails (to the Backreach); the sheds as twins (same shells, different insides);",
          "the bare 21 m east road (Box Clinic, Cold Row, charger bay). Posts, routes and trucks stay."])
    # scale
    sy = y0 + h - 44
    s.text(x0 + 14, sy - 14, "SCALE", size=14, weight="bold", halo=False)
    bx = x0 + 14
    for k in range(4):
        s.add('<rect x="%.1f" y="%d" width="%.1f" height="8" fill="%s" stroke="%s" stroke-width="1"/>'
              % (bx + k * 20 * S, sy, 20 * S, INK if k % 2 == 0 else "#ffffff", INK))
    for k in range(5):
        s.text(bx + k * 20 * S, sy + 24, "%d%s" % (k * 20, " m" if k == 4 else ""), size=11.5, anchor="middle", halo=False)

def before_after():
    from PIL import Image, ImageDraw, ImageFont
    top = Image.open(os.path.join(OUT, "..", "..", "..", "art", "mocks", "maps", "harbour_front", "capture", "harbour_front",
                                  "top.png")).convert("RGB")
    plan_png = Image.open(os.path.join(OUT, "story_plan.png")).convert("RGB")
    # top.png: an ortho 289 m wide, centred on (120.5, 17.5), north up. Crop the plan to the same window.
    tw, th = top.size
    mpp = 289.0 / tw
    ax0, ax1 = 120.5 - 144.5, 120.5 + 144.5
    ay0, ay1 = 17.5 - th * mpp / 2, 17.5 + th * mpp / 2
    p0, p1 = P(max(ax0, X0), min(ay1, Y1)), P(min(ax1, X1), max(ay0, Y0))
    crop = plan_png.crop((int(p0[0]), int(p0[1]), int(p1[0]), int(p1[1])))
    # and the capture to the same window
    t = top.crop((int((max(ax0, X0) - ax0) / mpp), int((ay1 - min(ay1, Y1)) / mpp), int((min(ax1, X1) - ax0) / mpp),
                  int((ay1 - max(ay0, Y0)) / mpp)))
    Wd = 1500
    a = t.resize((Wd, int(t.height * Wd / t.width)), Image.LANCZOS)
    b = crop.resize((Wd, int(crop.height * Wd / crop.width)), Image.LANCZOS)
    pad, head = 24, 86
    sheet = Image.new("RGB", (Wd * 2 + pad * 3, max(a.height, b.height) + head + pad), "#ffffff")
    d = ImageDraw.Draw(sheet)
    try:
        f1 = ImageFont.truetype("segoeuib.ttf", 34); f2 = ImageFont.truetype("segoeui.ttf", 19)
    except OSError:
        f1 = f2 = ImageFont.load_default()
    d.text((pad, 10), "TODAY (in-game, from above)", font=f1, fill="#1d2433")
    d.text((pad, 52), "twin sheds, mirrored street props, hatch covers on the crane rails, a bare east road, nothing where people worked",
           font=f2, fill="#46506a")
    d.text((Wd + pad * 2, 10), "THE STORY LAYOUT (plan, to approve)", font=f1, fill="#1d2433")
    d.text((Wd + pad * 2, 52), "the same port with its reasons: gate, customs, staff side, gear yard, cold row; same window and scale (BERTH 0 is off the right edge: story_plan.png)",
           font=f2, fill="#46506a")
    sheet.paste(a, (pad, head)); sheet.paste(b, (Wd + pad * 2, head))
    sheet.save(os.path.join(OUT, "story_before_after.png"))
    print("wrote story_before_after.png", sheet.size)

if __name__ == "__main__":
    if "--before-after" in sys.argv:
        before_after()
    else:
        plan()
