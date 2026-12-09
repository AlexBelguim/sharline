"""Draws SKYFOOT's story layout (story_plan.svg), renders it to PNG with headless Chrome, and puts today's top-down
capture beside it (story_before_after.png). Run from anywhere:  python make_story_plan.py

Design frame: x east, y north, z up, metres; origin at the map's south-west corner (MAP.md "Size and frame").
The built core (anchor, hall, tower, yards, hangar, plant, the Rim, Spindle's grid) uses the coordinates of
game/crates/maps/plumb_line/sim/src/layout.rs; everything else is STORY_LAYOUT.md's. Change both together.
"""

import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
REPO = os.path.abspath(os.path.join(OUT, "..", "..", ".."))
CHROME = "C:/Program Files/Google/Chrome/Application/chrome.exe"

W, H = 2360, 1700
S = 1.40                      # px per metre
OX, OY = 46, 1356             # canvas position of design (0, 0)
MAP_W, MAP_H = 1000, 880

NAVY = "#141633"
INK = "#1B1E3D"

C_OUT = "#D2C7B0"
C_PLATEAU = "#F1E6CA"
C_LOWER = "#E3CC9D"
C_RIM = "#9A5F33"
C_WATER = "#A9DCE1"
C_BLD = "#C9C0AE"
C_BLD_IN = "#B5A98F"
C_PAD = "#E4DDCB"
C_ROAD = "#8C8577"
C_TRACK = "#B79A6B"
C_RAIL = "#5B4A7A"
C_FENCE = "#3B3F5C"
C_WALL = "#6B2E2E"
C_POWER = "#B8860B"
C_WATERLINE = "#2A8FA0"
C_RIBBON = "#E9F0F6"
C_RIBBON_EDGE = "#2F6FB5"
C_BANK = "#C8A46B"
C_ROCK = "#B8643E"
C_WASH = "#D8B98A"
C_EXTRACT = "#26B36A"
C_EXTRACT_C = "#F0A12A"
C_UPGRADE = "#7A4FA8"
C_DROP = "#2F6FB5"
C_SMALL = "#D2691E"
C_NEST = "#B3202C"
C_LANE = "#D23B33"
C_OPEN = "#8A7A4A"
C_ZIP = "#1E9E5A"
C_FOOT = "#7A5230"

out = []
add = out.append


def P(x, y):
    return OX + x * S, OY - y * S


def pts(seq):
    return " ".join(f"{P(x, y)[0]:.1f},{P(x, y)[1]:.1f}" for x, y in seq)


def path_d(seq, close=False):
    d = "M " + " L ".join(f"{P(x, y)[0]:.1f} {P(x, y)[1]:.1f}" for x, y in seq)
    return d + (" Z" if close else "")


def text(x, y, s, size=13, weight="normal", fill=INK, anchor="middle", design=True, italic=False, halo=True, rot=0):
    if design:
        x, y = P(x, y)
    st = ' font-style="italic"' if italic else ""
    tr = f' transform="rotate({rot} {x:.1f} {y:.1f})"' if rot else ""
    h = (f' stroke="#FFFDF6" stroke-width="{max(3, size * 0.3):.1f}" stroke-linejoin="round" paint-order="stroke"'
         if halo else "")
    add(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
        f'text-anchor="{anchor}"{st}{h}{tr}>{s}</text>')


def rect(x0, y0, x1, y1, fill, stroke=INK, sw=1.2, rx=0, dash=None, opacity=1.0):
    a, b = P(x0, y1)
    c, d = P(x1, y0)
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<rect x="{a:.1f}" y="{b:.1f}" width="{c - a:.1f}" height="{d - b:.1f}" rx="{rx}" fill="{fill}" '
        f'fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{sw}"{da}/>')


def circle(x, y, r, fill, stroke=INK, sw=1.2, dash=None, opacity=1.0, design_r=True):
    cx, cy = P(x, y)
    rr = r * S if design_r else r
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{rr:.1f}" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" '
        f'stroke-width="{sw}"{da}/>')


def poly(seq, fill, stroke=INK, sw=1.2, dash=None, opacity=1.0):
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<polygon points="{pts(seq)}" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{sw}"{da}/>')


def line(seq, stroke, sw=2.0, dash=None, opacity=1.0, cap="round", marker=None):
    da = f' stroke-dasharray="{dash}"' if dash else ""
    mk = f' marker-end="url(#{marker})"' if marker else ""
    add(f'<path d="{path_d(seq)}" fill="none" stroke="{stroke}" stroke-width="{sw}" stroke-linecap="{cap}" '
        f'stroke-linejoin="round" stroke-opacity="{opacity}"{da}{mk}/>')


def road(seq, w_m, fill=C_ROAD, edge="#5E584C"):
    """A road drawn to scale: an edge line under a fill line."""
    line(seq, edge, w_m * S + 2.0, cap="butt")
    line(seq, fill, w_m * S, cap="butt")


def badge(x, y, label, fill, shape="circle", size=11, fg="#FFFFFF", design=True, fs=None):
    cx, cy = P(x, y) if design else (x, y)
    r = size
    if shape == "circle":
        add(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r}" fill="{fill}" stroke="{NAVY}" stroke-width="1.8"/>')
    elif shape == "tri":
        add(f'<polygon points="{cx:.1f},{cy - r * 1.15:.1f} {cx + r:.1f},{cy + r * 0.75:.1f} {cx - r:.1f},{cy + r * 0.75:.1f}" '
            f'fill="{fill}" stroke="{NAVY}" stroke-width="1.8"/>')
        cy += 2
    elif shape == "diamond":
        add(f'<polygon points="{cx:.1f},{cy - r * 1.2:.1f} {cx + r * 1.2:.1f},{cy:.1f} {cx:.1f},{cy + r * 1.2:.1f} {cx - r * 1.2:.1f},{cy:.1f}" '
            f'fill="{fill}" stroke="{NAVY}" stroke-width="1.8"/>')
    elif shape == "square":
        add(f'<rect x="{cx - r:.1f}" y="{cy - r:.1f}" width="{2 * r}" height="{2 * r}" rx="3" fill="{fill}" '
            f'stroke="{NAVY}" stroke-width="1.8"/>')
    fs = fs or (10 if len(label) > 2 else 11)
    add(f'<text x="{cx:.1f}" y="{cy + fs * 0.36:.1f}" font-size="{fs}" font-weight="bold" fill="{fg}" text-anchor="middle">{label}</text>')


def cone(x, y, bearing_deg, width_deg, range_m, label=None):
    """A nest's view cone: bearing in design degrees (0 = east, counter-clockwise)."""
    a0 = math.radians(bearing_deg - width_deg / 2)
    a1 = math.radians(bearing_deg + width_deg / 2)
    n = max(6, int(width_deg / 6))
    seq = [(x, y)] + [(x + range_m * math.cos(a0 + (a1 - a0) * i / n), y + range_m * math.sin(a0 + (a1 - a0) * i / n))
                      for i in range(n + 1)]
    add(f'<polygon points="{pts(seq)}" fill="{C_NEST}" fill-opacity="0.10" stroke="{C_NEST}" stroke-width="1.2" '
        f'stroke-dasharray="7 4" stroke-opacity="0.75" clip-path="url(#mapclip)"/>')


# ------------------------------------------------------------------------------------------------- header
add(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
    f'font-family="Segoe UI, Arial, sans-serif">')
add('<defs>'
    f'<clipPath id="mapclip"><rect x="{OX}" y="{OY - MAP_H * S}" width="{MAP_W * S}" height="{MAP_H * S}"/></clipPath>'
    f'<pattern id="open" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
    f'<line x1="0" y1="0" x2="0" y2="12" stroke="{C_OPEN}" stroke-width="1.1" stroke-opacity="0.45"/></pattern>'
    f'<pattern id="rubble" width="7" height="7" patternUnits="userSpaceOnUse">'
    f'<circle cx="2" cy="2" r="1.1" fill="#6E6557"/><circle cx="5.5" cy="5" r="0.9" fill="#6E6557"/></pattern>'
    f'<marker id="arr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto">'
    f'<path d="M 0 0 L 10 5 L 0 10 z" fill="{C_ZIP}"/></marker>'
    '</defs>')
add(f'<rect width="{W}" height="{H}" fill="#FBF6EC"/>')
text(46, 50, "SKYFOOT · story layout (proposal)", 34, "bold", NAVY, "start", design=False, halo=False)
text(46, 80, "The Ascent Authority's tether base on the Tamber Plateau, eleven years after the Hush · map id plumb_line · "
     "1000 × 880 m · x east, y north, metres from the south-west corner · the plateau is z 0, the lower terrace z −14",
     14, "normal", "#33344F", "start", design=False, halo=False)

# ------------------------------------------------------------------------------------------------- ground
add(f'<g clip-path="url(#mapclip)">')
rect(0, 0, 1000, 880, C_PLATEAU, stroke="none")
# the lower terrace (layout.rs LOWER) and the Rim
for r in [(0, 0, 300, 400), (300, 0, 460, 330), (460, 0, 540, 200)]:
    rect(*r, C_LOWER, stroke="none")
rect(380, 838, 1000, 880, C_WATER, stroke="#5FA9B3")
# the west desert's gentle swells, the wash
line([(132, 742), (118, 690), (104, 620), (112, 540), (108, 497), (96, 450), (104, 404)], C_WASH, 9 * S, cap="round")
line([(132, 742), (118, 690), (104, 620), (112, 540), (108, 497), (96, 450), (104, 404)], "#B8935C", 1.2, dash="5 4")

# open zones (open on purpose)
OPEN = [
    ("WEST FLAT", [(36, 412), (290, 412), (290, 486), (36, 486)], (165, 462)),
    ("PAD FIELD", [(154, 574), (210, 574), (210, 676), (154, 676)], (182, 608)),
    ("NORTH FLAT", [(410, 748), (670, 748), (640, 832), (384, 832)], (560, 806)),
    ("EAST STRIP", [(912, 330), (982, 330), (982, 600), (912, 600)], (948, 470)),
    ("SOUTH PLATEAU", [(560, 22), (930, 22), (930, 100), (560, 100)], (840, 82)),
    ("THE PITCH", [(100, 150), (160, 150), (160, 240), (100, 240)], (130, 196)),
    ("TERRACE FOOT", [(310, 6), (520, 6), (520, 86), (310, 86)], (380, 28)),
]
for name, seq, at in OPEN:
    add(f'<polygon points="{pts(seq)}" fill="url(#open)" stroke="{C_OPEN}" stroke-width="1" stroke-dasharray="3 4"/>')

# natural: the weather bluff, the outcrops, the spoil bank (built)
poly([(100, 745), (165, 745), (172, 772), (165, 800), (100, 800), (92, 772)], "#DDB98A", C_RIM, 1.6)
OUTCROPS = [("K1", 66, 700), ("K2", 58, 448), ("K3", 945, 690), ("K4", 822, 46), ("K5", 962, 565)]
for k, x, y in OUTCROPS:
    for dx, dy, r in [(-7, 2, 6), (4, -3, 7.5), (6, 6, 5), (-2, -7, 4.5)]:
        circle(x + dx, y + dy, r, C_ROCK, "#7A3F22", 1.0, opacity=0.85)
poly([(372, 556), (400, 556), (404, 716), (390, 728), (376, 716)], C_BANK, "#7A5A2E", 1.8)
line([(386, 562), (390, 712)], "#7A5A2E", 1.0, dash="2 5")

# pads and paving (layout.rs ground())
rect(420, 390, 580, 740, C_PAD, stroke="none")
rect(300, 480, 360, 530, C_PAD, stroke="none")
rect(470, 205, 600, 290, C_PAD, stroke="none")
rect(486, 290, 514, 403.5, "#E9DFC6", stroke="#A99B7A", sw=1)
rect(400, 292, 486, 345, "#E9DFC6", stroke="#A99B7A", sw=1, dash="4 3")
rect(620, 330, 820, 545, "#D9D2C2", stroke="none")
rect(545, 160, 610, 215, "#CFC8B8", stroke="#8C8577", sw=1)
rect(170, 330, 300, 380, "#CFC8B8", stroke="#8C8577", sw=1)
rect(255, 482, 298, 528, "#CFC8B8", stroke="#8C8577", sw=1)
rect(700, 276, 762, 306, "#CFC8B8", stroke="#8C8577", sw=1)

# ------------------------------------------------------------------------------------------------- roads
# the patrol track inside the boundary fence, farm and recovery tracks (dirt)
for seq in [
    [(30, 410), (30, 850), (372, 852)],
    [(972, 830), (972, 30), (556, 30)],
    [(28, 300), (100, 292), (172, 250)],
    [(180, 118), (130, 112), (100, 108)],
    [(169, 750), (169, 792)],
    [(376, 716), (360, 690), (350, 650)],
]:
    line(seq, C_TRACK, 4 * S, cap="butt")
    line(seq, "#8E7446", 0.9, dash="6 5")
# gravel roads
for seq in [
    [(220, 514), (220, 570), (220, 735), (196, 745), (169, 750)],
    [(220, 735), (300, 780), (420, 790), (520, 772), (600, 758), (660, 728), (680, 672)],
    [(520, 772), (500, 740)],
    [(897, 316), (690, 316)],
]:
    road(seq, 6, "#B5AA94", "#8A806C")
# asphalt
for seq in [
    [(14, 500), (108, 500), (220, 514), (300, 503), (345, 500), (420, 500)],
    [(945, 14), (945, 115), (900, 115), (660, 115), (630, 115), (608, 150), (580, 188)],
    [(608, 150), (546, 165), (536, 160), (536, 30), (500, 70), (440, 94), (291, 96)],
    [(900, 115), (897, 330), (892, 560), (860, 608), (840, 660), (828, 690)],
    [(291, 0), (291, 330)],
    [(291, 345), (291, 380)],
]:
    road(seq, 8)
# the Rim Road's shelf (a ramp along the Rim's foot, -14 at its south end to 0 at its north end)
line([(536, 34), (536, 160)], "#FFFDF6", 1.2, dash="2 6")

# rail: the yards' six tracks, the spur to the east gate, the Cut and the works dock
for y in [350, 380, 410, 440, 500, 530]:
    line([(600, y), (820, y)], C_RAIL, 1.6)
    line([(820, y - 3), (820, y + 3)], C_RAIL, 3)
line([(560, 470), (655, 470)], C_RAIL, 1.6)
rect(615, 14, 645, 330, "#D9BF90", stroke="#8E7446", sw=1.2)
line([(630, 14), (630, 330)], C_RAIL, 1.6)
line([(645, 205), (690, 205)], C_RAIL, 1.6)
line([(630, 330), (640, 350), (655, 380)], C_RAIL, 1.6)
# bridges over the Cut
rect(612, 109, 648, 121, C_ROAD, stroke=INK, sw=1.2)
rect(612, 311, 648, 321, "#B5AA94", stroke=INK, sw=1.2)

# ------------------------------------------------------------------------------------------------- the built core
# the anchor: skirt, platform core, collar, drums
rect(440, 410, 560, 530, "#F7D9A8", sw=1.8)
rect(460, 430, 540, 510, "#F2C98A", sw=1.4)
rect(485, 455, 515, 485, "#FFFFFF", sw=1.4)
for x, y in [(450, 420), (550, 420), (550, 520), (450, 520)]:
    circle(x, y, 4, "#F08A24", sw=1)
# tension hall, deadmen, ballast stack, reel yard, substation
rect(472, 545, 528, 702, "#E9C8F0", sw=1.8)
rect(494, 702, 506, 730, "#D9BCE0", sw=1)
rect(476, 706, 490, 722, C_BLD_IN, sw=1)
rect(510, 706, 524, 722, C_BLD_IN, sw=1)
for i in range(4):
    rect(538 + i * 9, 704, 545 + i * 9, 732, "#B9B3A6", sw=0.8)
for i in range(3):
    for j in range(4):
        circle(432 + i * 11, 556 + j * 12, 3.2, "#A8794A", sw=0.8)
rect(548, 548, 572, 566, "#C8EEE9", sw=1)
# the tower, its skybridge, the line maintenance bay
rect(315, 490, 345, 520, "#F5C9C0", sw=1.8)
rect(345, 498, 460, 502, "#DAD3C3", sw=1)
rect(316, 523, 338, 535, C_BLD_IN, sw=1)
# visitor centre, the Splice
rect(490, 225, 580, 290, "#F3DDE6", sw=1.8)
rect(496, 346, 504, 354, "#B9B3A6", sw=1)
# the yards: gantry, shed, pod stacks (layout.rs POD_STACKS, roughly), yard office
rect(655, 340, 659, 545, "#8C8577", sw=1)
rect(651, 432, 663, 448, "#F5C9C0", sw=1.2)
rect(835, 452, 880, 482, "#F2B38A", sw=1.6)
for x, y in [(690, 365), (720, 395), (745, 425), (700, 455), (770, 365), (790, 515), (730, 515), (760, 470), (800, 400)]:
    rect(x - 6, y - 4, x + 6, y + 4, "#9DB9D9", sw=0.8)
rect(680, 549, 704, 561, C_BLD_IN, sw=1)
# pod works
rect(690, 150, 870, 270, "#D4E9D0", sw=1.8)
rect(862, 150, 884, 200, "#CFC8B8", stroke="#8C8577", sw=1)
# the plant: turbine hall, transformer yard, stacks, lamp house, pump house and pipes
rect(700, 640, 800, 700, "#C8EEE9", sw=1.8)
rect(716, 616, 776, 632, "#DDEFEA", stroke=C_FENCE, sw=1.2, dash="3 2")
for x, y in [(700, 780), (745, 790)]:
    circle(x, y, 12, "#DAD3C3", sw=1.4)
circle(830, 730, 22, "#BFF0FF", sw=1.8)
circle(830, 730, 9, "#7FE3FF", sw=1)
rect(640, 818, 672, 834, C_BLD_IN, sw=1.2)
# crew camp: the 24 cabins kept, the 32 empty pads, canteen, dorms, wash-houses, water tower, fuel store
for col in range(8):
    for row in range(4):
        x, y = 160 + 15 * col, 580 + 26 * row
        for yy in (y, y + 9):
            if col >= 5:
                rect(x, yy, x + 6, yy + 3.3, "#E6E1CF", sw=0.8)
            elif col <= 3:
                rect(x, yy, x + 6, yy + 3.3, "none", stroke="#9A8F78", sw=0.7, dash="2 2")
rect(165, 685, 205, 700, "#E6E1CF", sw=1.4)
rect(170, 708, 205, 722, "#E6E1CF", sw=1.2)
rect(228, 708, 263, 722, "#E6E1CF", sw=1.2)
circle(255, 700, 3.5, "#9DB9D9", sw=1)
rect(268, 574, 282, 588, "#E9D29A", stroke=C_FENCE, sw=1, dash="3 2")
# batch plant
rect(338, 606, 366, 646, "#DAD3C3", stroke=INK, sw=1.2, dash="5 3")
circle(346, 636, 4.5, "#B9B3A6", sw=1)
circle(358, 636, 4.5, "#B9B3A6", sw=1)
# weather station: station, mast, radar, balloon shed
rect(118, 778, 140, 794, "#DCE7F2", sw=1.4)
rect(138, 746, 150, 764, "#C8D6E8", sw=1.2)
circle(112, 760, 6, "#FFFFFF", sw=1.2)
rect(82, 814, 102, 830, "#DCE7F2", sw=1.4)
# main gate and freight gate buildings
rect(20, 506, 32, 516, C_BLD_IN, sw=1.2)
rect(42, 490, 62, 510, "none", stroke=INK, sw=1, dash="4 2")
rect(920, 72, 936, 100, C_BLD_IN, sw=1.2)
rect(940, 88, 950, 108, "#B9B3A6", sw=0.8)
rect(956, 82, 968, 94, "#DAD3C3", sw=1)

# Spindle: the grid's lots redrawn as terraces; the ribbon's fall line crushes what it crosses
RIB_A, RIB_B = (425, 332), (95, 108)


def ribbon_dist(x, y):
    (ax, ay), (bx, by) = RIB_A, RIB_B
    t = max(0.0, min(1.0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)))
    return math.hypot(x - (ax + t * (bx - ax)), y - (ay + t * (by - ay)))


XS = [180, 208, 236, 264, 300, 328, 356, 384, 412]
YS = [110, 138, 166, 194, 222, 250, 278]
ENTERABLE = {(208, 166), (208, 194), (236, 138), (236, 222), (264, 138), (264, 222), (300, 166), (328, 166),
             (300, 194), (356, 222), (328, 110), (384, 250)}
lots = []
for x in XS:
    for y in YS:
        if 236 <= x <= 264 and 166 <= y <= 194:
            continue
        if x >= 400 and y >= 250:
            continue
        lots.append((x, y))
for x, y in lots:
    d = ribbon_dist(x + 9, y + 7)
    if d < 11 and (x, y) not in ENTERABLE:
        rect(x, y, x + 18, y + 14, "url(#rubble)", stroke="#6E6557", sw=1, dash="3 2")
        continue
    # a terrace: joined to its east neighbour when both are homes on the same row and no street between
    fill = "#F0D27A" if (x, y) in ENTERABLE else "#E9DDB8"
    rect(x, y, x + 18, y + 14, fill, sw=1.6 if (x, y) in ENTERABLE else 0.9)
    if x in (180, 208, 328, 356, 384) and (x + 28, y) in lots and (x, y) not in ENTERABLE \
            and (x + 28, y) not in ENTERABLE and ribbon_dist(x + 37, y + 7) >= 11 and x + 28 != 236:
        rect(x + 18, y + 1.5, x + 28, y + 12.5, "#E9DDB8", sw=0.9)
rect(356, 309, 374, 323, "#F0D27A", sw=1.6)
rect(328, 166, 346, 180, "#F6B8B0", sw=1.8)
# the market square, the depot's buses
rect(236, 166, 282, 208, "#F4EBD2", stroke="#A99B7A", sw=1, dash="4 3")
for i in range(3):
    rect(184 + i * 16, 350, 196 + i * 16, 354, "#D9A441", sw=0.8)

# the Rim (layout.rs RIM), its stairs and the Rim Road's shelf
for seq in [[(0, 401), (301, 401), (301, 331), (461, 331), (461, 201), (541, 201), (541, 0)]]:
    line(seq, C_RIM, 5, cap="butt")
rect(400, 290, 406, 330, "#C9C0AE", sw=1.2)
rect(150, 360, 156, 400, "#C9C0AE", sw=1.2)
rect(532, 30, 540, 165, "#A89F8C", stroke=INK, sw=1)

# the fallen ribbon: off the platform's south-west corner, through the Line wall, over the Rim, across Spindle
line([(462, 432), (446, 390), RIB_A, RIB_B], C_RIBBON_EDGE, 4 * S + 2.5, cap="butt")
line([(462, 432), (446, 390), RIB_A, RIB_B], C_RIBBON, 4 * S, cap="butt")
# the Drop: crater, Car Six, cordon, the investigators' tents
circle(95, 108, 38, "#F2C9B3", "#9A5F33", 1.2, dash="6 4", opacity=0.55)
rect(87, 101, 103, 115, "#F08A24", sw=1.6)
rect(118, 122, 128, 130, "#FFFFFF", sw=1)
rect(118, 134, 128, 142, "#FFFFFF", sw=1)
# allotments and the pitch
rect(100, 262, 165, 320, "#CFE0B0", stroke="#6F7F4A", sw=1, dash="3 2")
for i in range(5):
    line([(104, 268 + i * 11), (161, 268 + i * 11)], "#6F7F4A", 0.8)
rect(100, 150, 160, 240, "none", stroke="#FFFFFF", sw=1.6)
line([(100, 195), (160, 195)], "#FFFFFF", 1.2)
circle(130, 195, 9, "none", "#FFFFFF", 1.2)
rect(102, 140, 114, 148, C_BLD_IN, sw=1)

# ------------------------------------------------------------------------------------------------- utilities
# high-voltage pylon lines A (plant to the anchor's substation) and B (plant to the Pod Works)
HV_A = [(746, 612), (690, 598), (630, 584), (585, 566), (572, 558)]
HV_B = [(776, 620), (925, 596), (932, 500), (932, 400), (930, 318), (876, 280)]
for seq in (HV_A, HV_B):
    line(seq, C_POWER, 1.6, dash="10 3 2 3")
    for x, y in seq[1:-1]:
        rect(x - 3, y - 3, x + 3, y + 3, "#FFFFFF", stroke=C_POWER, sw=1.6)
# pole lines C (West Road, the camp, the weather station) and D (down the Shift Stair into Spindle)
for seq in [[(300, 512), (220, 523), (108, 509), (16, 509)], [(226, 523), (226, 738), (150, 742)],
            [(395, 345), (397, 330), (397, 292), (301, 292), (301, 100)]]:
    line(seq, C_POWER, 1.1, dash="2 4")
# cooling pipes on saddles (pump house to the turbine hall), the buried water main, the penstock down the Rim
line([(668, 826), (722, 800), (722, 700)], C_WATERLINE, 3.2)
line([(640, 826), (520, 780), (420, 798), (300, 788), (258, 740), (255, 704)], C_WATERLINE, 1.2, dash="6 5")
line([(255, 696), (200, 560), (162, 500), (160, 402), (160, 386)], C_WATERLINE, 1.2, dash="6 5")
circle(160, 384, 3.5, "#9DB9D9", sw=1)

# ------------------------------------------------------------------------------------------------- fences
FENCE = dict(stroke=C_FENCE, sw=1.8, dash="1 4", cap="round")
# the Boundary (outer, chain link): west, north-west, east, south; its gates are gaps
for seq in [
    [(14, 404), (14, 492)], [(14, 508), (14, 866), (380, 866), (380, 838)],
    [(986, 838), (986, 752)], [(986, 738), (986, 446)], [(986, 404), (986, 14), (955, 14)],
    [(935, 14), (668, 14)], [(660, 14), (645, 14)], [(615, 14), (542, 14)],
    # the rim-top fence on the camp side
    [(14, 404), (150, 404)], [(156, 404), (234, 404)], [(246, 404), (300, 404)],
    # the Line fence round the anchor and the hall (chain link on three sides)
    [(420, 390), (420, 494)], [(420, 506), (420, 740), (494, 740)], [(506, 740), (580, 740), (580, 478)],
    [(580, 462), (580, 390)],
    # the plant's compound, the camp, the Pod Works yard
    [(680, 676), (680, 815), (930, 815), (930, 608), (868, 608)], [(852, 608), (680, 608), (680, 664)],
    [(150, 570), (214, 570)], [(226, 570), (285, 570), (285, 735), (226, 735)], [(214, 735), (150, 735), (150, 570)],
    [(682, 142), (770, 142)], [(790, 142), (886, 142), (886, 312), (780, 312)], [(760, 312), (682, 312)],
]:
    line(seq, **FENCE)
# the Line wall (precast, 3 m): the public south face, with the Departure Gate and the ribbon's breach
for seq in [[(420, 390), (440, 390)], [(452, 390), (486, 390)], [(514, 390), (580, 390)]]:
    line(seq, C_WALL, 4, cap="butt")
# gates
GATES = [(14, 500, "MAIN GATE"), (945, 14, ""), (986, 745, ""), (500, 390, ""), (420, 500, ""), (580, 470, ""),
         (500, 740, ""), (630, 14, "")]
for x, y, _ in GATES:
    badge(x, y, "G", "#FFFFFF", "square", 7, NAVY, fs=9)
# breaches
for x, y in [(986, 425), (664, 14), (446, 390), (240, 404)]:
    cx, cy = P(x, y)
    add(f'<path d="M {cx - 6:.1f} {cy - 6:.1f} L {cx + 6:.1f} {cy + 6:.1f} M {cx - 6:.1f} {cy + 6:.1f} L {cx + 6:.1f} {cy - 6:.1f}" '
        f'stroke="{C_WALL}" stroke-width="2.4"/>')
# the east drift: dunes over the fence
for i, (x, y) in enumerate([(978, 412), (970, 428), (980, 440), (962, 418)]):
    add(f'<ellipse cx="{P(x, y)[0]:.1f}" cy="{P(x, y)[1]:.1f}" rx="{11 * S:.1f}" ry="{5 * S:.1f}" fill="#EBCB8E" '
        f'stroke="#B8935C" stroke-width="1"/>')

# the Last Queue (abandoned buses and cars on the Lamp Road), other stranded vehicles
for i, y in enumerate([352, 372, 388, 410, 436, 452, 476, 498, 520, 540, 562, 584]):
    x = 897 - (y - 330) * 0.022 + (2.2 if i % 2 else -2.2)
    L = 11 if i % 3 == 0 else 5
    rect(x - 1.4, y - L / 2, x + 1.4, y + L / 2, "#D9A441" if L > 6 else "#8DB8E0", sw=0.7)
for x, y, w, h, c in [(852, 628, 11, 2.8, "#D9A441"), (843, 652, 11, 2.8, "#D9A441"),
                      (178, 506, 9, 3, "#8DB8E0"), (752, 112, 22, 3.4, "#F08A24"), (782, 113, 5, 2.4, "#FFFFFF"),
                      (398, 91, 11, 2.8, "#D9A441"), (436, 316, 11, 2.8, "#D9A441"),
                      (829, 500, 14, 3, "#5B4A7A"), (388, 640, 6, 4, "#F2C230"), (974, 747, 5, 2.4, "#FFFFFF"),
                      (566, 196, 11, 2.8, "#8DB8E0"), (590, 176, 11, 2.8, "#8DB8E0")]:
    rect(x - w / 2, y - h / 2, x + w / 2, y + h / 2, c, sw=0.7)

# ------------------------------------------------------------------------------------------------- sightlines
# long lanes (designed), with their lengths
LANES = [
    ([(500, 292), (500, 404)], "the Processional 113 m", (522, 372), 0),
    ([(604, 440), (818, 440)], "yard tracks 215 m", (742, 446), 0),
    ([(291, 104), (291, 326)], "Main Street 220 m", (296, 124), -90),
    ([(231, 398), (231, 112)], "", (0, 0), 0),
    ([(40, 496), (104, 496)], "", (0, 0), 0),
    ([(610, 120), (742, 120)], "South Road 130 m", (682, 126), 0),
    ([(340, 505), (438, 505)], "under the skybridge 100 m", (386, 484), 0),
]
for seq, label, at, rot in LANES:
    line(seq, C_LANE, 1.5, dash="2 5")
    if label:
        text(at[0], at[1], label, 10.5, "normal", C_LANE, rot=rot, italic=True)

# nests and their cones: (id, x, y, bearing, width, range)
NESTS = [
    ("N1", 334, 505, -18, 140, 300),
    ("N2", 146, 750, -48, 105, 300),
    ("N3", 504, 284, 100, 100, 230),
    ("N4", 657, 440, 0, 16, 170),
    ("N4b", 657, 440, 180, 16, 110),
    ("N5", 706, 646, 228, 85, 280),
    ("N6", 38, 488, 2, 22, 160),
    ("N6b", 38, 488, 92, 18, 110),
    ("N7", 240, 404, -93, 16, 290),
    ("N7b", 240, 404, -70, 50, 75),
]
for nid, x, y, b, wd, rg in NESTS:
    cone(x, y, b, wd, rg)
add('</g>')

# ------------------------------------------------------------------------------------------------- map frame
x0, y0 = P(0, MAP_H)
add(f'<rect x="{x0}" y="{y0}" width="{MAP_W * S}" height="{MAP_H * S}" fill="none" stroke="{NAVY}" stroke-width="2.5"/>')
for x in range(0, 1001, 100):
    cx, cy = P(x, 0)
    add(f'<line x1="{cx}" y1="{cy}" x2="{cx}" y2="{cy + 7}" stroke="{INK}" stroke-width="1.2"/>')
    text(cx, cy + 22, str(x), 12, design=False, halo=False)
for y in range(0, 881, 100):
    cx, cy = P(0, y)
    add(f'<line x1="{cx - 7}" y1="{cy}" x2="{cx}" y2="{cy}" stroke="{INK}" stroke-width="1.2"/>')
    text(cx - 12, cy + 4, str(y), 12, anchor="end", design=False, halo=False)
# north arrow, wind
ax, ay = P(40, 846)
add(f'<polygon points="{ax},{ay - 22} {ax + 9},{ay + 8} {ax},{ay + 2} {ax - 9},{ay + 8}" fill="{NAVY}"/>')
text(ax, ay + 24, "N", 14, "bold", NAVY, design=False)
line([(984, 858), (900, 858)], "#9A5F33", 3)
cx, cy = P(900, 858)
add(f'<polygon points="{cx - 10},{cy} {cx + 4},{cy - 6} {cx + 4},{cy + 6}" fill="#9A5F33"/>')
text(890, 866, "wind and dust fronts from the east", 11.5, "normal", "#7A4A22", "end", italic=True)

# ------------------------------------------------------------------------------------------------- labels
# open zones
for name, seq, at in OPEN:
    text(at[0], at[1], "open: " + name, 10.5, "bold", "#6B5E36", italic=True)
# majors
MAJOR = [
    (500, 520, "1 THE ANCHOR", "L4 · vault L5"),
    (500, 640, "2 TENSION HALL", "L3"),
    (330, 470, "3 DISPATCH TOWER", "L4"),
    (735, 485, "4 MARSHALLING YARDS", "L2 · shed L3"),
    (780, 212, "5 POD WORKS", "L3"),
    (776, 716, "6 POWER PLANT", "L3"),
    (330, 262, "7 SPINDLE", "L1-L2 · clinic L3"),
    (60, 78, "8 THE DROP", "L3"),
    (535, 258, "9 VISITOR CENTRE", "L2"),
    (218, 560, "10 CREW CAMP", "L1"),
    (60, 804, "11 WEATHER STN", "L2"),
    (905, 50, "12 FREIGHT GATE", "L1"),
    (62, 530, "13 MAIN GATE", "L1"),
]
for x, y, a, b in MAJOR:
    text(x, y, a, 13.5, "bold", NAVY)
    text(x, y - 11, b, 10.5, "normal", "#4A4C6A")
# features
for x, y, s, size, col, rot in [
    (388, 742, "SPOIL BANK +6", 10.5, "#5E4520", 0),
    (352, 598, "batch plant", 10, INK, 0),
    (448, 610, "reel yard", 10, INK, -90),
    (556, 698, "ballast", 10, INK, 0),
    (848, 746, "LAMP HOUSE", 11, NAVY, 0),
    (858, 490, "transfer shed", 10, INK, 0),
    (630, 60, "THE CUT −8", 10.5, "#5E4520", -90),
    (549, 100, "RIM ROAD (shelf, 10 %)", 10.5, "#5E4520", -90),
    (391, 310, "Shift Incline", 10, INK, -90),
    (141, 380, "Camp Hoist", 10, INK, -90),
    (443, 300, "DEPARTURE PLAZA", 10.5, NAVY, 0),
    (577, 153, "coach park", 10, INK, 0),
    (235, 365, "bus depot", 10, INK, 0),
    (259, 188, "market sq.", 10, INK, 0),
    (337, 160, "clinic", 10, "#8E1B2C", 0),
    (132, 328, "allotments", 10, "#44522B", 0),
    (120, 560, "Camp Wash", 10.5, "#7A5A2E", -80),
    (114, 414, "the Notch", 10, "#7A5A2E", 0),
    (700, 836, "COOLING RESERVOIR", 13, "#1F6F7A", 0),
    (200, 250, "FALLEN RIBBON 4", 11, C_RIBBON_EDGE, -34),
    (110, 472, "West Road", 10.5, "#4B463C", 0),
    (438, 800, "Shore Road", 10.5, "#4B463C", 0),
    (884, 240, "Lamp Road", 10.5, "#4B463C", -90),
    (820, 126, "South Road", 10.5, "#4B463C", 0),
    (210, 650, "Camp Rd", 10, "#4B463C", -90),
    (420, 76, "Low Road", 10.5, "#4B463C", 12),
    (44, 700, "patrol track", 10, "#6B5530", -90),
    (958, 200, "patrol track", 10, "#6B5530", -90),
    (132, 734, "bluff +10", 10, "#5E4520", 0),
    (440, 378, "LINE WALL", 9.5, C_WALL, 0),
    (602, 600, "HV line A", 9.5, "#8A6508", 12),
    (948, 380, "HV line B", 9.5, "#8A6508", -90),
    (700, 812, "cooling pipes", 9.5, "#1F6F7A", 26),
]:
    text(x, y, s, size, "bold" if s.isupper() else "normal", col, rot=rot, italic=not s.isupper())
for k, x, y in OUTCROPS:
    text(x, y - 16, k, 10, "bold", "#7A3F22")

# drop zones, extracts
for d, x, y in [("D1", 30, 560), ("D2", 300, 805), ("D3", 590, 795), ("D4", 965, 782), ("D5", 972, 300),
                ("D6", 720, 34), ("D7", 470, 36), ("D8", 28, 300)]:
    badge(x, y, d, C_DROP, "tri", 11)
for xid, x, y, c in [("X1", 500, 470, C_EXTRACT), ("X2", 830, 730, C_EXTRACT_C), ("X3", 962, 88, C_EXTRACT),
                     ("X4", 92, 822, C_EXTRACT_C), ("X5", 337, 173, C_EXTRACT_C), ("X6", 500, 446, C_UPGRADE)]:
    badge(x, y, xid, c, "circle", 11)
# ziplines (built Z1, Z3, Z5; planned Z2, Z4, Z6)
for a, b, n in [((347, 508), (462, 490), "Z1"), ((540, 476), (655, 470), "Z3"), ((418, 262), (468, 300), "Z5"),
                ((500, 232), (410, 200), "Z2"), ((760, 690), (818, 722), "Z4"), ((146, 752), (252, 702), "Z6")]:
    line([a, b], C_ZIP, 1.8, marker="arr")
# foot routes off the roads
for seq in [[(153, 402), (230, 450), (300, 486)], [(590, 790), (540, 760), (502, 742)], [(40, 300), (98, 250), (172, 208)],
            [(470, 40), (420, 86)], [(960, 302), (926, 270), (890, 290)], [(720, 40), (756, 104), (780, 142)],
            [(104, 404), (110, 440), (108, 497)], [(403, 332), (430, 320), (486, 300)], [(300, 800), (240, 742)],
            [(960, 778), (932, 770), (860, 742)], [(34, 552), (24, 510)], [(60, 110), (36, 290)]]:
    line(seq, C_FOOT, 1.6, dash="1 5")

# nests
for nid, x, y in [("N1", 334, 505), ("N2", 146, 750), ("N3", 504, 284), ("N4", 657, 440), ("N5", 706, 646),
                  ("N6", 38, 488), ("N7", 240, 404)]:
    badge(x, y, nid, C_NEST, "diamond", 9.5, fs=9.5)

# small points of interest
SMALL = [
    (1, 178, 516, "The flat tyre", "a water tanker on the West Road, a wheel off, the jack still under it"),
    (2, 75, 625, "Datum Zero", "the survey pillar the Line was staked from, in a ring of whitewashed stones"),
    (3, 108, 488, "The culvert squat", "an Unlinked frame's camp under the West Road, where it crosses the wash"),
    (4, 352, 656, "The batch plant", "the concrete plant that poured the anchor: silos, a conveyor, a mixer truck"),
    (5, 128, 645, "The camp tip", "the camp's burn pit and skip, downwind and outside its fence"),
    (6, 160, 438, "The dropped haul", "a salvager's handcart of stripped coils, a wheel gone; its owner lies 20 m on"),
    (7, 380, 772, "The pipe gang's trench", "the water main left open mid-repair: an excavator, stacked pipe"),
    (8, 445, 830, "The fishing spot", "the keep-alive crew's two chairs, a cool box and a skiff on the bank"),
    (9, 656, 812, "The intake pump house", "pumps reservoir water to the plant; the pipes start here"),
    (10, 906, 470, "The Last Queue", "buses and cars abandoned nose to tail up the Lamp Road on the night of the Hush"),
    (11, 968, 757, "Shore Gate", "chained shut, a security pickup nosed against it, bolt cutters in the sand"),
    (12, 962, 440, "The Drift", "eleven years of sand over the east fence; a patrol pickup buried to its roof"),
    (13, 829, 512, "The runaway wagon", "shunted through the buffers by a yard robot with nobody to stop it"),
    (14, 925, 265, "The Stand", "a dead cargo walker, and the ring of pods two frames dragged together to fight it"),
    (15, 760, 98, "The low-loader", "a car wall section stranded on flat tyres, half cut up by salvagers"),
    (16, 668, 236, "The salvage camp", "a Claimant crew's camp in the lee of the Pod Works; the machines found it"),
    (17, 440, 328, "The Plaza stop", "the site shuttle bus still at its stop, doors open, by the ticket kiosks"),
    (18, 414, 340, "Car Six memorial", "hard hats on the rim rail where the ribbon went over"),
    (19, 291, 62, "The cordon", "TOWN CLOSED: the Authority's checkpoint on the Low Road, from the Parting"),
    (20, 398, 80, "The bus that stopped", "an evacuation bus, bonnet up, bags still on its roof, short of the Rim Road"),
    (21, 132, 300, "The allotments", "Spindle's garden plots: shade nets, a water tank, a wheelbarrow"),
    (22, 108, 134, "The clubhouse", "the pitch's hut; the recovery crew slept here"),
]
for n, x, y, _, _ in SMALL:
    badge(x, y, str(n), C_SMALL, "circle", 8.5, fs=9.5)

# ------------------------------------------------------------------------------------------------- right panel
PX = 1478
add(f'<rect x="{PX}" y="108" width="{W - PX - 24}" height="{H - 132}" rx="10" fill="#FFFDF6" stroke="{NAVY}" stroke-width="1.8"/>')
yy = 140
text(PX + 18, yy, "HOW TO READ IT", 17, "bold", NAVY, "start", design=False, halo=False)
yy += 14


def lrow(draw, label, sub=None):
    global yy
    yy += 26
    draw(PX + 36, yy - 5)
    text(PX + 68, yy, label, 13, "bold", INK, "start", design=False, halo=False)
    if sub:
        yy += 15
        text(PX + 68, yy, sub, 11.5, "normal", "#4A4C6A", "start", design=False, halo=False)


def sw(stroke, w, dash=None):
    def f(x, y):
        da = f' stroke-dasharray="{dash}"' if dash else ""
        add(f'<line x1="{x - 16}" y1="{y}" x2="{x + 16}" y2="{y}" stroke="{stroke}" stroke-width="{w}"{da}/>')
    return f


def sb(label, fill, shape, fg="#FFFFFF"):
    return lambda x, y: badge(x, y, label, fill, shape, 9.5, fg, design=False, fs=9.5)


def sbox(fill, stroke=INK, dash=None, pattern=False):
    def f(x, y):
        da = f' stroke-dasharray="{dash}"' if dash else ""
        add(f'<rect x="{x - 15}" y="{y - 8}" width="30" height="16" fill="{fill}" stroke="{stroke}" stroke-width="1.2"{da}/>')
    return f


COL2 = 430
y_start = yy
lrow(sb("7", C_SMALL, "circle"), "Small point of interest", "one story each; the list is below")
lrow(sb("N1", C_NEST, "diamond"), "Sniper nest and its view cone", "red wedge: what it sees, to its range")
lrow(sw(C_LANE, 1.8, "2 5"), "Long lane, on purpose", "the only straight views over 100 m")
lrow(sbox("url(#open)", C_OPEN, "3 4"), "Open on purpose", "crossed past a story or a fold every 60-90 m")
lrow(sw(C_FENCE, 2, "1 4"), "Fence (chain link)", "the Boundary, the Line fence, compounds")
lrow(sw(C_WALL, 4), "The Line wall (precast, 3 m)", "the public south face; blocks the view in")
lrow(sb("G", "#FFFFFF", "square", NAVY), "Gate or checkpoint", "red cross: a breach in a fence or wall")
lrow(sw(C_ROAD, 7), "Asphalt road", "pale: gravel road; tan dashes: dirt track")
yy_left = yy
yy = y_start
PXS = PX
PX = PX + COL2
lrow(sw(C_RAIL, 2), "Rail", "the yards, the spur, the Cut, the works dock")
lrow(sw(C_POWER, 1.8, "10 3 2 3"), "Power line", "squares: lattice pylons; dots: pole lines")
lrow(sw(C_WATERLINE, 3), "Water", "pipes on saddles; dashes: the buried main")
lrow(sw(C_RIBBON_EDGE, 6), "Fallen Ribbon 4", "walkable, 4 m wide; crushed lots are dotted")
lrow(sb("D1", C_DROP, "tri"), "Drop zone (unchanged)", "each lands on a road or the patrol track")
lrow(sb("X1", C_EXTRACT, "circle"), "Extract (unchanged)", "orange: conditional; purple X6: TETHER CLAMP")
lrow(sw(C_ZIP, 2), "Zipline Z1-Z6", "as MAP.md 7.2")
lrow(sw(C_FOOT, 1.8, "1 5"), "Foot route off the roads", "worn paths, the wash, the stairs")
PX = PXS
yy = max(yy, yy_left) + 34

text(PX + 18, yy, "SMALL POINTS OF INTEREST", 17, "bold", NAVY, "start", design=False, halo=False)
yy += 10
for n, x, y, name, story in SMALL:
    yy += 27
    badge(PX + 34, yy - 5, str(n), C_SMALL, "circle", 9.5, design=False, fs=9.5)
    text(PX + 54, yy - 3, name, 13, "bold", INK, "start", design=False, halo=False)
    text(PX + 54, yy + 11, story, 11.2, "normal", "#4A4C6A", "start", design=False, halo=False)
    yy += 8

yy += 40
text(PX + 18, yy, "SNIPER NESTS", 17, "bold", NAVY, "start", design=False, halo=False)
yy += 8
NEST_ROWS = [
    ("N1", "Ops deck, Dispatch Tower (+30)", "east and south only: the storm shutters are down west and north"),
    ("N2", "Weather mast half-deck (+22)", "south-east over the camp; the spoil bank hides the hall"),
    ("N3", "Visitor Centre roof (+12)", "up the Processional; its plant room blinds the east"),
    ("N4", "Signal cabin on the yard gantry (+10)", "along the tracks, east and west; sheet walls"),
    ("N5", "Lamp techs' deck, turbine hall roof (+20)", "south-west to the Tension Bay and the north tracks"),
    ("N6", "Main Gate watchtower (+7)", "down the West Road to the culvert, and up the fence"),
    ("N7", "The rim hide (0, above −14)", "an Unlinked marksman's tarp: one street and the depot"),
]
for nid, name, what in NEST_ROWS:
    yy += 27
    badge(PX + 34, yy - 5, nid, C_NEST, "diamond", 9, design=False, fs=9)
    text(PX + 54, yy - 3, name, 13, "bold", INK, "start", design=False, halo=False)
    text(PX + 54, yy + 11, what, 11.2, "normal", "#4A4C6A", "start", design=False, halo=False)
    yy += 8

# ------------------------------------------------------------------------------------------------- bottom strip
BY = OY + 44
add(f'<rect x="{OX}" y="{BY}" width="{MAP_W * S}" height="{H - BY - 24}" rx="10" fill="#FFFDF6" stroke="{NAVY}" stroke-width="1.8"/>')
text(OX + 18, BY + 30, "THE STORY, IN LAYERS", 16, "bold", NAVY, "start", design=False, halo=False)
LAYERS = [
    ("#B9B3A6", "Years 95-110 · built", "crew camp, batch plant, spoil bank, Datum Zero"),
    ("#F7D9A8", "110-126 · the Line runs", "fences and gates, yards, plant, Processional, Spindle"),
    ("#2F6FB5", "126 · the Parting", "Ribbon 4 and Car Six; the cordon, the Drop, the memorial"),
    ("#7FE3FF", "128 · the Hush", "the Last Queue to the Lamp House; Shore Gate"),
    ("#D2691E", "133-139 · salvagers", "the dropped haul, the salvage camp, the Stand, the squat"),
    ("#EBCB8E", "eleven years of wind", "the Drift, the runaway wagon, sand against every east wall"),
]
for i, (c, a, b) in enumerate(LAYERS):
    x = OX + 18 + (i % 3) * 462
    y = BY + 58 + (i // 3) * 46
    add(f'<rect x="{x}" y="{y - 13}" width="18" height="18" rx="3" fill="{c}" stroke="{INK}" stroke-width="1.2"/>')
    text(x + 28, y - 1, a, 13, "bold", INK, "start", design=False, halo=False)
    text(x + 28, y + 15, b, 11.5, "normal", "#4A4C6A", "start", design=False, halo=False)
text(OX + 18, BY + 158, "HOW FAR YOU SEE A FRAME", 16, "bold", NAVY, "start", design=False, halo=False)
WX = OX + 18
for i, (lbl, m, c) in enumerate([("morning haze (most of the raid)", 320, "#E9C46A"),
                                  ("dusty day (a raid variant)", 220, "#D9A441"),
                                  ("dust front, 75 s every 7-9 min", 140, "#B8793A"),
                                  ("front on a dusty day", 90, "#8E5A2A")]):
    y = BY + 176 + i * 22
    add(f'<rect x="{WX}" y="{y}" width="{m * S:.0f}" height="15" fill="{c}" stroke="{INK}" stroke-width="1"/>')
    text(WX + m * S + 10, y + 12, f"{m} m · {lbl}", 12, "normal", INK, "start", design=False, halo=False)
text(WX + 760, BY + 186, "Bars are to the map's scale. The layout blocks first: no ground view passes", 12, "normal",
     "#4A4C6A", "start", design=False, halo=False)
text(WX + 760, BY + 204, "250 m and no nest sees past 300 m, in any weather. The Line, the car's lamps, the", 12,
     "normal", "#4A4C6A", "start", design=False, halo=False)
text(WX + 760, BY + 222, "tower's mast and the Lamp House beam stay visible as silhouettes through all of it.", 12,
     "normal", "#4A4C6A", "start", design=False, halo=False)

add("</svg>")
with open(os.path.join(OUT, "story_plan.svg"), "w", encoding="utf-8") as f:
    f.write("\n".join(out))


def render(name, w, h):
    svg = os.path.join(OUT, name + ".svg").replace("\\", "/")
    png = os.path.join(OUT, name + ".png")
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--screenshot={png}",
                    f"--window-size={w},{h}", "--default-background-color=FFFFFFFF", f"file:///{svg}"], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print("wrote", png)


render("story_plan", W, H)

# ------------------------------------------------------------------------------------------------- before / after
# Today's top-down capture is ortho, 1600 m across 1600 px, centred on design (500, 440): 1 px = 1 m.
top = Image.open(os.path.join(REPO, "art", "mocks", "maps", "plumb_line", "capture", "top.png")).convert("RGB")
before = top.crop((300, 10, 1300, 890))                      # design x 0..1000, y 880..0
plan = Image.open(os.path.join(OUT, "story_plan.png")).convert("RGB")
mx0, my0 = int(OX), int(OY - MAP_H * S)
after = plan.crop((mx0, my0, mx0 + int(MAP_W * S), my0 + int(MAP_H * S)))
before = before.resize(after.size, Image.LANCZOS)
pad, head = 24, 86
sheet = Image.new("RGB", (after.width * 2 + pad * 3, after.height + head + pad), "#FBF6EC")
d = ImageDraw.Draw(sheet)
try:
    big = ImageFont.truetype("segoeuib.ttf", 30)
    small = ImageFont.truetype("segoeui.ttf", 17)
except OSError:
    big = small = ImageFont.load_default()
d.text((pad, 14), "SKYFOOT today", font=big, fill=NAVY)
d.text((pad, 54), "top.png, 2026-12-08: no roads between places, no fence, a grid town, 954 cover and dressing pieces on "
       "an even grid", font=small, fill="#33344F")
d.text((pad * 2 + after.width, 14), "SKYFOOT as a place", font=big, fill=NAVY)
d.text((pad * 2 + after.width, 54), "story_plan: the same buildings, tied together by roads, fences, power, water and "
       "what happened here", font=small, fill="#33344F")
sheet.paste(before, (pad, head))
sheet.paste(after, (pad * 2 + after.width, head))
for x in (pad, pad * 2 + after.width):
    d.rectangle((x, head, x + after.width - 1, head + after.height - 1), outline=NAVY, width=3)
sheet.save(os.path.join(OUT, "story_before_after.png"))
print("wrote story_before_after.png")
