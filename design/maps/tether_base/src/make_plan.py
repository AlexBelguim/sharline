"""Draws the tether base's plan (plan.svg) and side section (section.svg), then renders both to PNG with headless
Chrome. Run from anywhere:  python make_plan.py

Design frame: x east, y north, z up, metres; origin at the map's south-west corner (MAP.md "Size and frame").
Every coordinate here is the one MAP.md uses: change both together.
"""

import math
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
CHROME = "C:/Program Files/Google/Chrome/Application/chrome.exe"

# ---------------------------------------------------------------------------------------------------------- plan
W, H = 2000, 1680
S = 1.40                      # px per metre
OX, OY = 46, 1400             # canvas position of design (0, 0)
MAP_W, MAP_H = 1000, 880

NAVY = "#141633"
INK = "#1B1E3D"


def P(x, y):
    return OX + x * S, OY - y * S


def pts(seq):
    return " ".join(f"{P(x, y)[0]:.1f},{P(x, y)[1]:.1f}" for x, y in seq)


def path_d(seq, close=False):
    d = "M " + " L ".join(f"{P(x, y)[0]:.1f} {P(x, y)[1]:.1f}" for x, y in seq)
    return d + (" Z" if close else "")


out = []
add = out.append


def text(x, y, s, size=16, weight="normal", fill=INK, anchor="middle", design=True, italic=False, halo=True, rot=0):
    if design:
        x, y = P(x, y)
    st = ' font-style="italic"' if italic else ""
    tr = f' transform="rotate({rot} {x:.1f} {y:.1f})"' if rot else ""
    h = (f' stroke="#FFFDF6" stroke-width="{max(3, size * 0.28):.1f}" stroke-linejoin="round" paint-order="stroke"'
         if halo else "")
    add(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
        f'text-anchor="{anchor}"{st}{h}{tr}>{s}</text>')


def rect(x0, y0, x1, y1, fill, stroke=INK, sw=1.5, rx=0, dash=None, opacity=1.0):
    a, b = P(x0, y1)
    c, d = P(x1, y0)
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<rect x="{a:.1f}" y="{b:.1f}" width="{c - a:.1f}" height="{d - b:.1f}" rx="{rx}" fill="{fill}" '
        f'fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{sw}"{da}/>')


def circle(x, y, r, fill, stroke=INK, sw=1.5, dash=None, opacity=1.0, design_r=True):
    cx, cy = P(x, y)
    rr = r * S if design_r else r
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{rr:.1f}" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" '
        f'stroke-width="{sw}"{da}/>')


def poly(seq, fill, stroke=INK, sw=1.5, dash=None, opacity=1.0):
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<polygon points="{pts(seq)}" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{sw}"{da}/>')


def line(seq, stroke, sw=2.0, dash=None, marker=None, opacity=1.0, cap="round"):
    da = f' stroke-dasharray="{dash}"' if dash else ""
    mk = f' marker-end="url(#{marker})"' if marker else ""
    add(f'<path d="{path_d(seq)}" fill="none" stroke="{stroke}" stroke-width="{sw}" stroke-linecap="{cap}" '
        f'stroke-linejoin="round" stroke-opacity="{opacity}"{da}{mk}/>')


def badge(x, y, label, fill, shape="circle", size=15, fg="#FFFFFF", design=True):
    """A coded marker: X extracts (circle), D drop pods (triangle), M movers (diamond), I switches (square)."""
    cx, cy = P(x, y) if design else (x, y)
    r = size
    if shape == "circle":
        add(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r}" fill="{fill}" stroke="{NAVY}" stroke-width="2.2"/>')
    elif shape == "tri":
        add(f'<polygon points="{cx:.1f},{cy - r * 1.15:.1f} {cx + r:.1f},{cy + r * 0.75:.1f} {cx - r:.1f},{cy + r * 0.75:.1f}" '
            f'fill="{fill}" stroke="{NAVY}" stroke-width="2.2"/>')
        cy += 3
    elif shape == "diamond":
        add(f'<polygon points="{cx:.1f},{cy - r * 1.2:.1f} {cx + r * 1.2:.1f},{cy:.1f} {cx:.1f},{cy + r * 1.2:.1f} {cx - r * 1.2:.1f},{cy:.1f}" '
            f'fill="{fill}" stroke="{NAVY}" stroke-width="2.2"/>')
    elif shape == "square":
        add(f'<rect x="{cx - r:.1f}" y="{cy - r:.1f}" width="{2 * r}" height="{2 * r}" rx="3" fill="{fill}" '
            f'stroke="{NAVY}" stroke-width="2.2"/>')
    elif shape == "hex":
        p = " ".join(f"{cx + r * 1.15 * math.cos(math.radians(a)):.1f},{cy + r * 1.15 * math.sin(math.radians(a)):.1f}"
                     for a in range(0, 360, 60))
        add(f'<polygon points="{p}" fill="{fill}" stroke="{NAVY}" stroke-width="2.2"/>')
    fs = 13 if len(label) > 2 else 14
    add(f'<text x="{cx:.1f}" y="{cy + 5:.1f}" font-size="{fs}" font-weight="bold" fill="{fg}" text-anchor="middle">{label}</text>')


# --- colours
C_OUT = "#D2C7B0"
C_PLATEAU = "#F1E6CA"
C_LOWER = "#E3CC9D"
C_RIM = "#9A5F33"
C_WATER = "#A9DCE1"
C_CUT = "#D9BF90"
C_BLD = "#C9C0AE"
C_RIBBON = "#E9F0F6"
C_RIBBON_EDGE = "#2F6FB5"
C_RAIL = "#7A4FA8"
C_ZIP = "#1E9E5A"
C_JET = "#F08A24"
C_SLIDE = "#2E8FD6"
C_EXTRACT = "#26B36A"
C_EXTRACT_C = "#F0A12A"
C_DROP = "#2F6FB5"
C_MOVER = "#C2338F"
C_SWITCH = "#F2C230"
C_ENEMY = "#D23B33"
C_BOSS = "#8E1B2C"
C_SIGHT = "#D23B33"

ZONE = {
    "anchor": "#F7D9A8",
    "tension": "#E9C8F0",
    "tower": "#F5C9C0",
    "yards": "#CFE3F7",
    "pod": "#D4E9D0",
    "power": "#C8EEE9",
    "town": "#F8E7B0",
    "drop": "#F2C9B3",
    "camp": "#E6E1CF",
    "weather": "#DCE7F2",
    "visitor": "#F3DDE6",
    "plaza": "#F7E8CF",
}

# --- geometry (design metres) --------------------------------------------------------------------------------
RIM = [(0, 420), (160, 402), (300, 372), (420, 325), (468, 270), (476, 200), (520, 120), (560, 60), (575, 0)]
LOWER = [(0, 0)] + RIM[::-1][:0] + [(575, 0)] + RIM[::-1][1:] + [(0, 420)]
RESERVOIR = [(360, 880), (380, 846), (470, 826), (600, 818), (900, 815), (1000, 812), (1000, 880)]
BLUFF = [(40, 700), (230, 710), (250, 790), (210, 860), (60, 860), (30, 780)]
CUT = [(615, 0), (645, 0), (645, 330), (615, 330)]

RIBBON = [(446, 432), (420, 404), (392, 374), (360, 344), (318, 308), (282, 274), (246, 238), (214, 204),
          (180, 176), (150, 150), (122, 128), (100, 112)]
ROPE_A, ROPE_B = (250, 228), (318, 540)

SHUTTLE_OUT = [(770, 200), (700, 200), (645, 205), (630, 225), (630, 330), (640, 380), (645, 430), (630, 458),
               (600, 470), (572, 470)]
SHUTTLE_LOOP = [(640, 455), (680, 488), (760, 528), (860, 560), (918, 540), (932, 470), (912, 380), (860, 345),
                (760, 334), (680, 334), (645, 330)]

# ---------------------------------------------------------------------------------------------------------- draw
add(f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
    f'font-family="Segoe UI, Arial, Helvetica, sans-serif">')
add("""<defs>
<marker id="arrZip" markerWidth="10" markerHeight="10" refX="7" refY="5" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L10,5 L0,10 z" fill="#1E9E5A"/></marker>
<marker id="arrRail" markerWidth="12" markerHeight="12" refX="8" refY="6" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L12,6 L0,12 z" fill="#7A4FA8"/></marker>
<marker id="arrJet" markerWidth="10" markerHeight="10" refX="7" refY="5" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L10,5 L0,10 z" fill="#F08A24"/></marker>
<marker id="arrSlide" markerWidth="10" markerHeight="10" refX="7" refY="5" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L10,5 L0,10 z" fill="#2E8FD6"/></marker>
<marker id="arrBoss" markerWidth="10" markerHeight="10" refX="7" refY="5" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L10,5 L0,10 z" fill="#8E1B2C"/></marker>
<marker id="arrWind" markerWidth="14" markerHeight="14" refX="9" refY="7" orient="auto" markerUnits="userSpaceOnUse">
  <path d="M0,0 L14,7 L0,14 z" fill="#9A5F33"/></marker>
<pattern id="hatchBoss" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <line x1="0" y1="0" x2="0" y2="10" stroke="#8E1B2C" stroke-width="2.4" stroke-opacity="0.45"/></pattern>
<pattern id="hatchRim" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(30)">
  <line x1="0" y1="0" x2="0" y2="8" stroke="#9A5F33" stroke-width="2"/></pattern>
</defs>""")
add(f'<rect x="0" y="0" width="{W}" height="{H}" fill="#FBF7EE"/>')

# title
text(46, 52, "THE ORBITAL TETHER BASE  ·  layout plan (proposal)", 34, "bold", NAVY, "start", design=False, halo=False)
text(46, 86, "Working name PLUMB LINE · the big planet, equatorial highland · 1000 × 880 m · x east, y north, metres from "
             "the south-west corner · heights z in metres above the plateau (datum 0)", 17, "normal", "#4A4B66",
     "start", design=False, halo=False)

# map frame
rect(0, 0, MAP_W, MAP_H, C_OUT, NAVY, 2)
# playable plateau (inside the boundary fence)
BOUND = [(14, 14), (986, 14), (986, 806), (900, 808), (600, 812), (470, 820), (380, 838), (250, 866), (20, 866)]
poly(BOUND, C_PLATEAU, NAVY, 0)
poly(LOWER, C_LOWER, "none", 0)
poly(BLUFF, "#E9DCBA", C_RIM, 1.5, dash="5 4")
poly(RESERVOIR, C_WATER, "#4C9CA6", 2)
text(720, 850, "COOLING RESERVOIR (water: the north edge)", 17, "bold", "#1F6670", halo=False)

# the escarpment rim
add(f'<path d="{path_d(RIM)}" fill="none" stroke="{C_RIM}" stroke-width="7" stroke-linejoin="round"/>')
add(f'<path d="{path_d([(x + 6, y - 7) for x, y in RIM])}" fill="none" stroke="url(#hatchRim)" stroke-width="12"/>')
text(132, 425, "THE RIM: 14 m escarpment", 15, "bold", C_RIM, rot=-6)
text(20, 372, "LOWER TERRACE  z -14", 18, "bold", "#8A6A3C", anchor="start")
text(790, 92, "PLATEAU  z 0", 18, "bold", "#8A6A3C")

# the Cut (freight cutting)
poly(CUT, C_CUT, C_RIM, 1.5)
for xx in (624, 636):
    line([(xx, 0), (xx, 330)], "#6E5A44", 1.2)
text(630, 100, "THE CUT  z -8", 14, "bold", "#6E5A44", rot=-90)

# zones -----------------------------------------------------------------------------------------------------------
# Spindle (worker town)
TOWN = [(170, 110), (430, 110), (448, 250), (392, 322), (290, 352), (170, 368)]
poly(TOWN, ZONE["town"], "#B08A2A", 2, opacity=0.75)
for (x0, y0, x1, y1) in [(185, 125, 225, 160), (240, 125, 300, 150), (315, 125, 360, 165), (375, 125, 420, 160),
                         (185, 180, 225, 215), (300, 175, 345, 205), (365, 180, 420, 215), (185, 240, 230, 290),
                         (290, 240, 335, 270), (355, 235, 405, 275), (200, 305, 260, 345), (285, 290, 330, 330),
                         (345, 285, 385, 310)]:
    rect(x0, y0, x1, y1, C_BLD, INK, 1.2)
rect(232, 212, 282, 232, "#E7D9A4", INK, 1.2)  # market square
text(300, 92, "SPINDLE  (worker town) · L1-L2, clinic L3", 18, "bold", "#7A5A10")
# The Drop
circle(95, 108, 64, ZONE["drop"], "#A0522D", 2, opacity=0.8)
rect(80, 96, 112, 120, "#9C8F86", INK, 1.5)
text(95, 186, "THE DROP", 18, "bold", "#7A2E12")
text(95, 172, "Car Six wreck · L3", 13, "normal", "#7A2E12")
# Visitor Centre
rect(482, 222, 590, 298, ZONE["visitor"], "#A04A72", 2, rx=6, opacity=0.85)
rect(495, 240, 560, 285, C_BLD, INK, 1.2)
text(536, 212, "VISITOR CENTRE · L2", 15, "bold", "#7E2A55")
# Departure Plaza / Processional
rect(482, 300, 530, 398, ZONE["plaza"], "#A07A3A", 1.5, opacity=0.9)
text(506, 352, "PROCESSIONAL", 13, "bold", "#7A5A20", rot=-90)
# Pod Works
rect(660, 120, 905, 300, ZONE["pod"], "#3E8A4A", 2, rx=8, opacity=0.75)
rect(690, 150, 870, 270, C_BLD, INK, 1.8)
line([(690, 210), (870, 210)], "#3E8A4A", 1.5, dash="10 6")
text(780, 286, "POD WORKS (assembly hangar) · L3", 16, "bold", "#245E2E")
text(780, 160, "half-built car on stands", 13, "italic", "#245E2E", italic=True)
# Marshalling yards
rect(655, 320, 965, 605, ZONE["yards"], "#3A6EA8", 2, rx=8, opacity=0.7)
for yy in (350, 372, 394, 416):
    line([(700, yy), (900, yy)], "#5C7FA8", 1.0)
for (x0, y0) in [(705, 425), (735, 425), (765, 425), (705, 455), (765, 455), (850, 430), (880, 430), (850, 470),
                 (720, 560), (750, 560), (880, 580)]:
    rect(x0, y0, x0 + 20, y0 + 16, "#A9C2DE", INK, 1.0)
rect(780, 505, 830, 540, C_BLD, INK, 1.5)
text(805, 498, "transfer shed L3", 13, "italic", "#1E4A7A", italic=True)
text(950, 586, "MARSHALLING YARDS · L2", 16, "bold", "#1E4A7A", anchor="end")
# Power plant
rect(660, 618, 925, 805, ZONE["power"], "#2A8F86", 2, rx=8, opacity=0.75)
rect(680, 640, 780, 700, C_BLD, INK, 1.6)
circle(722, 768, 15, "#B9D9D4", INK, 1.4)
circle(760, 778, 15, "#B9D9D4", INK, 1.4)
circle(830, 730, 22, "#E8FBFF", "#2A8F86", 3)
text(730, 712, "turbine hall", 13, "italic", "#14605A", italic=True)
text(868, 700, "LAMP HOUSE", 14, "bold", "#14605A", anchor="start")
text(790, 626, "POWER PLANT · L3", 16, "bold", "#14605A")
# Crew camp
rect(150, 560, 290, 700, ZONE["camp"], "#7A7050", 2, rx=6, opacity=0.85)
for (x0, y0) in [(165, 575), (165, 610), (165, 645), (225, 575), (225, 610), (225, 645)]:
    rect(x0, y0, x0 + 45, y0 + 22, C_BLD, INK, 1.0)
circle(275, 688, 6, "#B9B0A0", INK, 1.2)
text(220, 545, "CREW CAMP · L1", 15, "bold", "#5A5030")
# Weather station
circle(130, 782, 58, ZONE["weather"], "#4A6A9A", 2, opacity=0.85)
circle(145, 790, 5, "#7A8AA8", INK, 1.5)
circle(108, 760, 10, "#FFFFFF", INK, 1.2)
text(196, 742, "WEATHER STATION · L2", 15, "bold", "#2C4A7A", anchor="start")
# Tower zone
rect(280, 490, 385, 600, ZONE["tower"], "#B0483A", 2, rx=6, opacity=0.8)
rect(315, 525, 345, 555, "#B39B95", INK, 2.2)
text(332, 610, "DISPATCH TOWER · L4", 16, "bold", "#8A2A1E")
# Tension hall
rect(472, 545, 528, 702, ZONE["tension"], "#7A3E9A", 2, opacity=0.9)
rect(452, 702, 548, 752, "#DDB8E8", "#7A3E9A", 2)
for yy in (575, 605, 635, 665):
    rect(486, yy, 514, yy + 14, "#A57BBD", INK, 1.2)
text(552, 650, "TENSION HALL  z -6 · L3", 15, "bold", "#5A2478", anchor="start")
text(552, 634, "counterweight sledges (M2)", 13, "italic", "#5A2478", anchor="start", italic=True)
text(500, 760, "TENSION BAY", 13, "bold", "#5A2478")

# Anchor
circle(500, 470, 70, ZONE["anchor"], "#B0701A", 3, opacity=0.95)
circle(500, 470, 52, "#F9E7C4", "#B0701A", 1.5, dash="6 4")
circle(500, 470, 20, "#FFFFFF", NAVY, 2.5)
circle(500, 470, 9, "#DDE6EE", C_RIBBON_EDGE, 3)
for a in (45, 135, 225, 315):
    xx = 500 + 60 * math.cos(math.radians(a))
    yy = 470 + 60 * math.sin(math.radians(a))
    circle(xx, yy, 6, "#B9A27A", INK, 1.4)
text(585, 528, "THE ANCHOR", 20, "bold", "#7A4500", anchor="start")
text(585, 511, "platform +12 · L4 · vault L5", 13, "bold", "#7A4500", anchor="start")

# the fallen ribbon (Ribbon 4)
add(f'<path d="{path_d(RIBBON)}" fill="none" stroke="{C_RIBBON_EDGE}" stroke-width="11" stroke-linejoin="round" stroke-linecap="round"/>')
add(f'<path d="{path_d(RIBBON)}" fill="none" stroke="{C_RIBBON}" stroke-width="6" stroke-linejoin="round" stroke-linecap="round"/>')
text(196, 252, "FALLEN RIBBON 4", 14, "bold", C_RIBBON_EDGE, rot=-43)

# skybridge
line([(345, 535), (434, 492)], "#5A4A40", 7, cap="butt")
line([(345, 535), (434, 492)], "#E9E1D2", 3.5, cap="butt")
text(392, 528, "skybridge +12", 12, "italic", "#5A4A40", italic=True, rot=-26)

# ropeway (M4)
line([ROPE_A, ROPE_B], "#444", 2.5, dash="12 5")
for t in (0.33, 0.66):
    x = ROPE_A[0] + (ROPE_B[0] - ROPE_A[0]) * t
    y = ROPE_A[1] + (ROPE_B[1] - ROPE_A[1]) * t
    rect(x - 4, y - 4, x + 4, y + 4, "#888", INK, 1)
rect(240, 218, 262, 238, "#D4C9B4", INK, 1.5)
text(305, 470, "SKYLINE ropeway", 13, "bold", "#333", rot=-75)

# rail: shuttle (M3)
line(SHUTTLE_OUT, C_RAIL, 4.5, marker="arrRail")
line(SHUTTLE_LOOP, C_RAIL, 3, dash="10 6", marker="arrRail")
text(950, 505, "shuttle loop", 13, "bold", C_RAIL, rot=-80)

# boss area + patrol
poly([(280, 490), (385, 490), (440, 505), (470, 545), (530, 545), (532, 702), (470, 702), (440, 560), (385, 600),
      (280, 600)], "url(#hatchBoss)", C_BOSS, 2, dash="8 5")
line([(332, 548), (345, 535), (434, 492), (470, 480), (488, 500), (500, 530), (500, 690)], C_BOSS, 3, dash="3 6",
     marker="arrBoss")

# ziplines
ZIPS = [("Z1", (342, 532), (436, 482)), ("Z2", (488, 262), (392, 250)), ("Z3", (568, 482), (680, 500)),
        ("Z4", (762, 682), (812, 718)), ("Z5", (425, 296), (484, 330)), ("Z6", (146, 788), (222, 698))]
for name, a, b in ZIPS:
    line([a, b], C_ZIP, 3.5, marker="arrZip")
    mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    text(mx + 4, my - 12, name, 13, "bold", C_ZIP)
# jet hops
JETS = [("J1", (424, 300), (447, 306)), ("J2", (465, 470), (446, 470)), ("J3", (300, 360), (306, 381)),
        ("J4", (870, 445), (880, 478))]
for name, a, b in JETS:
    line([a, b], C_JET, 4, marker="arrJet")
    text(a[0] - 4, a[1] + 8, name, 13, "bold", "#B05A00", anchor="end")
# slides
line([(440, 426), (392, 374), (360, 344), (330, 318)], C_SLIDE, 4, dash="2 7", marker="arrSlide")
text(452, 404, "SL1 ribbon run", 13, "bold", C_SLIDE, anchor="start")
line([(506, 296), (506, 312)], C_SLIDE, 4, dash="2 7", marker="arrSlide")

# long sightlines
SIGHTS = [((332, 540), (470, 480), "150 m"), ((536, 262), (500, 400), "140 m"), ((650, 340), (650, 600), "260 m"),
          ((145, 790), (318, 548), "300 m"), ((830, 730), (700, 600), "185 m")]
for a, b, lab in SIGHTS:
    line([a, b], C_SIGHT, 1.6, dash="1 5", opacity=0.9)

# movers (M)
MOVERS = [("M1", 500, 470), ("M2", 540, 600), ("M3", 690, 205), ("M4", 292, 420), ("M5", 452, 520),
          ("M5", 548, 420), ("M6", 750, 228), ("M7", 960, 760)]
for lab, x, y in MOVERS:
    badge(x, y, lab, C_MOVER, "diamond", 12)
# switches (I)
for lab, x, y in [("I1", 705, 660), ("I2", 485, 690), ("I3", 300, 530), ("I4", 520, 455)]:
    badge(x, y, lab, C_SWITCH, "square", 12, fg=NAVY)
# extracts (X)
EXTRACTS = [("X1", 500, 490, C_EXTRACT), ("X2", 830, 755, C_EXTRACT_C), ("X3", 962, 88, C_EXTRACT),
            ("X4", 92, 822, C_EXTRACT_C), ("X5", 330, 160, C_EXTRACT_C)]
for lab, x, y, c in EXTRACTS:
    circle(x, y, 22, "none", c, 3, design_r=False)
    badge(x, y, lab, c, "circle", 15)
text(530, 494, "CLIMBER", 15, "bold", "#137A44", anchor="start")
text(962, 118, "FREIGHT GATE", 13, "bold", "#137A44")
text(60, 822, "BALLOON", 13, "bold", "#9A5A00", anchor="end")
text(330, 136, "CLINIC ROOF", 13, "bold", "#9A5A00")
# drop pods (D)
for lab, x, y in [("D1", 30, 560), ("D2", 300, 805), ("D3", 590, 795), ("D4", 965, 782), ("D5", 972, 300),
                  ("D6", 720, 34), ("D7", 470, 36), ("D8", 28, 300)]:
    badge(x, y, lab, C_DROP, "tri", 14)
# enemy groups (E) and the boss
for lab, x, y in [("E1", 720, 470), ("E2", 880, 400), ("E3", 260, 180), ("E4", 220, 630), ("E5", 566, 398),
                  ("E6", 820, 230), ("E7", 900, 680), ("E8", 470, 620)]:
    badge(x, y, lab, C_ENEMY, "circle", 12)
badge(332, 568, "B", C_BOSS, "hex", 15)

# wind arrow
add(f'<path d="M {P(985, 860)[0]:.0f} {P(985, 860)[1]:.0f} L {P(900, 860)[0]:.0f} {P(900, 860)[1]:.0f}" '
    f'stroke="#9A5F33" stroke-width="5" marker-end="url(#arrWind)"/>')
text(990, 838, "prevailing wind and dust fronts from the east", 13, "bold", "#9A5F33", anchor="end")

# section line A-A'
SECT = [(60, 100), (330, 300), (500, 470), (820, 720)]
line(SECT, NAVY, 1.8, dash="14 5 3 5", opacity=0.8)
text(48, 92, "A", 18, "bold", NAVY)
text(842, 716, "A'", 18, "bold", NAVY, anchor="start")

# grid ticks every 100 m
for gx in range(0, MAP_W + 1, 100):
    x, y = P(gx, 0)
    add(f'<line x1="{x:.1f}" y1="{y:.1f}" x2="{x:.1f}" y2="{y + 8:.1f}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(x, y + 24, str(gx), 13, "normal", "#4A4B66", design=False, halo=False)
for gy in range(0, MAP_H + 1, 100):
    x, y = P(0, gy)
    add(f'<line x1="{x - 8:.1f}" y1="{y:.1f}" x2="{x:.1f}" y2="{y:.1f}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(x - 10, y + 5, str(gy), 13, "normal", "#4A4B66", "end", design=False, halo=False)

# scale bar
sx, sy = P(20, -52)
add(f'<rect x="{sx:.1f}" y="{sy - 10:.1f}" width="{100 * S:.1f}" height="10" fill="{NAVY}"/>')
add(f'<rect x="{sx + 100 * S:.1f}" y="{sy - 10:.1f}" width="{100 * S:.1f}" height="10" fill="#FFFFFF" stroke="{NAVY}" stroke-width="1.5"/>')
for i, lab in enumerate(["0", "100", "200 m"]):
    text(sx + i * 100 * S, sy + 14, lab, 14, "bold", NAVY, design=False, halo=False)
text(sx + 300 * S + 20, sy - 1, "1 px = 0.71 m · 7 m/s sprint crosses the map east-west in 2.4 min", 14, "normal",
     "#4A4B66", "start", design=False, halo=False)

# north arrow
nx, ny = 1720, 150
add(f'<polygon points="{nx},{ny - 40} {nx + 16},{ny + 12} {nx},{ny} {nx - 16},{ny + 12}" fill="{NAVY}"/>')
text(nx, ny + 36, "N", 22, "bold", NAVY, design=False, halo=False)

# --- legend ------------------------------------------------------------------------------------------------------
LX, LY = 1470, 262
add(f'<rect x="{LX - 14}" y="{LY - 34}" width="{W - LX - 6}" height="1410" rx="10" fill="#FFFFFF" stroke="{NAVY}" stroke-width="1.5"/>')
text(LX, LY, "LEGEND", 22, "bold", NAVY, "start", design=False, halo=False)
row = [LY + 34]


def legend_row(draw, label, sub=None):
    y = row[0]
    draw(LX + 18, y)
    text(LX + 50, y + 5, label, 15, "bold", INK, "start", design=False, halo=False)
    if sub:
        text(LX + 50, y + 23, sub, 13, "normal", "#55566E", "start", design=False, halo=False)
        row[0] += 46
    else:
        row[0] += 32


def sw_badge(lab, col, shape, fg="#FFFFFF"):
    return lambda x, y: badge(x, y, lab, col, shape, 12, fg=fg, design=False)


def sw_line(col, w, dash=None):
    def f(x, y):
        da = f' stroke-dasharray="{dash}"' if dash else ""
        add(f'<line x1="{x - 16}" y1="{y}" x2="{x + 16}" y2="{y}" stroke="{col}" stroke-width="{w}"{da}/>')
    return f


def sw_box(fill, stroke=INK, hatch=False):
    def f(x, y):
        add(f'<rect x="{x - 15}" y="{y - 10}" width="30" height="20" fill="{fill}" stroke="{stroke}" stroke-width="1.5"/>')
    return f


legend_row(sw_badge("X1", C_EXTRACT, "circle"), "Extract (beam station), open", "X1 climber (timed), X3 freight gate")
legend_row(sw_badge("X2", C_EXTRACT_C, "circle"), "Extract with a condition", "X2 power on, X4 a LINE CELL, X5 random")
legend_row(sw_badge("D1", C_DROP, "tri"), "Drop-pod zone (players)", "8 zones on the edge, 2-3 frames each")
legend_row(sw_badge("M1", C_MOVER, "diamond"), "Moving objective (scripted mover)",
           "M1 climber, M2 sledges, M3 shuttle, M4 ropeway")
row[0] -= 10
text(LX + 50, row[0] + 5, "M5 freight lifts, M6 hangar crane, M7 weather", 13, "normal", "#55566E", "start",
     design=False, halo=False)
row[0] += 28
legend_row(sw_badge("I1", C_SWITCH, "square", NAVY), "Switch / interactable",
           "I1 lamp power, I2 slack lever, I3 dispatch")
row[0] -= 10
text(LX + 50, row[0] + 5, "console, I4 spool-room vault door", 13, "normal", "#55566E", "start", design=False, halo=False)
row[0] += 28
legend_row(sw_badge("E1", C_ENEMY, "circle"), "Robot enemy group (E1-E8)", "hounds, drones, sentries, walker")
legend_row(sw_badge("B", C_BOSS, "hex"), "Boss: THE DISPATCHER", "40 % a raid; hatched: his ground")
legend_row(sw_line(C_BOSS, 3, "3 6"), "Boss route at each departure")
legend_row(sw_line(C_ZIP, 3.5), "Zipline Z1-Z6 (arrow: downhill)", "Z5 runs uphill")
legend_row(sw_line(C_JET, 4), "Jet hop J1-J4 (all weight classes)")
legend_row(sw_line(C_SLIDE, 4, "2 7"), "Slide run (downhill, keeps speed)")
legend_row(sw_line(C_RAIL, 4.5), "Freight shuttle (M3): out to the anchor", "dashed: its loop home through the yards")
legend_row(sw_line("#444", 2.5, "12 5"), "SKYLINE ropeway (M4), 2 cabins")
legend_row(sw_line(C_RIBBON_EDGE, 8), "Fallen Ribbon 4: walkable, 4 m wide")
legend_row(sw_line(C_RIM, 7), "The Rim: 14 m escarpment")
legend_row(sw_line(C_SIGHT, 2, "1 5"), "Long sightline (length)")
legend_row(sw_line(NAVY, 2, "14 5 3 5"), "Section line A-A' (section.png)")

row[0] += 8
text(LX, row[0], "ZONE TINTS / LOOT", 17, "bold", NAVY, "start", design=False, halo=False)
row[0] += 24
for col, lab in [(ZONE["anchor"], "Anchor L4 (vault L5)"), (ZONE["tower"], "Dispatch Tower L4"),
                 (ZONE["tension"], "Tension Hall L3"), (ZONE["power"], "Power Plant L3"),
                 (ZONE["pod"], "Pod Works L3"), (ZONE["drop"], "The Drop L3"),
                 (ZONE["yards"], "Marshalling Yards L2"), (ZONE["visitor"], "Visitor Centre L2"),
                 (ZONE["weather"], "Weather Station L2"), (ZONE["town"], "Spindle L1-L2"),
                 (ZONE["camp"], "Crew Camp L1")]:
    add(f'<rect x="{LX + 3}" y="{row[0] - 13}" width="30" height="18" fill="{col}" stroke="{INK}" stroke-width="1.2"/>')
    text(LX + 50, row[0] + 1, lab, 14, "normal", INK, "start", design=False, halo=False)
    row[0] += 25

row[0] += 14
text(LX, row[0], "KEY HEIGHTS (z, m)", 17, "bold", NAVY, "start", design=False, halo=False)
row[0] += 24
for a, b in [("Spindle streets / the Cut", "-14 / -8"), ("Tension Hall floor, vault", "-6"), ("plateau, yards, skirt", "0"),
             ("anchor terrace / platform", "+8 / +12"), ("Lamp House disc", "+16"), ("turbine hall roof", "+20"),
             ("Pod Works crane bridge", "+22"), ("collar gallery", "+24"), ("tower ops deck / roof", "+30 / +36"),
             ("ceiling clip (not over the shaft)", "+60"), ("climber lock altitude", "+400")]:
    text(LX + 6, row[0], a, 14, "normal", INK, "start", design=False, halo=False)
    text(W - 30, row[0], b, 14, "bold", INK, "end", design=False, halo=False)
    row[0] += 22

# the climber cycle box (bottom of the map area)
bx, by = 46, 1452
add(f'<rect x="{bx}" y="{by - 26}" width="1395" height="226" rx="8" fill="#FFFFFF" stroke="{NAVY}" stroke-width="1.5"/>')
text(bx + 14, by, "THE TIMETABLE: one 600 s cycle; departures at 10:00, 20:00 and 30:00 of a 35-minute raid; T = departure",
     16, "bold", NAVY, "start", design=False, halo=False)
tl0, tl1 = bx + 130, bx + 1380


def tx(t):
    return tl0 + (t + 300) / 600 * (tl1 - tl0)


ROWS = [("climber M1", [(-180, -90, "#9AB7D9", "descends (seen from T-180)"), (-90, 0, "#F7C873", "docked: gates open T-75 to T-5"),
                        (0, 50, "#7ED3A0", "LOCK T+50"), (50, 300, "#DDE6EE", "climbs out of sight, comes back down empty")]),
        ("shuttle M3", [(-300, -210, "#EFE9F7", "Pod Works layover"), (-210, -150, "#D9C8EE", "out"),
                        (-150, -60, "#B79AD9", "at the anchor spur"), (-60, 90, "#E3D6F2", "home loop via the transfer shed"),
                        (90, 300, "#EFE9F7", "Pod Works layover (pods lootable)")]),
        ("sledges M2", [(-90, -60, "#C98AE0", "up"), (0, 40, "#C98AE0", "down")]),
        ("boss", [(-120, 60, "#E7A0A6", "the Dispatcher holds the platform")]),
        ("sentries", [(-75, 50, "#F09A94", "platform sentries awake")])]
for i, (name, bars) in enumerate(ROWS):
    y0 = by + 14 + i * 30
    text(bx + 14, y0 + 14, name, 13, "bold", INK, "start", design=False, halo=False)
    for t0, t1, col, lab in bars:
        yy = y0
        hh = 18
        add(f'<rect x="{tx(t0):.1f}" y="{yy}" width="{tx(t1) - tx(t0):.1f}" height="{hh}" fill="{col}" stroke="{INK}" stroke-width="0.8"/>')
        if lab:
            text(tx(t0) + 5, y0 + 14, lab, 12, "bold", INK, "start", design=False, halo=False)
ax = by + 14 + len(ROWS) * 30 + 6
add(f'<line x1="{tl0}" y1="{ax}" x2="{tl1}" y2="{ax}" stroke="{NAVY}" stroke-width="2"/>')
for t in range(-300, 301, 30):
    add(f'<line x1="{tx(t):.1f}" y1="{ax - 4}" x2="{tx(t):.1f}" y2="{ax + 4}" stroke="{NAVY}" stroke-width="1.5"/>')
    if t % 60 == 0:
        lab = "T" if t == 0 else f"T{t:+d}"
        text(tx(t), ax + 20, lab, 12, "normal", "#4A4B66", design=False, halo=False)
add(f'<line x1="{tx(0):.1f}" y1="{by + 8}" x2="{tx(0):.1f}" y2="{ax}" stroke="{C_EXTRACT}" stroke-width="3"/>')

add("</svg>")
with open(os.path.join(OUT, "plan.svg"), "w", encoding="utf-8") as f:
    f.write("\n".join(out))

# ---------------------------------------------------------------------------------------------------------- section
out.clear()
SW, SH = 2000, 1270
# horizontal: distance along A-A' (m); vertical: two scales.
seg = [(60, 100), (330, 300), (500, 470), (820, 720)]
L = [0.0]
for (a, b) in zip(seg, seg[1:]):
    L.append(L[-1] + math.dist(a, b))
TOTAL = L[-1]
SX0, SX1 = 90, 1430
HS = (SX1 - SX0) / TOTAL
ZB = 1050                      # canvas y of z = 0
VS = 6.0                       # px per metre for z -20..+60 (vertical exaggeration x HS)
Z_BREAK = 62.0
UP0 = ZB - Z_BREAK * VS       # canvas y of the break
US = 0.9                       # px per metre above the break (to z 420)


def sxp(d):
    return SX0 + d * HS


def szp(z):
    if z <= Z_BREAK:
        return ZB - z * VS
    return UP0 - 26 - (z - Z_BREAK) * US


def sp(d, z):
    return f"{sxp(d):.1f},{szp(z):.1f}"


add(f'<svg xmlns="http://www.w3.org/2000/svg" width="{SW}" height="{SH}" viewBox="0 0 {SW} {SH}" '
    f'font-family="Segoe UI, Arial, Helvetica, sans-serif">')
add(f'<rect width="{SW}" height="{SH}" fill="#FBF7EE"/>')
# sky band
add(f'<rect x="{SX0}" y="110" width="{SX1 - SX0}" height="{UP0 - 110}" fill="#DCEFFB"/>')
text(46, 52, "THE ORBITAL TETHER BASE  ·  section A-A' (proposal)", 32, "bold", NAVY, "start", design=False, halo=False)
text(46, 84, "Unfolded along A-A' on the plan (The Drop → Spindle → the Rim → the Anchor → the yards → the Lamp House). "
             "Below the break: heights x 6 px/m (exaggerated x4). Above it: x 0.9 px/m.", 16, "normal", "#4A4B66", "start",
     design=False, halo=False)

d_anchor = L[2]
d_rim = L[1] + 0.55 * (L[2] - L[1]) * 0.0 + 0.0
# ground profile (d, z)
def at(k, t):
    return L[k] + t * (L[k + 1] - L[k])
rim_d = at(1, 0.38)
ground = [(0, -14), (rim_d - 2, -14), (rim_d, 0), (d_anchor - 70, 0), (d_anchor - 70, 0)]
# The Cut is not on the line; the anchor skirt and platform are drawn separately.
gpoly = [(0, -14), (rim_d - 1, -14), (rim_d + 1, 0), (TOTAL, 0), (TOTAL, -22), (0, -22)]
add(f'<polygon points="{" ".join(sp(d, z) for d, z in gpoly)}" fill="#E3CC9D" stroke="{C_RIM}" stroke-width="2.5"/>')
# lower terrace tint
text(sxp(60), szp(-19), "LOWER TERRACE z -14", 15, "bold", "#7A5A2C", "start", design=False, halo=False)
text(sxp(rim_d + 48), szp(-12), "PLATEAU z 0", 15, "bold", "#7A5A2C", "start", design=False, halo=False)

def blk(d0, d1, z0, z1, fill, stroke=INK, sw=1.6, dash=None):
    da = f' stroke-dasharray="{dash}"' if dash else ""
    add(f'<rect x="{sxp(d0):.1f}" y="{szp(z1):.1f}" width="{sxp(d1) - sxp(d0):.1f}" height="{szp(z0) - szp(z1):.1f}" '
        f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}"{da}/>')

def lab(d, z, s, size=14, weight="bold", fill=INK, anchor="middle", halo=True):
    text(sxp(d), szp(z), s, size, weight, fill, anchor, design=False, halo=halo)

# The Drop: Car Six wreck
blk(30, 58, -14, -8.5, "#9C8F86")
lab(44, -6, "THE DROP: Car Six", 13)
# Spindle town blocks
for d0, w, h in [(120, 30, 7), (165, 28, 10.5), (215, 34, 7), (262, 30, 12.5), (305, 32, 9), (rim_d - 34, 30, 12.5)]:
    blk(d0, d0 + w, -14, -14 + h, "#C9C0AE")
lab(200, -0.5, "SPINDLE: blocks 2-4 storeys (roofs -7 to -1.5)", 13, "bold", "#7A5A10")
# ropeway bottom station near d ~ 230
# The fallen ribbon: from the platform rim down over the rim and across the roofs to the Drop
rib = [(d_anchor - 60, 12), (d_anchor - 70, 9), (rim_d + 40, 1.0), (rim_d + 2, 0.2), (rim_d - 10, -6),
       (rim_d - 34, -1.5), (rim_d - 50, -3), (305 + 16, -5), (290, -10), (262 + 15, -1.5), (240, -9), (215 + 17, -7),
       (190, -12), (165 + 14, -3.5), (140, -11), (120 + 15, -7), (95, -13), (58, -8.5)]
add(f'<polyline points="{" ".join(sp(d, z) for d, z in rib)}" fill="none" stroke="{C_RIBBON_EDGE}" stroke-width="6" stroke-linejoin="round"/>')
add(f'<polyline points="{" ".join(sp(d, z) for d, z in rib)}" fill="none" stroke="{C_RIBBON}" stroke-width="2.5" stroke-linejoin="round"/>')
lab(rim_d - 40, 5, "fallen Ribbon 4: the ribbon run (SL1) →", 13, "bold", C_RIBBON_EDGE, "end")
# visitor-centre-side stair? zipline Z5 uphill from the town to the plaza
# Anchor: skirt, terrace, platform, collar
blk(d_anchor - 70, d_anchor + 70, 0, 8, "#E8D3A8")
blk(d_anchor - 60, d_anchor + 60, 8, 12, "#F2DDB2")
lab(d_anchor - 64, 4, "skirt: tunnels, lifts", 12, "normal", INK, "start")
lab(d_anchor + 64, 9.5, "platform +12", 13, "bold", "#7A4500", "end")
lab(d_anchor - 64, 9.6, "terrace +8", 12, "normal", INK, "start")
# vault under the anchor
blk(d_anchor - 18, d_anchor + 18, -6, 0, "#C9A86A", dash="5 3")
lab(d_anchor, -3.6, "SPOOL ROOM vault -6 (I4)", 12, "bold", "#5A3A00")
# Collar: lattice from 12 to 60 (draw as two towers either side of the shaft)
for side in (-1, 1):
    x0 = d_anchor + side * 9
    x1 = d_anchor + side * 15
    blk(min(x0, x1), max(x0, x1), 12, 60, "#B9C3CF", INK, 1.4)
    for zz in range(16, 60, 6):
        add(f'<line x1="{sxp(min(x0, x1)):.1f}" y1="{szp(zz):.1f}" x2="{sxp(max(x0, x1)):.1f}" y2="{szp(zz + 6):.1f}" stroke="{INK}" stroke-width="0.8"/>')
# collar gallery
blk(d_anchor - 15, d_anchor - 9, 23.4, 24, "#7A8796")
blk(d_anchor + 9, d_anchor + 15, 23.4, 24, "#7A8796")
lab(d_anchor - 17, 25.5, "collar gallery +24 (the leap, J2)", 12, "bold", INK, "end")
lab(d_anchor + 17, 58, "collar top +60 (scenery)", 12, "normal", INK, "start")
# the tether: up through the break to the top
add(f'<line x1="{sxp(d_anchor):.1f}" y1="{szp(0):.1f}" x2="{sxp(d_anchor):.1f}" y2="112" stroke="{C_RIBBON_EDGE}" stroke-width="6"/>')
add(f'<line x1="{sxp(d_anchor):.1f}" y1="{szp(0):.1f}" x2="{sxp(d_anchor):.1f}" y2="112" stroke="{C_RIBBON}" stroke-width="2.5"/>')
# warning bands near the ground
for zz in range(14, 60, 8):
    add(f'<rect x="{sxp(d_anchor) - 3:.1f}" y="{szp(zz + 4):.1f}" width="6" height="{4 * VS:.1f}" fill="#F08A24"/>')
# the axis break
add(f'<path d="M {SX0} {UP0 - 6} l 20 -10 l 20 10 l 20 -10" fill="none" stroke="{NAVY}" stroke-width="2"/>')
add(f'<line x1="{SX0}" y1="{UP0 - 13}" x2="{SX1}" y2="{UP0 - 13}" stroke="{NAVY}" stroke-width="1" stroke-dasharray="6 6"/>')
text(SX1 - 4, UP0 - 20, "axis break: scale changes above +62", 13, "italic", "#4A4B66", "end", design=False, halo=False,
     italic=True)
# climber positions
def car(z, label, side="right", col="#F7C873"):
    x = sxp(d_anchor)
    y = szp(z)
    w = 16 * HS
    hpx = 4.5 * VS if z <= Z_BREAK else 10
    add(f'<rect x="{x - w / 2:.1f}" y="{y - hpx:.1f}" width="{w:.1f}" height="{hpx:.1f}" fill="{col}" stroke="{NAVY}" stroke-width="2"/>')
    if side == "right":
        text(x + w / 2 + 10, y - hpx / 2 + 5, label, 13, "bold", NAVY, "start", design=False)
    else:
        text(x - w / 2 - 10, y - hpx / 2 + 5, label, 13, "bold", NAVY, "end", design=False)
car(12, "", "right")
lab(d_anchor - 20, 15.5, "car docked: deck +12, roof +16.5", 12, "bold", NAVY, "end")
car(24, "T+8: deck at the gallery", "right", "#FBE3B0")
car(70, "T+20: +70, clear of the collar, about 6 m/s", "right", "#CDEFD9")
car(200, "T+35: +200, about 11 m/s (T+24 express)", "right", "#CDEFD9")
car(400, "T+50: LOCK at +400 (14 m/s), the beam fires (T+32 express)", "right", "#7ED3A0")
# beam
add(f'<rect x="{sxp(d_anchor) - 5:.1f}" y="112" width="10" height="{szp(400) - 116:.1f}" fill="#BFF6D8" stroke="#26B36A" stroke-width="1.5"/>')
text(sxp(d_anchor) + 12, 130, "the beam from orbit (at lock)", 13, "bold", "#137A44", "start", design=False)
text(sxp(d_anchor) - 12, 130, "the tether continues to the Crown, in orbit", 13, "bold", C_RIBBON_EDGE, "end", design=False)
# shooter sightlines to the car
for (d0, z0, lbl) in [(L[1] - 30, -12, "from Spindle"), (TOTAL - 20, 16, "from the Lamp House"),
                      (d_anchor + 200, 0, "from the yards")]:
    add(f'<line x1="{sxp(d0):.1f}" y1="{szp(z0):.1f}" x2="{sxp(d_anchor):.1f}" y2="{szp(200):.1f}" stroke="{C_SIGHT}" stroke-width="1.4" stroke-dasharray="2 6"/>')
lab(d_anchor + 230, 120, "ground fire at the riders (red)", 13, "bold", C_SIGHT, "start")
# yards: pod stacks, shuttle
blk(d_anchor + 150, d_anchor + 166, 0, 4.5, "#A9C2DE")
blk(d_anchor + 170, d_anchor + 186, 0, 9.0, "#A9C2DE")
blk(d_anchor + 200, d_anchor + 236, 0, 4.2, "#B79AD9")
lab(d_anchor + 218, 6.0, "shuttle (M3)", 12, "bold", C_RAIL)
blk(d_anchor + 120, d_anchor + 124, 0, 10, "#8A9AB0")
lab(d_anchor + 122, 12, "signal gantry +10", 12, "normal", INK)
lab(d_anchor + 175, 18, "MARSHALLING YARDS", 13, "bold", "#1E4A7A")
# power plant and lamp house at the end
lh = TOTAL - 20
blk(lh - 90, lh - 40, 0, 20, "#C9C0AE")
lab(lh - 65, 22, "turbine hall +20", 12, "bold", "#14605A")
blk(lh - 22, lh + 22, 0, 16, "#B9D9D4")
add(f'<path d="M {sxp(lh - 16):.1f} {szp(16):.1f} Q {sxp(lh):.1f} {szp(26):.1f} {sxp(lh + 16):.1f} {szp(16):.1f}" fill="#E8FBFF" stroke="{INK}" stroke-width="1.6"/>')
lab(lh, 30, "LAMP HOUSE +16 (X2)", 13, "bold", "#14605A")
add(f'<line x1="{sxp(lh - 60):.1f}" y1="{szp(20):.1f}" x2="{sxp(lh - 18):.1f}" y2="{szp(16.2):.1f}" stroke="{C_ZIP}" stroke-width="3"/>')
lab(lh - 40, 15, "Z4", 12, "bold", C_ZIP)
# Ziplines on the anchor side and Z5
add(f'<line x1="{sxp(rim_d - 18):.1f}" y1="{szp(-14):.1f}" x2="{sxp(rim_d + 36):.1f}" y2="{szp(0.5):.1f}" stroke="{C_ZIP}" stroke-width="3"/>')
lab(rim_d + 24, -5.5, "Z5 uphill", 12, "bold", C_ZIP, "start")
text(sxp(rim_d) - 6, szp(-12.2), "THE RIM (14 m)", 14, "bold", C_RIM, "end", design=False, halo=True)
# heights ruler
for z in (-14, -8, 0, 8, 12, 16, 20, 24, 30, 36, 60):
    add(f'<line x1="{SX0 - 8}" y1="{szp(z):.1f}" x2="{SX0}" y2="{szp(z):.1f}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(SX0 - 12, szp(z) + 5, f"{z:+d}" if z else "0", 13, "normal", "#4A4B66", "end", design=False, halo=False)
for z in (100, 200, 300, 400):
    add(f'<line x1="{SX0 - 8}" y1="{szp(z):.1f}" x2="{SX0}" y2="{szp(z):.1f}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(SX0 - 12, szp(z) + 5, f"+{z}", 13, "normal", "#4A4B66", "end", design=False, halo=False)
text(SX0 - 60, 120, "z (m)", 14, "bold", NAVY, "start", design=False, halo=False)
# ceiling clip
add(f'<line x1="{SX0}" y1="{szp(60):.1f}" x2="{SX1}" y2="{szp(60):.1f}" stroke="#C2338F" stroke-width="1.5" stroke-dasharray="10 5"/>')
text(SX0 + 6, szp(60) - 6, "ceiling clip +60 (open only over the climber's shaft)", 13, "bold", "#C2338F", "start",
     design=False)
# distance ticks
for d in range(0, int(TOTAL) + 1, 100):
    add(f'<line x1="{sxp(d):.1f}" y1="{szp(-22):.1f}" x2="{sxp(d):.1f}" y2="{szp(-22) + 8:.1f}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(sxp(d), szp(-22) + 26, f"{d}", 13, "normal", "#4A4B66", design=False, halo=False)
text(SX1, szp(-22) + 48, "distance along A-A' (m)", 14, "bold", NAVY, "end", design=False, halo=False)
text(SX0, szp(-22) + 48, "A (The Drop)", 14, "bold", NAVY, "start", design=False, halo=False)
text(sxp(L[1]), szp(-22) + 48, "kink (Spindle)", 13, "normal", NAVY, design=False, halo=False)
text(sxp(L[2]), szp(-22) + 48, "the Anchor (X1)", 13, "bold", NAVY, design=False, halo=False)

# --- right panel: the ascent profile ---------------------------------------------------------------------------
PX0, PX1, PY0, PY1 = 1530, 1950, 150, 640
add(f'<rect x="{PX0 - 40}" y="{PY0 - 60}" width="{PX1 - PX0 + 70}" height="{PY1 - PY0 + 180}" rx="10" fill="#FFFFFF" stroke="{NAVY}" stroke-width="1.5"/>')
text(PX0 - 20, PY0 - 28, "THE RIDE: car deck height after departure", 17, "bold", NAVY, "start", design=False, halo=False)
def gx(t):
    return PX0 + t / 60 * (PX1 - PX0)
def gy(z):
    return PY1 - z / 420 * (PY1 - PY0)
add(f'<line x1="{PX0}" y1="{PY1}" x2="{PX1}" y2="{PY1}" stroke="{NAVY}" stroke-width="2"/>')
add(f'<line x1="{PX0}" y1="{PY1}" x2="{PX0}" y2="{PY0}" stroke="{NAVY}" stroke-width="2"/>')
for t in range(0, 61, 10):
    add(f'<line x1="{gx(t):.1f}" y1="{PY1}" x2="{gx(t):.1f}" y2="{PY1 + 6}" stroke="{NAVY}" stroke-width="1.5"/>')
    text(gx(t), PY1 + 22, f"{t}", 13, "normal", "#4A4B66", design=False, halo=False)
text((PX0 + PX1) / 2, PY1 + 44, "seconds after departure (T)", 14, "bold", NAVY, design=False, halo=False)
for z in (0, 100, 200, 300, 400):
    add(f'<line x1="{PX0 - 6}" y1="{gy(z):.1f}" x2="{PX1}" y2="{gy(z):.1f}" stroke="#DDE" stroke-width="1"/>')
    text(PX0 - 10, gy(z) + 5, f"{z}", 13, "normal", "#4A4B66", "end", design=False, halo=False)


def smooth(keys, n=120):
    """Monotone cubic (Fritsch-Carlson) through the keyframes, as the RON's ease would draw them."""
    xs = [k[0] for k in keys]
    ys = [k[1] for k in keys]
    m = [(ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]) for i in range(len(xs) - 1)]
    t = [m[0]] + [(m[i - 1] + m[i]) / 2 for i in range(1, len(m))] + [m[-1]]
    t[0] = 0.0
    res = []
    for i in range(len(xs) - 1):
        h = xs[i + 1] - xs[i]
        for j in range(n // (len(xs) - 1)):
            s = j / (n // (len(xs) - 1))
            h00 = 2 * s ** 3 - 3 * s ** 2 + 1
            h10 = s ** 3 - 2 * s ** 2 + s
            h01 = -2 * s ** 3 + 3 * s ** 2
            h11 = s ** 3 - s ** 2
            res.append((xs[i] + s * h, h00 * ys[i] + h10 * h * t[i] + h01 * ys[i + 1] + h11 * h * t[i + 1]))
    res.append((xs[-1], ys[-1]))
    return res


NORMAL = [(0, 12), (8, 24), (20, 70), (35, 200), (50, 400)]
EXPRESS = [(0, 12), (6, 24), (14, 70), (24, 200), (32, 400)]
for keys, col, lbl in [(NORMAL, "#26B36A", "normal: lock at T+50"), (EXPRESS, "#F08A24", "express (I1 lamp on): T+32")]:
    pp = " ".join(f"{gx(t):.1f},{gy(z):.1f}" for t, z in smooth(keys))
    add(f'<polyline points="{pp}" fill="none" stroke="{col}" stroke-width="4"/>')
    for t, z in keys:
        add(f'<circle cx="{gx(t):.1f}" cy="{gy(z):.1f}" r="4.5" fill="{col}" stroke="{NAVY}" stroke-width="1.2"/>')
add(f'<line x1="{PX0}" y1="{gy(400):.1f}" x2="{PX1}" y2="{gy(400):.1f}" stroke="#26B36A" stroke-width="2" stroke-dasharray="8 4"/>')
text(PX1 - 4, gy(400) - 8, "lock altitude +400: riders extract", 13, "bold", "#137A44", "end", design=False)
add(f'<rect x="{PX0}" y="{gy(24) - 3:.1f}" width="{PX1 - PX0}" height="6" fill="#B9C3CF" opacity="0.7"/>')
text(PX1 - 4, gy(24) - 8, "collar gallery +24", 12, "normal", INK, "end", design=False)
add(f'<rect x="{gx(0):.1f}" y="{PY0}" width="{gx(3) - gx(0):.1f}" height="{PY1 - PY0}" fill="#F7C873" opacity="0.35"/>')
text(gx(33), gy(60), "shaded, T+0-3: a jet from the platform", 12, "normal", INK, "start", design=False)
text(gx(33), gy(60) + 16, "still reaches the deck (5.6 m rise, Light)", 12, "normal", INK, "start", design=False)
for i, (col, lbl) in enumerate([("#26B36A", "normal: lock at T+50"), ("#F08A24", "express (I1 lamp on): lock at T+32")]):
    yy = PY1 + 70 + i * 22
    add(f'<line x1="{PX0}" y1="{yy}" x2="{PX0 + 30}" y2="{yy}" stroke="{col}" stroke-width="4"/>')
    text(PX0 + 38, yy + 5, lbl, 13, "bold", INK, "start", design=False, halo=False)

# notes under the panel
notes = ["The car: an open two-deck cage, 16 x 16 m, deck +0, roof +4.5, the drive",
         "block in the middle (4 x 4 m) as hard cover. Waist-high side panels.",
         "Riders are carried by CollisionWorld::carry. Two CARGO PODs on the",
         "lower deck open only after departure: loot them on the way up.",
         "A rider who steps off above +20 dies of the fall (12 HP/m past 7 m)."]
for i, s in enumerate(notes):
    text(PX0 - 20, PY1 + 175 + i * 20, s, 13, "normal", "#33344F", "start", design=False, halo=False)

add("</svg>")
with open(os.path.join(OUT, "section.svg"), "w", encoding="utf-8") as f:
    f.write("\n".join(out))


def render(name, w, h):
    svg = os.path.join(OUT, name + ".svg").replace("\\", "/")
    png = os.path.join(OUT, name + ".png")
    subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--screenshot={png}",
                    f"--window-size={w},{h}", "--default-background-color=FFFFFFFF", f"file:///{svg}"], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print("wrote", png)


render("plan", W, H)
render("section", SW, SH)
