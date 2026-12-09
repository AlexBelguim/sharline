"""LANTERN REEF (design/maps/deep_city): the story layout plan (DIRECTION_LOG 66-69).

Draws ../story_plan.svg and ../story_plan.png from the same primitives (no SVG renderer needed: the PNG is drawn
with PIL), builds ../story_before_after.png from today's top-down capture, and prints the air-stop legs of the
outside routes as a markdown table (STORY_LAYOUT.md section 5).

Design frame as make_plan.py: x east, y north, z up, metres, origin at the south-west corner. The city's own numbers
(domes, tubes, buildings) are today's, from game/crates/maps/lantern_reef/sim/src/layout.rs.

Run:  python make_story_plan.py
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
REPO = os.path.abspath(os.path.join(OUT, "..", "..", ".."))
CAPTURE = os.path.join(REPO, "art", "mocks", "maps", "lantern_reef", "capture", "plan.png")

W, H = 600, 480  # metres
S = 2.8  # px per metre
MX, MY = 46, 104  # map origin on the sheet (top-left)
CW, CH = 2230, 1500  # sheet size
SS = 2  # PNG supersampling

SEAL_S, SEAL_HP, WET = 8.0, 3.0, 4.2  # DIRECTION_LOG 60's numbers and the wet sprint speed

# ------------------------------------------------------------------------------------------- today's city (kept)
DOMES = {"commons": (300, 240, 50), "greenhouse": (160, 300, 38),
         "B1": (420, 298, 13), "B2": (448, 330, 12), "B3": (476, 296, 11),
         "B4": (486, 354, 12), "B5": (446, 372, 11), "B6": (514, 326, 13)}
NODES = [(300, 302), (362, 240), (300, 178), (238, 240), (392, 410)]
BOXES = {"archive": (265, 392, 335, 428), "wetdock": (260, 67, 340, 103), "drydock": (120, 70, 200, 102),
         "ventworks": (420, 85, 500, 150), "capsules": (530, 337, 556, 353)}
TUBES = [([(300, 290), (300, 392)], 6), ([(350, 240), (362, 240), (411, 289)], 6), ([(300, 190), (300, 103)], 6),
         ([(250, 240), (238, 240), (190, 277)], 6), ([(335, 410), (392, 410), (437, 378)], 5),
         ([(260, 86), (200, 86)], 6), ([(340, 90), (420, 90)], 5),
         ([(420, 298), (448, 330)], 4), ([(420, 298), (476, 296)], 4), ([(448, 330), (486, 354)], 4),
         ([(448, 330), (446, 372)], 4), ([(476, 296), (514, 326)], 4), ([(486, 354), (514, 326)], 4),
         ([(514, 326), (531, 340)], 4)]
PORCHES = [(122, 300), (160, 338), (264.6, 275.4), (335.4, 275.4), (264.6, 204.6), (335.4, 204.6), (265, 402),
           (486, 366), (476, 285), (502, 122), (460, 85), (392, 397)]
PENS = [(198, 402), (214, 420), (232, 402), (198, 436), (232, 436), (250, 420)]
VENTS = [(515, 92), (542, 138), (520, 186), (563, 72), (566, 172)]
BOMMIES = [(110, 200, 9), (225, 165, 7), (380, 200, 8), (400, 430, 10), (520, 420, 12), (120, 150, 6),
           (90, 340, 8), (560, 440, 9), (230, 470, 10), (470, 225, 7), (210, 370, 6)]
PILLARS = [(512, 70), (530, 108), (548, 84), (524, 150), (556, 190), (538, 170), (506, 196), (570, 120), (545, 62)]
SPAWNS = {"S1": (12, 372, 52, 428, "n"), "S2": (305, 456, 365, 472, "n"), "S3": (556, 282, 576, 336, "n"),
          "S4": (12, 28, 52, 92, "s"), "S5": (215, 8, 275, 28, "s"), "S6": (550, 100, 576, 160, "s")}
EXTRACTS = {"X1": (300, 240, "Glass Lift"), "X2": (300, 85, "The Mule"), "X3/X7": (175, 86, "Dry Dock ring"),
            "X4": (543, 345, "Capsule Bay"), "X5": (150, 462, "North Bell"), "X6": (430, 22, "South Bell")}
CURTAINS = [((250, 112), (250, 160)), ((372, 112), (372, 133)), ((340, 46), (480, 46))]

# ------------------------------------------------------------------------------------------- the story layer
MAJORS = [  # (letter, label x, y, name)
    ("A", 300, 262, "THE COMMONS"), ("B", 160, 318, "THE GREENHOUSE"), ("C", 300, 418, "THE ARCHIVE"),
    ("D", 462, 352, "THE BUBBLES"), ("E", 460, 122, "THE VENTWORKS"), ("F", 300, 98, "THE WET DOCK"),
    ("G", 160, 96, "THE DRY DOCK"), ("H", 300, 214, "THE UNDERCROFT (below)"), ("I", 505, 272, "THE KITTIWAKE"),
    ("J", 224, 452, "THE PENS"), ("K", 44, 240, "THE KELP ROWS"), ("L", 480, 162, "FIRST CAMP"),
    ("M", 222, 36, "THE CRAWLER PARK"),
]
SMALL = [  # (n, x, y, name, holds air)
    (1, 100, 74, "Laydown Yard: the Squatters' Ring", True),
    (2, 160, 46, "The Sphere on the Slip", True),
    (3, 100, 140, "Baling Station (tally bell)", True),
    (4, 84, 196, "West Gate (gate bell)", True),
    (5, 102, 250, "Bogged harvester (dry cab)", True),
    (6, 108, 344, "Mower Dock", True),
    (7, 74, 398, "Net Winch House, the tear in the net", True),
    (8, 204, 384, "Net Loft Bell", True),
    (9, 258, 438, "Torn pen and the tipped feed silo", False),
    (10, 200, 448, "Reef Light (nest N1), the reef hoist", True),
    (11, 138, 468, "North Bell: the last passenger", False),
    (12, 290, 436, "Specimen Hoist", True),
    (13, 348, 432, "Picnic Bell, east Reef Stair", True),
    (14, 440, 398, "Trailhead Hood, the school's coral garden", True),
    (15, 527, 322, "Glazier's caisson", True),
    (16, 572, 250, "Torn edge rail, the scar and the spill", False),
    (17, 566, 212, "Cable House: LISLE DEEP", False),
    (18, 402, 198, "The pane sled", False),
    (19, 374, 110, "Pipe crawler and its welding tent", True),
    (20, 300, 137, "Valve Yard", False),
    (21, 510, 68, "Brine outfall fan", False),
    (22, 402, 54, "Capsized tender, the Anchorage", True),
    (23, 336, 46, "Blow-off hood (curtain manifold)", True),
    (24, 282, 38, "Dredger (dry cab), Channel Bridge", True),
    (25, 300, 5, "South Gate: leading lights, boom net", False),
    (26, 242, 298, "Intake houses (four, each different)", False),
    (27, 331, 271, "Washer's Cradle on the Crown Walk (nest N4)", False),
]
INTAKES = [(242, 298), (358, 298), (242, 182), (358, 182)]
EXTRA_AIR = [(553, 270, "bow cabin"), (506, 232, "salvage tent"), (480, 178, "First Camp"), (218, 54, "crib")]

ROUND_USED = [(460, 85), (402, 54), (336, 46), (300, 48), (282, 38), (218, 54), (160, 46), (128, 60),
              (100, 74)]
ROUND_OLD = [(100, 74), (100, 140), (84, 196), (102, 250), (122, 300), (130, 332), (160, 338), (204, 384),
             (265, 402), (262, 432), (290, 436), (348, 432), (380, 412), (392, 397), (440, 398), (486, 366),
             (506, 348), (526, 336), (527, 322), (553, 270), (506, 232), (480, 178), (505, 153), (502, 122)]
INNER = [(300, 330), (364, 304), (386, 264), (372, 226), (362, 196), (358, 182), (330, 150), (300, 138),
         (270, 150), (242, 182), (222, 200), (214, 258), (242, 298), (268, 322), (300, 330)]
SPURS = [  # (points, used?)
    ([(204, 384), (192, 418), (200, 448), (150, 462)], False),  # the bell path up the Reef Stair (west)
    ([(74, 398), (108, 344), (122, 300)], False), ([(108, 344), (160, 338)], False),
    ([(402, 54), (430, 22)], True), ([(476, 285), (506, 232)], False),
    ([(480, 178), (402, 198), (362, 196)], False), ([(348, 432), (352, 446)], False),
    ([(84, 196), (0, 196)], False), ([(62, 70), (100, 74)], False), ([(218, 54), (230, 86), (230, 135)], True),
    ([(374, 135), (374, 110)], True), ([(264.6, 275.4), (242, 298)], True), ([(335.4, 275.4), (358, 298)], True),
    ([(264.6, 204.6), (242, 182)], True), ([(335.4, 204.6), (358, 182)], True),
]
PIPE_ROAD = [(420, 135), (380, 135), (380, 143), (364, 143), (364, 135), (263, 135), (263, 143), (247, 143),
             (247, 135), (215, 135), (200, 102)]
CABLE = [(500, 150), (536, 196), (566, 212), (578, 214)]
OUTFALL = [(490, 85), (508, 68)]
FEED_LINE = [(160, 338), (204, 384), (214, 402)]
FENCE = [(62, 8), (62, 112), (88, 122), (88, 262)]
NET = [(88, 262), (66, 330), (74, 404), (120, 442)]
BUOYS = [(62, 6), (288, 6)], [(312, 6), (577, 6)]
RAIL = [(577, 8), (577, 238)], [(577, 262), (577, 440)]
BERMS = [  # scour berms under the tubes; the gaps are the underpasses
    [(300, 312), (300, 324)], [(300, 336), (300, 388)], [(300, 108), (300, 130)], [(300, 144), (300, 168)],
    [(231, 245), (219, 254)], [(209, 262), (193, 274)], [(369, 247), (381, 259)], [(391, 269), (408, 286)],
    [(338, 410), (374, 410)], [(386, 410), (392, 410), (436, 379)], [(202, 86), (224, 86)], [(236, 86), (258, 86)],
    [(342, 90), (368, 90)], [(380, 90), (418, 90)],
]
NESTS = [  # (id, x, y, bearing deg clockwise from north, half angle, range m, name)
    ("N1", 200, 448, 125, 35, 58, "Reef Light"), ("N2", 300, 66, 180, 28, 60, "Pilot Cab"),
    ("N3", 538, 250, 270, 35, 58, "Kittiwake's sail"), ("N4", 331, 271, 45, 45, 60, "Washer's Cradle"),
    ("N5", 300, 285, 180, 30, 46, "Warden's Box (dry)"),
]
LANES = [  # designed long lanes: (a, b, label, label dx, dy)
    ((300, 6), (300, 64), "75", 8, 0), ((266, 131), (360, 131), "60", 0, -4), ((36, 118), (36, 186), "60", 6, 0),
    ((300, 296), (300, 356), "60 dry", 8, 0), ((128, 80), (196, 80), "80 drained", 0, -4),
    ((266, 98), (334, 98), "80 dry", 0, 9), ((426, 144), (494, 144), "70 dry", 0, -4),
    ((270, 398), (330, 398), "60 dry", 0, -4),
]
OPEN = [  # (polygon, label x, y, text)
    ([(322, 10), (560, 10), (560, 42), (322, 42)], 470, 30, "OPEN: THE ANCHORAGE  (view 75)"),
    ([(498, 258), (574, 258), (574, 304), (530, 304), (498, 280)], 0, 0, ""),
    ([(90, 262), (120, 262), (120, 300), (116, 336), (92, 336)], 0, 0, ""),
]
VIEWS = [  # longest view per zone in clear water, metres
    (40, 152, "rows 60 / 18"), (106, 286, "55"), (224, 412, "30"), (120, 456, "60"), (462, 318, "35"),
    (540, 128, "30"), (112, 96, "30"), (268, 232, "45"), (338, 166, "45"), (428, 250, "45"),
    (228, 350, "45"), (420, 440, "50"), (170, 20, "55"),
]
SILT = [(360, 380, 22, 11), (366, 162, 18, 9), (452, 430, 26, 8), (336, 22, 16, 9)]
SHELL = [(180, 410, 9, 12), (468, 268, 16, 7)]


# ------------------------------------------------------------------------------------------- the two backends
def P(x, y):
    return (MX + x * S, MY + (H - y) * S)


def hexrgb(c):
    c = c.lstrip("#")
    return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))


def font(size, bold):
    name = "segoeuib.ttf" if bold else "segoeui.ttf"
    try:
        return ImageFont.truetype(os.path.join("C:/Windows/Fonts", name), int(round(size * SS)))
    except OSError:
        return ImageFont.truetype("DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf", int(round(size * SS)))


def dashes(pts, on, off):
    """Cut a polyline into dashes."""
    out, draw, left = [], True, on
    cur = [pts[0]]
    for a, b in zip(pts, pts[1:]):
        seg = math.dist(a, b)
        pos = 0.0
        while seg - pos > 1e-6:
            step = min(left, seg - pos)
            pos += step
            left -= step
            t = pos / seg
            p = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            cur.append(p)
            if left <= 1e-6:
                if draw:
                    out.append(cur)
                draw = not draw
                left = on if draw else off
                cur = [p]
    if draw and len(cur) > 1:
        out.append(cur)
    return out


class Sheet:
    """Sheet-pixel primitives, written to SVG text and drawn with PIL at once."""

    def __init__(self):
        self.svg = []
        self.img = Image.new("RGB", (CW * SS, CH * SS), hexrgb("#FBFAF6"))
        self.d = ImageDraw.Draw(self.img)

    # --- helpers
    def _layer(self, pts, pad, alpha, fn):
        xs = [p[0] * SS for p in pts]
        ys = [p[1] * SS for p in pts]
        x0, y0 = int(min(xs) - pad * SS) - 2, int(min(ys) - pad * SS) - 2
        x1, y1 = int(max(xs) + pad * SS) + 3, int(max(ys) + pad * SS) + 3
        x0, y0 = max(x0, 0), max(y0, 0)
        x1, y1 = min(x1, CW * SS), min(y1, CH * SS)
        if x1 <= x0 or y1 <= y0:
            return
        lay = Image.new("RGBA", (x1 - x0, y1 - y0), (0, 0, 0, 0))
        fn(ImageDraw.Draw(lay), [((p[0] * SS) - x0, (p[1] * SS) - y0) for p in pts], int(round(alpha * 255)))
        base = self.img.crop((x0, y0, x1, y1)).convert("RGBA")
        self.img.paste(Image.alpha_composite(base, lay).convert("RGB"), (x0, y0))
        self.d = ImageDraw.Draw(self.img)

    @staticmethod
    def _pts(pts):
        return " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)

    # --- primitives
    def poly(self, pts, fill=None, stroke=None, sw=1.0, alpha=1.0):
        st = f' stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"' if stroke else ""
        op = f' opacity="{alpha}"' if alpha < 1 else ""
        self.svg.append(f'<polygon points="{self._pts(pts)}" fill="{fill or "none"}"{st}{op}/>')

        def fn(d, q, a):
            if fill:
                d.polygon(q, fill=hexrgb(fill) + (a,))
            if stroke:
                d.line(q + [q[0]], fill=hexrgb(stroke) + (a,), width=max(1, int(round(sw * SS))), joint="curve")

        self._layer(pts, sw, alpha, fn)

    def line(self, pts, stroke, sw=1.0, dash=None, alpha=1.0, cap="round"):
        da = f' stroke-dasharray="{dash[0]} {dash[1]}"' if dash else ""
        op = f' opacity="{alpha}"' if alpha < 1 else ""
        self.svg.append(f'<polyline points="{self._pts(pts)}" fill="none" stroke="{stroke}" stroke-width="{sw}" '
                        f'stroke-linecap="{cap}" stroke-linejoin="round"{da}{op}/>')
        parts = dashes(pts, *dash) if dash else [pts]
        wpx = max(1, int(round(sw * SS)))

        def fn(d, q, a):
            i = 0
            for part in parts:
                seg = q[i:i + len(part)]
                i += len(part)
                d.line(seg, fill=hexrgb(stroke) + (a,), width=wpx, joint="curve")
                if cap == "round" and wpx > 2:
                    for (x, y) in (seg[0], seg[-1]):
                        d.ellipse((x - wpx / 2, y - wpx / 2, x + wpx / 2, y + wpx / 2), fill=hexrgb(stroke) + (a,))

        self._layer([p for part in parts for p in part], sw, alpha, fn)

    def circle(self, c, r, fill=None, stroke=None, sw=1.0, alpha=1.0, dash=None):
        if dash:
            n = max(24, int(r * 1.2))
            ring = [(c[0] + r * math.cos(2 * math.pi * i / n), c[1] + r * math.sin(2 * math.pi * i / n))
                    for i in range(n + 1)]
            if fill:
                self.poly(ring[:-1], fill=fill, alpha=alpha)
            self.line(ring, stroke, sw, dash=dash, alpha=alpha, cap="butt")
            return
        st = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        op = f' opacity="{alpha}"' if alpha < 1 else ""
        self.svg.append(f'<circle cx="{c[0]:.1f}" cy="{c[1]:.1f}" r="{r:.1f}" fill="{fill or "none"}"{st}{op}/>')

        def fn(d, q, a):
            (x, y) = q[0]
            rr = r * SS
            d.ellipse((x - rr, y - rr, x + rr, y + rr), fill=hexrgb(fill) + (a,) if fill else None,
                      outline=hexrgb(stroke) + (a,) if stroke else None, width=max(1, int(round(sw * SS))))

        self._layer([c], r + sw, alpha, fn)

    def text(self, p, s, size=13, bold=False, fill="#1d2433", anchor="middle", halo=True, italic=False):
        esc = s.replace("&", "&amp;").replace("<", "&lt;")
        hs = ' stroke="#FBFAF6" stroke-width="3" paint-order="stroke" stroke-linejoin="round"' if halo else ""
        it = ' font-style="italic"' if italic else ""
        self.svg.append(f'<text x="{p[0]:.1f}" y="{p[1]:.1f}" font-family="Segoe UI, Arial, sans-serif" '
                        f'font-size="{size}" font-weight="{"700" if bold else "400"}" fill="{fill}" '
                        f'text-anchor="{anchor}"{hs}{it}>{esc}</text>')
        an = {"middle": "ms", "start": "ls", "end": "rs"}[anchor]
        self.d.text((p[0] * SS, p[1] * SS), s, font=font(size, bold), fill=hexrgb(fill), anchor=an,
                    stroke_width=int(1.5 * SS) if halo else 0, stroke_fill=hexrgb("#FBFAF6"))

    def save(self, name):
        with open(os.path.join(OUT, name + ".svg"), "w", encoding="utf-8") as f:
            f.write(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {CW} {CH}" width="{CW}" height="{CH}">\n'
                    f'<rect width="{CW}" height="{CH}" fill="#FBFAF6"/>\n' + "\n".join(self.svg) + "\n</svg>\n")
        self.img.resize((CW, CH), Image.LANCZOS).save(os.path.join(OUT, name + ".png"), optimize=True)


# ------------------------------------------------------------------------------------------- drawing
INK = "#1d2433"


def rect_pts(x0, y0, x1, y1):
    return [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]


def ell_pts(x, y, rx, ry, n=28):
    return [P(x + rx * math.cos(2 * math.pi * i / n), y + ry * math.sin(2 * math.pi * i / n)) for i in range(n)]


def cone_pts(x, y, bearing, half, rng, n=14):
    pts = [P(x, y)]
    for i in range(n + 1):
        a = math.radians(bearing - half + 2 * half * i / n)
        pts.append(P(x + rng * math.sin(a), y + rng * math.cos(a)))
    return pts


def draw_plan():
    c = Sheet()
    mp = lambda pts: [P(*p) for p in pts]  # noqa: E731
    # ---- title
    c.text((MX, 44), "LANTERN REEF (deep_city): story layout plan, proposal v0.1", 30, True, anchor="start", halo=False)
    c.text((MX, 74), "DIRECTION_LOG 66-69: every thing has a reason. The city (pale) is today's; the story layer "
                     "(strong colours) is new. x east, y north, metres. 600 x 480 m.", 15, anchor="start", halo=False)
    # ---- ground
    c.poly(rect_pts(0, 0, W, H), fill="#F3E7C6")
    reef = [(0, 480)] + [(x, 440 + 5 * math.sin(x / 37.0) + 3 * math.sin(x / 11.0)) for x in range(0, 579, 6)] + [(578, 480)]
    c.poly(mp(reef), fill="#F4CFC6")
    c.poly(rect_pts(0, 0, 58, 440), fill="#CFE6B4")  # wild kelp
    c.poly(rect_pts(6, 112, 86, 268), fill="#B5DB98")  # the farmed rows
    for x in range(12, 86, 12):
        c.line(mp([(x, 114), (x, 266)]), "#5E9A4C", 1.4, dash=(7, 3), cap="butt")
    c.poly(mp([(500, 60), (578, 60), (578, 205), (520, 205), (500, 150)]), fill="#E6D6BE")
    c.poly(rect_pts(578, 0, W, H), fill="#3E86B5")
    c.poly(rect_pts(590, 0, W, H), fill="#2C6C99")
    c.poly(rect_pts(290, 0, 310, 79), fill="#8CC3DC", stroke="#4A8FB0", sw=1)
    for (x0, x1) in ((281, 288), (312, 319)):  # the dredge spoil banks, cut at the bridge
        c.poly(rect_pts(x0, 8, x1, 42), fill="#C9B48A", stroke="#8F7A52", sw=0.8)
        c.poly(rect_pts(x0, 54, x1, 64), fill="#C9B48A", stroke="#8F7A52", sw=0.8)
    for (x, y, rx, ry) in SILT:
        c.poly(ell_pts(x, y, rx, ry), fill="#D9D2C2", stroke="#A79F8C", sw=0.8, alpha=0.9)
    for (x, y, rx, ry) in SHELL:
        c.poly(ell_pts(x, y, rx, ry), fill="#EFE9E1", stroke="#B8A9A0", sw=0.8, alpha=0.9)
    for i in range(26):  # sand waves across the Set on the south flats and the wreck shelf (natural scatter)
        x, y = 330 + (i * 37) % 230, 12 + (i * 13) % 28
        c.line(mp([(x, y), (x + 9, y + 5)]), "#D8C493", 1.2)
    for i in range(9):
        x, y = 502 + (i * 23) % 66, 262 + (i * 11) % 40
        c.line(mp([(x, y), (x + 9, y + 5)]), "#D8C493", 1.2)
    for (x, y, r) in BOMMIES:
        c.circle(P(x, y), r * S, fill="#F2B8AE", stroke="#C9877C", sw=1)
    for (x, y) in PILLARS:
        c.circle(P(x, y), 3.2 * S, fill="#8D8176", stroke="#5E554D", sw=0.8)
    for (x, y) in VENTS:
        c.circle(P(x, y), 4 * S, fill="#FBFAF6", stroke="#D0486E", sw=1.6)
    # ---- open zones (open on purpose)
    for (poly, lx, ly, t) in OPEN:
        c.poly(mp(poly), fill="#FFFFFF", stroke="#B89B4A", sw=1.2, alpha=0.35)
        if t:
            c.text(P(lx, ly), t, 11.5, True, fill="#8A6A12")
    c.text(P(530, 297), "OPEN: WRECK SHELF (view 60)", 10, True, fill="#8A6A12")
    c.text(P(105, 316), "OPEN:", 10, True, fill="#8A6A12")
    c.text(P(105, 308), "MOWN STRIP", 10, True, fill="#8A6A12")
    # ---- nest view cones (under everything built)
    for (nid, x, y, b, half, rng, name) in NESTS:
        c.poly(cone_pts(x, y, b, half, rng), fill="#D8342B", stroke="#B3261E", sw=1, alpha=0.2)
    # ---- the Undercroft and its gates
    c.circle(P(300, 240), 62 * S, stroke="#7A63B8", sw=4, alpha=0.55, dash=(9, 6))
    # ---- perimeter
    c.line(mp(FENCE), "#5B4BA8", 2.2, dash=(10, 4, ), cap="butt")
    for i in range(0, 5):
        pass
    for pts in (FENCE,):
        for part in dashes(pts, 58, 0.01):
            c.circle(P(*part[0]), 3.0, fill="#5B4BA8")
    c.line(mp(NET), "#2F8F5B", 2.6, dash=(3, 3), cap="butt")
    for seg in BUOYS:
        c.line(mp(list(seg)), "#C0392B", 1.6, dash=(2, 9), cap="round")
    for seg in RAIL:
        c.line(mp(list(seg)), "#444B57", 1.8, dash=(6, 3), cap="butt")
    # ---- roads and tracks
    for pts, used in SPURS:
        c.line(mp(pts), "#C8782A" if used else "#B59B6B", 2.0, dash=None if used else (7, 5), cap="butt")
    c.line(mp(ROUND_OLD), "#B59B6B", 4.2, dash=(10, 6), cap="butt")
    c.line(mp(ROUND_USED), "#C8782A", 4.2)
    c.line(mp(INNER), "#C8782A", 2.6)
    # ---- utilities
    c.line(mp(PIPE_ROAD), "#6B4F33", 4.6)
    c.line(mp(PIPE_ROAD), "#D9B88A", 1.6)
    c.line(mp(OUTFALL), "#6B4F33", 3.4)
    c.line(mp(FEED_LINE), "#3F8E86", 1.6, dash=(5, 3), cap="butt")
    c.line(mp(CABLE), "#C2307A", 2.4, dash=(8, 3), cap="butt")
    for a, b in CURTAINS:
        c.line(mp([a, b]), "#D0486E", 2.2, dash=(1.5, 4))
    for berm in BERMS:
        for off in (-4.2, 4.2):
            (x0, y0), (x1, y1) = berm[0], berm[-1]
            L = math.dist((x0, y0), (x1, y1)) or 1
            nx, ny = -(y1 - y0) / L * off, (x1 - x0) / L * off
            c.line(mp([(x + nx, y + ny) for x, y in berm]), "#7A5C3A", 2.6, dash=(2.2, 3.2))
    # ---- today's city, pale
    c.circle(P(300, 240), 54 * S, fill="#DAD3C4", stroke="#8C8779", sw=1)
    for name, (x, y, r) in DOMES.items():
        c.circle(P(x, y), r * S, fill="#DDF1F3", stroke="#2E6F86", sw=2)
    for pts, w in TUBES:
        c.line(mp(pts), "#2E6F86", w * S + 2.4, cap="butt")
        c.line(mp(pts), "#DDF1F3", w * S - 0.6, cap="butt")
    for (x, y) in NODES:
        c.circle(P(x, y), 7 * S, fill="#DDF1F3", stroke="#2E6F86", sw=2)
    for name, (x0, y0, x1, y1) in BOXES.items():
        c.poly(rect_pts(x0, y0, x1, y1), fill="#E6E2D8", stroke="#3A3F4A", sw=2)
    c.poly(rect_pts(282, 79, 318, 91), fill="#8CC3DC", stroke="#4A8FB0", sw=1)
    c.poly(rect_pts(186, 78, 199.5, 94), fill="#F3E2C2", stroke="#3A3F4A", sw=1)
    c.poly(rect_pts(282, 402, 318, 422), fill="#D5D0EA", stroke="#6A5FA8", sw=1)
    c.circle(P(300, 240), 20 * S, fill="#A9D8E6", stroke="#2E6F86", sw=1)
    c.circle(P(300, 240), 8 * S, fill="#CFE6B4", stroke="#2E6F86", sw=1)
    c.circle(P(300, 240), 44 * S, stroke="#9AA3AE", sw=1.4, dash=(3, 4))  # the Crown Walk
    for (x, y) in PENS:
        c.circle(P(x, y), 6 * S, fill="#E3F1EC", stroke="#3F8E86", sw=1.4, dash=(4, 3))
    c.circle(P(198, 436), 6 * S, stroke="#D8342B", sw=1.6, dash=(2, 4))
    # the Kittiwake, bow north, and her scar and spill
    wk = [(542, 220), (536, 226), (541, 262), (554, 278), (560, 262), (556, 224), (550, 218)]
    c.line(mp([(578, 250), (556, 250)]), "#A08C6A", 7, dash=(3, 3), cap="butt")
    c.poly(mp(wk), fill="#D98C7E", stroke="#8C4A40", sw=2)
    for (x, y) in ((528, 256), (516, 262), (508, 250), (496, 258), (522, 244)):
        c.poly(rect_pts(x - 2.2, y - 1.4, x + 2.2, y + 1.4), fill="#F4D35E", stroke="#8A6A12", sw=0.8)
    # the Mule's berth, the Pelican, the slip rails, the yards
    c.poly(ell_pts(160, 86, 22, 6), fill="#F0A56B", stroke="#8C4A40", sw=1)
    c.line(mp([(158, 70), (158, 28)]), "#5E554D", 1.2)
    c.line(mp([(162, 70), (162, 28)]), "#5E554D", 1.2)
    c.poly(rect_pts(74, 58, 118, 108), fill="#E9DDBE", stroke="#8F7A52", sw=1.2, alpha=0.9)
    for (x, y) in ((82, 96), (92, 100), (84, 84), (108, 98), (110, 64), (88, 64)):
        c.line(mp([(x - 5, y - 2), (x, y + 2), (x + 5, y - 2)]), "#6B6F78", 2.2)
    c.poly(rect_pts(198, 40, 246, 64), fill="#E9DDBE", stroke="#8F7A52", sw=1.2, alpha=0.9)
    for (x, y) in ((206, 46), (234, 46), (240, 58)):
        c.poly(rect_pts(x - 3.5, y - 2, x + 3.5, y + 2), fill="#F2A541", stroke="#7A4E12", sw=0.9)
    c.poly(rect_pts(468, 172, 492, 184), fill="#F4D35E", stroke="#7A5C12", sw=1.6)  # First Camp's can
    c.circle(P(496, 190), 3.2 * S, fill="#F4D35E", stroke="#7A5C12", sw=1.2)
    c.poly(rect_pts(292, 131, 308, 143), fill="#E8C9A0", stroke="#6B4F33", sw=1.2)  # Valve Yard
    c.poly(rect_pts(288, 45, 312, 51), fill="#B9BDC6", stroke="#3A3F4A", sw=1.2)  # Channel Bridge
    for (x, y) in INTAKES:
        c.poly(rect_pts(x - 3.5, y - 3.5, x + 3.5, y + 3.5), fill="#C9C2E4", stroke="#5B4BA8", sw=1.2)
    for (x, y) in PORCHES:
        c.circle(P(x, y), 4.0, fill="#19A7C9", stroke="#0E5F74", sw=1)
    # ---- long lanes
    for (a, b, lab, dx, dy) in LANES:
        c.line(mp([a, b]), "#E07B00", 2.0, dash=(9, 4), cap="butt")
        for (p, q) in ((a, b), (b, a)):
            ang = math.atan2(q[1] - p[1], q[0] - p[0])
            tip = P(*p)
            for da in (0.45, -0.45):
                c.line([tip, (tip[0] + 9 * math.cos(ang + da), tip[1] - 9 * math.sin(ang + da))], "#E07B00", 2.0)
        mx, my = (a[0] + b[0]) / 2 + dx, (a[1] + b[1]) / 2 + dy
        c.text(P(mx, my), lab, 10.5, True, fill="#A85A00", anchor="start" if dx else "middle")
    # ---- spawns and extracts
    for sid, (x0, y0, x1, y1, side) in SPAWNS.items():
        col = "#1C6FB8" if side == "n" else "#E0661C"
        c.poly(rect_pts(x0, y0, x1, y1), fill=col, stroke=col, sw=2, alpha=0.3)
        c.text(P((x0 + x1) / 2, (y0 + y1) / 2 - 3), sid, 14, True, fill=col)
    for xid, (x, y, name) in EXTRACTS.items():
        if xid in ("X5", "X6"):
            c.circle(P(x, y), 13, stroke="#19A7C9", sw=2.6)
        c.circle(P(x, y), 9.5 if len(xid) < 3 else 15, fill="#2E9E4F", stroke="#FFFFFF", sw=1.6)
        c.text((P(x, y)[0], P(x, y)[1] + 4), xid, 10 if len(xid) < 3 else 9, True, fill="#FFFFFF", halo=False)
    # ---- air stops, small points of interest, nests
    for (x, y, _) in EXTRA_AIR:
        c.circle(P(x, y), 8.5, stroke="#19A7C9", sw=2.6)
        c.circle(P(x, y), 3.2, fill="#19A7C9")
    for (n, x, y, name, air) in SMALL:
        px = P(x, y)
        if air:
            c.circle(px, 11.5, stroke="#19A7C9", sw=2.6)
        c.circle(px, 8.5, fill="#FFFFFF", stroke=INK, sw=1.5)
        c.text((px[0], px[1] + 4), str(n), 10.5, True, halo=False)
    for (x, y) in INTAKES[1:]:
        c.text((P(x, y)[0] + 13, P(x, y)[1] + 4), "26", 9.5, True)
    for (nid, x, y, b, half, rng, name) in NESTS:
        px = P(x, y)
        off = (-17, -10) if nid in ("N1", "N4") else (15, -10)
        if nid == "N5":
            off = (17, 4)
        q = (px[0] + off[0], px[1] + off[1])
        c.poly([(q[0], q[1] - 8), (q[0] + 8, q[1] + 6), (q[0] - 8, q[1] + 6)], fill="#D8342B", stroke="#FFFFFF", sw=1)
        c.text((q[0], q[1] + 19), nid, 10, True, fill="#B3261E")
    # ---- names
    for (let, x, y, name) in MAJORS:
        c.text(P(x, y), f"{let}  {name}", 13.5 if len(name) < 16 else 12, True)
    for (x, y, t, col) in ((256, 331, "the Footing Walk", "#9A560F"), (432, 128, "", INK), (330, 127, "PIPE ROAD", "#6B4F33"),
                           (322, 70, "sub channel", "#2C6C99"), (140, 430, "drift net", "#2F8F5B"),
                           (30, 100, "wild kelp", "#4E8A3C"), (36, 452, "wild kelp", "#4E8A3C"),
                           (470, 462, "REEF CREST (plateau z 8)", "#B0564A"), (548, 44, "VENT FIELD", "#7A6A58"),
                           (589, 340, "", INK), (76, 52, "Yard gate", "#5B4BA8"), (430, 470, "", INK),
                           (548, 192, "trunk cable", "#C2307A"), (176, 364, "feed line", "#3F8E86"),
                           (70, 130, "tide fence", "#5B4BA8"), (540, 392, "edge rail", "#444B57"),
                           (150, 12, "buoy line and anchor blocks", "#C0392B")):
        if t:
            c.text(P(x, y), t, 10.5, False, fill=col, italic=True)
    for (x, y, t) in VIEWS:
        c.text(P(x, y), "view " + t, 9.5, False, fill="#6A6F7A", italic=True)
    # the Set
    a, b = P(26, 468), P(92, 440)
    c.line([a, b], "#2C6C99", 3)
    ang = math.atan2(b[1] - a[1], b[0] - a[0])
    for da in (2.6, -2.6):
        c.line([b, (b[0] + 12 * math.cos(ang + da), b[1] + 12 * math.sin(ang + da))], "#2C6C99", 3)
    c.text(P(64, 470), "THE SET (current,", 10.5, True, fill="#2C6C99", anchor="start")
    c.text(P(64, 462), "silt storms come this way)", 10.5, True, fill="#2C6C99", anchor="start")
    # ---- frame, scale, north
    c.poly(rect_pts(0, 0, W, H), stroke=INK, sw=1.6)
    for x in range(0, 601, 100):
        c.text((P(x, 0)[0], P(x, 0)[1] + 16), f"x {x}", 11, fill="#6A6F7A", halo=False)
    for y in range(100, 481, 100):
        c.text((MX - 6, P(0, y)[1] + 4), str(y), 11, fill="#6A6F7A", anchor="end", halo=False)
    sx, sy = P(462, 0)[0], P(0, 0)[1] + 34
    for i in range(4):
        c.poly([(sx + i * 25 * S, sy), (sx + (i + 1) * 25 * S, sy), (sx + (i + 1) * 25 * S, sy + 7), (sx + i * 25 * S, sy + 7)],
               fill=INK if i % 2 == 0 else "#FFFFFF", stroke=INK, sw=1)
    c.text((sx, sy - 4), "0", 11, halo=False)
    c.text((sx + 100 * S, sy - 4), "100 m", 11, halo=False)
    n0 = P(560, 462)
    c.circle(n0, 17, fill="#FFFFFF", stroke=INK, sw=1.5)
    c.poly([(n0[0], n0[1] - 13), (n0[0] + 7, n0[1] + 7), (n0[0], n0[1] + 2), (n0[0] - 7, n0[1] + 7)], fill=INK)
    c.text((n0[0], n0[1] + 30), "N", 11, True)
    # ---- legend
    lx, ly = MX + W * S + 22, MY
    c.poly([(lx, ly), (CW - 14, ly), (CW - 14, MY + H * S), (lx, MY + H * S)], fill="#FFFFFF", stroke="#C9C5BA", sw=1)
    x, y = lx + 14, ly + 26

    def head(t):
        nonlocal y
        c.text((x, y), t, 14.5, True, anchor="start", halo=False)
        y += 19

    def row(t, kind=None, col=INK, size=12):
        nonlocal y
        sx0, sy0 = x + 14, y - 4
        if kind == "used":
            c.line([(x, sy0), (x + 30, sy0)], "#C8782A", 4.2)
        elif kind == "old":
            c.line([(x, sy0), (x + 30, sy0)], "#B59B6B", 4.2, dash=(10, 6), cap="butt")
        elif kind == "pipe":
            c.line([(x, sy0), (x + 30, sy0)], "#6B4F33", 4.6)
            c.line([(x, sy0), (x + 30, sy0)], "#D9B88A", 1.6)
        elif kind == "cable":
            c.line([(x, sy0), (x + 30, sy0)], "#C2307A", 2.4, dash=(8, 3), cap="butt")
        elif kind == "fence":
            c.line([(x, sy0), (x + 30, sy0)], "#5B4BA8", 2.2, dash=(10, 4), cap="butt")
            c.circle((x + 15, sy0), 3, fill="#5B4BA8")
        elif kind == "net":
            c.line([(x, sy0), (x + 30, sy0)], "#2F8F5B", 2.6, dash=(3, 3), cap="butt")
        elif kind == "berm":
            c.line([(x, sy0 - 3), (x + 30, sy0 - 3)], "#7A5C3A", 2.6, dash=(2.2, 3.2))
            c.line([(x, sy0 + 3), (x + 30, sy0 + 3)], "#7A5C3A", 2.6, dash=(2.2, 3.2))
        elif kind == "lane":
            c.line([(x, sy0), (x + 30, sy0)], "#E07B00", 2.0, dash=(9, 4), cap="butt")
        elif kind == "cone":
            c.poly([(x, sy0 + 6), (x + 30, sy0 - 7), (x + 30, sy0 + 8)], fill="#D8342B", stroke="#B3261E", sw=1, alpha=0.25)
            c.poly([(x + 3, sy0 - 2), (x + 9, sy0 + 8), (x - 3, sy0 + 8)], fill="#D8342B")
        elif kind == "air":
            c.circle((sx0, sy0), 9.5, stroke="#19A7C9", sw=2.6)
            c.circle((sx0, sy0), 6.5, fill="#FFFFFF", stroke=INK, sw=1.3)
        elif kind == "porch":
            c.circle((sx0, sy0), 4, fill="#19A7C9", stroke="#0E5F74", sw=1)
        elif kind == "silt":
            c.poly([(sx0 + 12 * math.cos(i / 3), sy0 + 6 * math.sin(i / 3)) for i in range(19)], fill="#D9D2C2", stroke="#A79F8C", sw=0.8)
        elif kind == "open":
            c.poly([(x, sy0 - 6), (x + 30, sy0 - 6), (x + 30, sy0 + 6), (x, sy0 + 6)], fill="#FFFFFF", stroke="#B89B4A", sw=1.2)
        elif kind == "spawn":
            c.poly([(x, sy0 - 6), (x + 13, sy0 - 6), (x + 13, sy0 + 6), (x, sy0 + 6)], fill="#BBD4EA", stroke="#1C6FB8", sw=1.5)
            c.poly([(x + 17, sy0 - 6), (x + 30, sy0 - 6), (x + 30, sy0 + 6), (x + 17, sy0 + 6)], fill="#F6D1BB", stroke="#E0661C", sw=1.5)
        elif kind == "x":
            c.circle((sx0, sy0), 8, fill="#2E9E4F", stroke="#FFFFFF", sw=1)
        elif kind is not None:
            c.circle((sx0, sy0), 8.5, fill="#FFFFFF", stroke=INK, sw=1.4)
            c.text((sx0, sy0 + 4), kind, 10, True, halo=False)
        c.text((x + (40 if kind else 0), y), t, size, anchor="start", fill=col, halo=False)
        y += 16.4

    head("LINES AND MARKS")
    row("the Round, used: lit, air stops, SKATE patrols", "used")
    row("the Round, abandoned: silted, lamps dead", "old")
    row("Pipe Road (pipeline with expansion loops)", "pipe")
    row("trunk cable to LISLE DEEP", "cable")
    row("tide fence and its numbered masts", "fence")
    row("drift net (torn at 7)", "net")
    row("scour berm under a tube; gaps are underpasses", "berm")
    row("designed long lane, longest view in metres", "lane")
    row("sniper nest and its view cone (N1-N5)", "cone")
    row("air stop: a dry pocket refills the deep seal", "air")
    row("wet porch (today's): dry entry, also air", "porch")
    row("silt bed (a puff shows where you walked)", "silt")
    row("open on purpose", "open")
    row("spawn zones: north side, south side", "spawn")
    row("extract (X7 Flooded Ring shares X3's ring)", "x")
    y += 6
    head("MAJOR POINTS OF INTEREST")
    for (let, _, _, name) in MAJORS:
        row(name.title().replace("(Below)", "(below)"), let)
    y += 6
    head("SMALL POINTS OF INTEREST")
    for (n, _, _, name, air) in SMALL:
        row(name, str(n), size=11.5)
    y += 6
    head("WATER: how far you see (world / a frame)")
    row("GLASS (clear): 75 m / 50 m", size=11.5)
    row("BLOOM (green murk): 40 m / 28 m", size=11.5)
    row("SILT STORM (front down the Set): 18 m / 12 m", size=11.5)
    row("shade: kelp 25, under the city 30, trench 30", size=11.5)
    c.save("story_plan")


# ------------------------------------------------------------------------------------------- before and after
def before_after():
    plan = Image.open(os.path.join(OUT, "story_plan.png")).convert("RGB")
    cap = Image.open(CAPTURE).convert("RGB")
    # the capture is an ortho view 896 m wide on 1600 px, centred on (300, 240): the map is this box
    k = cap.width / 896.0
    box = (int(cap.width / 2 - 300 * k), int(cap.height / 2 - 240 * k), int(cap.width / 2 + 300 * k), int(cap.height / 2 + 240 * k))
    today = cap.crop(box)
    th = int(H * S)
    today = today.resize((int(today.width * th / today.height), th), Image.LANCZOS)
    pad, top = 30, 104
    sheet = Image.new("RGB", (pad + today.width + pad + plan.width, plan.height), hexrgb("#FBFAF6"))
    sheet.paste(today, (pad, top))
    sheet.paste(plan, (pad + today.width + pad, 0))
    d = ImageDraw.Draw(sheet)
    d.rectangle((pad, top, pad + today.width - 1, top + th - 1), outline=hexrgb(INK), width=2)
    d.text((pad, 20), "LANTERN REEF today", font=ImageFont.truetype("C:/Windows/Fonts/segoeuib.ttf", 30), fill=hexrgb(INK))
    d.text((pad, 60), "capture/plan.png (2026-12-08), cropped to the 600 x 480 m map: cover on a 24 m grid, four huts, "
                      "no roads, no perimeter.", font=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 15), fill=hexrgb(INK))
    sheet.save(os.path.join(OUT, "story_before_after.png"), optimize=True)


# ------------------------------------------------------------------------------------------- the air-stop legs
AIR = {n: (x, y) for (n, x, y, _, air) in SMALL if air}
NAMES = {n: name for (n, _, _, name, _) in SMALL}
CHAINS = [  # (name, [(label, point), ...]) along the tracks as drawn
    ("S1 to the Greenhouse", [("S1", (32, 400)), ("7 Net Winch House", AIR[7]), ("6 Mower Dock", AIR[6]), ("Greenhouse W porch", (122, 300))]),
    ("S2 to the Archive", [("S2", (335, 464)), ("13 Picnic Bell", AIR[13]), ("12 Specimen Hoist", AIR[12]), ("corner", (262, 432)), ("Archive W porch", (265, 402))]),
    ("S3 to the Bubbles", [("S3", (566, 309)), ("15 Glazier's caisson", AIR[15]), ("turn", (526, 336)), ("turn", (506, 348)), ("B4 porch", (486, 366))]),
    ("S4 to the Dry Dock's sea door", [("S4", (32, 60)), ("1 Squatters' Ring", AIR[1]), ("turn", (128, 60)), ("2 Sphere", AIR[2]), ("sea door (no air)", (160, 70))]),
    ("S5 to the moon pool", [("S5", (245, 18)), ("24 Dredger", AIR[24]), ("channel", (300, 44)), ("moon pool", (300, 85))]),
    ("S6 to the Ventworks", [("S6", (563, 130)), ("Ventworks E porch", (502, 122))]),
    ("West flank, Greenhouse to the Dry Dock", [("Greenhouse W porch", (122, 300)), ("5 Harvester", AIR[5]), ("4 West Gate", AIR[4]), ("3 Baling Station", AIR[3]), ("1 Squatters' Ring", AIR[1]), ("turn", (128, 60)), ("2 Sphere", AIR[2]), ("sea door (no air)", (160, 70))]),
    ("East flank, Bubbles to the Ventworks", [("B3 porch", (476, 285)), ("salvage tent", (506, 232)), ("First Camp", (480, 178)), ("corner", (505, 153)), ("Ventworks E porch", (502, 122))]),
    ("North side, Greenhouse to the Bubbles", [("Greenhouse N porch", (160, 338)), ("8 Net Loft Bell", AIR[8]), ("Archive W porch", (265, 402)), ("corner", (262, 432)), ("12 Specimen Hoist", AIR[12]), ("13 Picnic Bell", AIR[13]), ("arch", (380, 412)), ("Gallery porch", (392, 397)), ("14 Trailhead Hood", AIR[14]), ("B4 porch", (486, 366))]),
    ("South side, Ventworks to the Dry Dock", [("Ventworks S porch", (460, 85)), ("22 Tender", AIR[22]), ("23 Blow-off hood", AIR[23]), ("bridge", (300, 48)), ("24 Dredger", AIR[24]), ("Crawler Park crib", (218, 54)), ("2 Sphere", AIR[2])]),
    ("To the North Bell", [("8 Net Loft Bell", AIR[8]), ("stair", (192, 418)), ("10 Reef Light", AIR[10]), ("X5 North Bell", (150, 462))]),
    ("To the South Bell", [("Ventworks S porch", (460, 85)), ("X6 South Bell", (430, 22))]),
]
NOT_AIR = ("turn", "corner", "arch", "stair", "channel", "bridge")


def legs_table():
    print("| Route | Legs between air (m) | Longest leg | Seal cost at 8 s | at 12 s | Walked straight, no stops |")
    print("|---|---|---|---|---|---|")
    worst = 0.0
    for name, chain in CHAINS:
        legs, acc = [], 0.0
        for (la, a), (lb, b) in zip(chain, chain[1:]):
            acc += math.dist(a, b)
            if lb not in NOT_AIR:
                legs.append(acc)
                acc = 0.0
        total = sum(legs)
        cost = lambda seal: sum(max(0.0, l / WET - seal) * SEAL_HP for l in legs)  # noqa: E731
        straight = max(0.0, total / WET - SEAL_S) * SEAL_HP
        worst = max(worst, max(legs))
        print(f"| {name} | {', '.join(f'{l:.0f}' for l in legs)} | {max(legs):.0f} m, {max(legs) / WET:.0f} s | "
              f"{cost(8.0):.0f} HP | {cost(12.0):.0f} HP | {total:.0f} m, {total / WET:.0f} s, {straight:.0f} HP |")
    print(f"\nLongest leg between air on a track: {worst:.0f} m")


if __name__ == "__main__":
    draw_plan()
    before_after()
    legs_table()
