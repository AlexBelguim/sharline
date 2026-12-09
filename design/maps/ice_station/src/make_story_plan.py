"""RIMEWELL story layout (DIRECTION_LOG 66): the plan picture for STORY_LAYOUT.md.

Writes ../story_plan.svg. Render the PNG with headless Chrome, then build the before/after sheet:

    python make_story_plan.py
    chrome --headless=new --hide-scrollbars --screenshot=story_plan.png --window-size=2380,1410 file:///.../story_plan.svg
    python make_story_plan.py --before-after

Design frame: x east, y north, metres; origin at the map's south-west corner (the same frame as make_plan.py).
The kept layout (buildings, crevasses, leads, pressure ridges, spawns, extracts) is read from make_plan.py.
"""
import math, os, sys
import make_plan as mp
from make_plan import Svg, esc, dist, INK, W_M, H_M

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)
S, OX, OY = 1.55, 50, 96
CW, CH = 2380, 1410
PX = 1562                       # the legend panel's left edge
WIND_TO = 110.0                 # the wind blows toward this (math degrees: 0 east, 90 north): from SSE to NNW

def P(x, y):
    return (OX + x * S, OY + (H_M - y) * S)

def pts(seq):
    return " ".join("%.1f,%.1f" % P(*p) for p in seq)

# ------------------------------------------------------------------ the story layout's data
CLIFF = [(0, 612), (60, 606), (120, 598), (170, 604), (240, 597), (330, 600), (420, 594), (490, 600), (560, 598),
         (640, 593), (700, 606), (780, 600), (860, 612), (960, 606)]
RIDGE = [(0, 0), (0, 92), (60, 86), (150, 78), (230, 64), (300, 52), (370, 66), (450, 80), (540, 70), (640, 60),
         (700, 54), (800, 58), (880, 70), (960, 84), (960, 0)]

# roads in use (the snowcat train still ploughs them): the haul loop and the spine
SPINE = [(745, 345), (700, 356), (650, 360), (600, 358), (500, 354), (420, 352), (400, 352)]
POWER_ROAD = [(400, 352), (330, 348), (290, 346), (268, 338)]
SHIP_ROAD = [(290, 346), (293, 420), (296, 500), (288, 575), (285, 588)]
CUT = [(285, 588), (284, 602), (288, 662), (300, 676)]
RIM_ROAD = [(288, 575), (340, 572), (430, 578), (520, 580), (600, 572), (690, 562), (745, 555)]
APRON_ROAD = [(745, 555), (748, 470), (748, 410), (745, 345)]
GATE_SPUR = [(600, 358), (598, 386), (590, 386)]
LOOP = [(610, 357)] + SPINE[4:] + POWER_ROAD[1:3] + SHIP_ROAD[1:4] + RIM_ROAD[1:] + APRON_ROAD[1:] + SPINE[1:3] + [(610, 357)]
# tracks nobody has driven since the season ended: drifted over, flags only
KNOLL_ROAD = [(572, 354), (576, 290), (582, 240), (585, 205), (620, 186), (560, 172), (600, 160)]
MET_TRACK = [(290, 346), (296, 290), (325, 235), (318, 160), (305, 100), (300, 52)]
CAMP_TRACK = [(228, 316), (190, 284), (140, 330), (112, 366)]
HANGAR_TRACK = [(745, 345), (800, 332), (832, 300)]
PLANE_TRACK = [(800, 508), (815, 514)]
SOUND_ROUTE = [(661, 640), (690, 700), (700, 720)]

YARD = (415, 366, 590, 478)                     # the Glass Line (the drill yard's fence)
DRIFT_LINE = [[(305, 288), (395, 282)], [(415, 280), (558, 276)], [(650, 272), (738, 262)]]
CARGO_LINES = [(628, 402), (650, 396), (672, 402), (694, 396)]      # each berm's south end; they run with the wind
CARGO_LEN = 78
FAN = [(470, 452), (500, 452), (530, 478), (512, 560), (500, 598), (432, 594), (428, 540), (452, 480)]
SLUMP = [(650, 596), (672, 598), (680, 640), (644, 640)]
GULLY = [(124, 540), (136, 540), (140, 640), (120, 640)]
RETRO = (588, 546, 642, 590)
POWER_LINES = [  # pole lines: generator hall -> substation -> the consumers
    [(268, 334), (330, 340), (408, 346), (418, 372)],
    [(330, 340), (318, 470), (330, 500)],
    [(408, 346), (500, 348), (570, 350), (600, 352), (700, 350), (735, 352), (735, 394)],
    [(570, 350), (566, 290), (572, 215), (580, 150)],
    [(735, 352), (805, 320), (834, 296)],
]
FUEL_LINE = [(300, 680), (270, 664), (270, 600), (278, 520), (276, 420), (262, 372), (214, 366)]
HAND_LINES = [
    [(436, 510), (428, 470), (415, 452)],                 # Stilts - Crew Gate
    [(590, 386), (600, 358), (604, 350)],                 # Assay Gate - Cat Barn
    [(318, 500), (296, 500)],                             # Stilts - Ship Road
    [(645, 340), (700, 352), (735, 394)],                 # Cat Barn - Air Gate - tower
    [(325, 235), (296, 290), (270, 322)],                 # Met Garden - Power Plant
    [(380, 560), (345, 574), (330, 586)],                 # Stilts - Z3 mast
]
NESTS = [  # id, name, x, y, centre (deg), half angle, range (m)
    ("N1", "Monkey board", 495, 432, 135, 48, 190),
    ("N2", "Knoll ledge", 583, 162, 122, 27, 270),
    ("N3", "Ship's bridge", 262, 700, -10, 55, 220),
    ("N4", "Skiway tower", 735, 400, 0, 58, 200),
    ("N5", "Met mast", 322, 222, 140, 55, 200),
    ("N6", "North tower", 584, 472, 110, 55, 130),
    ("N7", "South tower", 421, 372, 162, 55, 130),
    ("N8", "Plane's tail", 848, 516, 215, 34, 200),
    ("N9", "Survey cairn", 430, 92, 60, 38, 230),
]
LANES = [  # the deliberate long lanes: a, b, label
    ((780, 150), (780, 436), "286 m"),
    ((780, 476), (780, 630), "154 m"),
    ((300, 236), (552, 236), "250 m"),
    ((380, 650), (640, 676), "260 m"),
    ((610, 366), (742, 352), "140 m"),
]
SMALL = [  # no, name, x, y
    (1, "Stranded snowcat", 582, 240), (2, "Fuel cache F-3", 314, 150), (3, "Crashed survey drone", 470, 190),
    (4, "Snow pit 7", 690, 200), (5, "Threshold hut", 750, 128), (6, "Skiway fuel pit", 814, 362),
    (7, "Recovery tug", 895, 420), (8, "Refuge hut", 905, 165), (9, "Seismic hut", 75, 235),
    (10, "Rescue cache", 244, 402), (11, "The scout team", 150, 470), (12, "Valve hut", 280, 506),
    (13, "Winch head", 566, 588), (14, "Sounding hut", 700, 722), (15, "Lifeboat camp", 300, 744),
    (16, "Sledges at Lead B", 152, 654), (17, "Relay buoy", 862, 705), (18, "The Old Hatch", 505, 314),
    (19, "Skiway groomer", 782, 630), (20, "The stray drop", 545, 768),
    (21, "Squatters' lee camp", 852, 322),
]
KEPT_FAILS = [("K2", 584, 448), ("K3", 548, 150)]
ZIPS = dict(mp.ZIPS)
ZIPS["Z1"] = ((595, 178, 34), (600, 290, 20))      # now the radar's supply ropeway, to a mast in the Cat Barn's yard
FREIGHT_LIFT = (346, 592, 360, 600)                # the Pier Lift's platform bay in the rim
MAN_LIFT = (678, 598, 682, 602)                    # the Slump Hoist's cage
ICE_ROAD = [(332, 676), (350, 640), (353, 604)]

DEFS = mp.DEFS + """
<pattern id="glaze" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(-20)">
  <rect width="10" height="10" fill="#9fdcf0" fill-opacity="0.75"/><line x1="0" y1="5" x2="10" y2="5" stroke="#b9743a" stroke-width="1.1" stroke-opacity="0.7"/></pattern>
<pattern id="open" width="16" height="16" patternUnits="userSpaceOnUse" patternTransform="rotate(30)">
  <line x1="0" y1="0" x2="0" y2="16" stroke="#5b8fd0" stroke-width="1.4" stroke-opacity="0.5"/></pattern>
<clipPath id="mapclip"><rect x="50.0" y="96.0" width="1488.0" height="1240.0"/></clipPath>
<marker id="arrG" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
  <path d="M0 0 L10 5 L0 10 z" fill="#1c7a3e"/></marker>
<marker id="arrW" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="7" markerHeight="7" orient="auto">
  <path d="M0 0 L10 5 L0 10 z" fill="#4a6fa8"/></marker>
"""
BLOCK = "#3b2f25"      # view-blocking lines
ROAD = "#8c7b66"

def poly(s, seq, **kw):
    a = " ".join('%s="%s"' % (k.replace("_", "-"), v) for k, v in kw.items())
    s.add('<polyline points="%s" fill="none" %s/>' % (pts(seq), a))

def gon(s, seq, **kw):
    a = " ".join('%s="%s"' % (k.replace("_", "-"), v) for k, v in kw.items())
    s.add('<polygon points="%s" %s/>' % (pts(seq), a))

def rect(s, x0, y0, x1, y1, fill, sw=1.5, rx=0, stroke=INK, extra=""):
    a, b = P(x0, y1)
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" rx="%s" fill="%s" stroke="%s" stroke-width="%s" %s/>'
          % (a, b, (x1 - x0) * S, (y1 - y0) * S, rx, fill, stroke, sw, extra))

def circ(s, x, y, r_px, fill, stroke=INK, sw=1.5, extra=""):
    cx, cy = P(x, y)
    s.add('<circle cx="%.1f" cy="%.1f" r="%.1f" fill="%s" stroke="%s" stroke-width="%s" %s/>' % (cx, cy, r_px, fill, stroke, sw, extra))

def wedge(s, x, y, centre, half, rng, fill):
    a0, a1 = math.radians(centre - half), math.radians(centre + half)
    p0 = P(x + rng * math.cos(a0), y + rng * math.sin(a0))
    p1 = P(x + rng * math.cos(a1), y + rng * math.sin(a1))
    c = P(x, y)
    s.add('<path d="M%.1f %.1f L%.1f %.1f A%.1f %.1f 0 %d 0 %.1f %.1f Z" fill="%s" fill-opacity="0.17" stroke="%s" '
          'stroke-opacity="0.75" stroke-width="1.3" stroke-dasharray="6 4"/>'
          % (c[0], c[1], p0[0], p0[1], rng * S, rng * S, 1 if half > 90 else 0, p1[0], p1[1], fill, fill))

def lee_tail(s, x0, y0, x1, y1, length):
    """A drift tail on the lee (NNW) side of a building's box."""
    w = math.radians(WIND_TO)
    dx, dy = math.cos(w) * length, math.sin(w) * length
    cx = (x0 + x1) / 2
    gon(s, [(x0 + 2, y1), (x1 - 2, y1), (cx + dx, y1 + dy)], fill="#c9d8f2", stroke="#7f95bd", stroke_width=1, fill_opacity=0.9)

def plan():
    s = Svg(CW, CH)
    s.add('<rect width="%d" height="%d" fill="#ffffff"/>' % (CW, CH))
    s.text(OX, 40, "RIMEWELL: the story layout  (approved with changes, DIRECTION_LOG 66 and 70)", 30, INK, "bold", halo=False)
    s.text(OX, 72, "960 x 800 m, x east, y north, metres, to scale. Buildings stay where they are built; the roads, the "
           "perimeter, the cover, the big shapes and the views change. Wind from the south-south-east.", 17, "#46506a", halo=False)
    # --- ground
    s.add('<rect x="%.1f" y="%.1f" width="%.1f" height="%.1f" fill="#f7f3ea" stroke="%s" stroke-width="2"/>'
          % (OX, OY, W_M * S, H_M * S, INK))
    gon(s, [(0, 800)] + CLIFF + [(960, 800)], fill="url(#seaice)")
    gon(s, RIDGE, fill="url(#rock)", stroke=INK, stroke_width=1.5)
    # --- the open zones (open on purpose)
    for zone in ([(150, 122), (560, 112), (556, 268), (300, 276), (150, 268)],       # the Fetch
                 [(650, 120), (752, 110), (752, 256), (650, 262)],                    # the east Fetch
                 [(390, 620), (960, 624), (960, 760), (390, 760)],                    # the sea ice east
                 [(30, 250), (165, 250), (165, 385), (30, 385)],                      # the west flat
                 [(808, 320), (930, 320), (930, 480), (808, 480)]):                   # the east plain
        gon(s, zone, fill="url(#open)", stroke="#5b8fd0", stroke_width=1, stroke_dasharray="3 6", stroke_opacity=0.6)
    # --- grid
    for gx in range(100, W_M, 100):
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7a86a0" stroke-opacity="0.2" stroke-width="1"/>' % (*P(gx, 0), *P(gx, H_M)))
        s.text(P(gx, 0)[0], P(gx, 0)[1] + 18, "%d" % gx, 12, "#7a86a0", anchor="middle", halo=False)
    for gy in range(100, H_M, 100):
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#7a86a0" stroke-opacity="0.2" stroke-width="1"/>' % (*P(0, gy), *P(W_M, gy)))
        s.text(OX - 6, P(0, gy)[1] + 4, "%d" % gy, 12, "#7a86a0", anchor="end", halo=False)
    # --- the knoll, with the rock shoulders that narrow the ledge's view
    kx, ky = P(585, 135)
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="url(#rock)" stroke="%s" stroke-width="1.5"/>' % (kx, ky, 78 * S, 56 * S, INK))
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#eef2fa" stroke="#8d8095" stroke-width="1"/>' % (kx, ky, 40 * S, 28 * S))
    for sh in ([(545, 150), (560, 172), (572, 160), (562, 142)], [(600, 168), (622, 170), (630, 152), (612, 146)]):
        gon(s, sh, fill="#6f6377", stroke=BLOCK, stroke_width=2)
    # --- sea ice: pressure ridges, leads
    for r in mp.RIDGES:
        poly(s, r, stroke="#7fa9c4", stroke_width=9, stroke_linejoin="round")
        poly(s, r, stroke=BLOCK, stroke_width=1.6, stroke_dasharray="2 5")
    for l in mp.LEADS:
        poly(s, l, stroke="#1fb3d6", stroke_width=8, stroke_opacity=0.55)
        poly(s, l, stroke="#0b6f8c", stroke_width=2, stroke_dasharray="7 5")
    s.text(*P(600, 727), "LEAD A (thin ice)", 12, "#0b6f8c", "bold", "middle")
    s.text(*P(60, 628), "LEAD B", 12, "#0b6f8c", "bold", "middle")
    # --- the big natural shapes
    gon(s, FAN, fill="url(#glaze)", stroke="#3d93b8", stroke_width=1.4)
    gon(s, SLUMP, fill="#b7cdf0", stroke=INK, stroke_width=1.2)
    gon(s, GULLY, fill="#7fa4d6", stroke=INK, stroke_width=1.2)
    cx, cy = P(70, 330)
    s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#8fd3ec" fill-opacity="0.75" stroke="#3d93b8" stroke-width="1.2"/>' % (cx, cy, 34 * S, 18 * S))
    # swales (terrain folds) on the Fetch and the east plain
    for sw in ([(232, 130), (240, 190), (228, 262)], [(420, 128), (410, 190), (424, 262)], [(655, 130), (662, 200), (652, 255)],
               [(905, 300), (914, 380), (902, 470)], [(60, 260), (120, 300), (150, 372)]):
        poly(s, sw, stroke="#7f95bd", stroke_width=7, stroke_opacity=0.45, stroke_linecap="round", stroke_linejoin="round")
        poly(s, sw, stroke=BLOCK, stroke_width=1.2, stroke_dasharray="1 5")
    # --- crevasses, snow bridges, the black-flag line
    for (c, w) in mp.CREVASSES:
        poly(s, c, stroke="#24446e", stroke_width=max(3.0, w * S), stroke_linejoin="round", stroke_linecap="round")
    for (x, y) in mp.SNOW_BRIDGES:
        px, py = P(x, y)
        s.add('<rect x="%.1f" y="%.1f" width="20" height="8" rx="3" fill="#ffffff" stroke="%s" stroke-width="1.2"/>' % (px - 10, py - 4, INK))
    poly(s, [(40, 388), (240, 388), (252, 440), (250, 592)], stroke="#111111", stroke_width=1.6, stroke_dasharray="2 7")
    # --- the skiway
    rect(s, 760, 140, 800, 640, "#ece7dc", 1.2)
    rect(s, 760, 140, 800, 290, "#f7f3ea", 0.8, 0, "#b9b0a0", 'stroke-dasharray="4 4"')     # the south third has drifted in
    gon(s, [(776, 430), (790, 440), (830, 500), (815, 508)], fill="#d9cfc0", stroke="#8c7b66", stroke_width=1)   # the plane's gouge
    for (x, y) in ((772, 446), (786, 458), (778, 470)):
        rect(s, x - 3, y - 2, x + 3, y + 2, "#b98a4a", 1)
    poly(s, [(756, 300), (756, 636)], stroke=BLOCK, stroke_width=2.4, stroke_dasharray="9 3")       # the groomer's windrow
    # --- roads in use
    for r in (SPINE, POWER_ROAD, SHIP_ROAD, CUT, RIM_ROAD, APRON_ROAD, GATE_SPUR):
        poly(s, r, stroke=ROAD, stroke_width=11, stroke_linejoin="round", stroke_linecap="round", stroke_opacity=0.6)
        poly(s, r, stroke="#f7f3ea", stroke_width=3.4, stroke_linejoin="round")
    poly(s, LOOP, stroke="#e2660f", stroke_width=2.2, stroke_dasharray="14 10", stroke_linejoin="round", marker_mid="url(#arr)")
    # --- drifted tracks
    for r in (KNOLL_ROAD, MET_TRACK, CAMP_TRACK, HANGAR_TRACK, PLANE_TRACK, SOUND_ROUTE):
        poly(s, r, stroke=ROAD, stroke_width=5, stroke_dasharray="3 9", stroke_linejoin="round", stroke_opacity=0.9)
    # --- the cut and its spoil berms, the ice pier
    for bx in (276, 293):
        poly(s, [(bx, 578), (bx, 600)], stroke=BLOCK, stroke_width=5)
    rect(s, 272, 664, 332, 686, "#e6dccb", 1.2, 3)
    # --- utilities
    for pl in POWER_LINES:
        poly(s, pl, stroke="#b01f8a", stroke_width=1.6, stroke_dasharray="10 3 2 3", stroke_linejoin="round")
        for (x, y) in pl:
            circ(s, x, y, 2.2, "#b01f8a", "#b01f8a", 0.5)
    poly(s, FUEL_LINE, stroke="#2a2a2a", stroke_width=2.6, stroke_linejoin="round")
    poly(s, FUEL_LINE, stroke="#f2c230", stroke_width=1.1, stroke_dasharray="6 6", stroke_linejoin="round")
    poly(s, mp.UTILIDOR, stroke="#6a4fc0", stroke_width=3, stroke_dasharray="3 4")
    for hl in HAND_LINES:
        poly(s, hl, stroke="#d99a12", stroke_width=2.2, stroke_dasharray="2 5")
    # --- the Drift Line: snow fences with their drift banks (lee side, north)
    for (a, b) in DRIFT_LINE:
        gon(s, [a, b, (b[0] - 5, b[1] + 16), (a[0] - 5, a[1] + 16)], fill="#c9d8f2", stroke="#7f95bd", stroke_width=1)
        poly(s, [a, b], stroke=BLOCK, stroke_width=3.2)
    # --- lee drift tails behind the big buildings (the only drifts on the shelf)
    lee_tail(s, 575, 300, 645, 350, 46); lee_tail(s, 225, 320, 268, 342, 34)
    lee_tail(s, 830, 262, 885, 304, 38); lee_tail(s, 815, 510, 847, 520, 24); lee_tail(s, 312, 202, 348, 230, 22)
    # --- the Glass Line (the drill yard): boarded south and west, mesh north and east, the north side flattened
    x0, y0, x1, y1 = YARD
    rect(s, x0, y0, x1, y1, "#e9e1d2", 0.5, 0, "none")
    poly(s, [(x0, y1), (x0, 460)], stroke=BLOCK, stroke_width=3.2)
    poly(s, [(x0, 444), (x0, y0), (x1, y0)], stroke=BLOCK, stroke_width=3.2)                       # boarded: blocks views
    poly(s, [(x1, y0), (x1, 380)], stroke="#4b5568", stroke_width=2, stroke_dasharray="5 3")
    poly(s, [(x1, 392), (x1, y1), (540, y1)], stroke="#4b5568", stroke_width=2, stroke_dasharray="5 3")
    poly(s, [(x0, y1), (450, y1)], stroke="#4b5568", stroke_width=2, stroke_dasharray="5 3")
    poly(s, [(450, y1), (540, y1)], stroke="#c0213a", stroke_width=2, stroke_dasharray="1 6")       # the flattened run
    # yard contents
    rect(s, 450, 395, 520, 452, "#f0b43a", 2)
    rect(s, 479, 434, 491, 446, "#e8553a", 2)
    for (a, b, c, d) in ((527, 400, 547, 418), (527, 424, 560, 442)):
        rect(s, a, b, c, d, "#c98a4b", 1.2, 4)
    rect(s, 428, 372, 500, 378, "#7a7f8c", 1); rect(s, 428, 382, 470, 387, "#7a7f8c", 1)                 # pipe racks
    rect(s, 566, 370, 584, 380, "#5f8fcf", 1.4)                                                         # the assay office
    rect(s, 420, 400, 432, 424, "#9aa4b5", 1.2)                                                         # mud tanks
    rect(s, 588, 380, 604, 392, "none", 1.4, 2, "#c0213a")                                               # Assay Gate
    rect(s, 409, 444, 421, 460, "none", 1.4, 2, "#c0213a")                                               # Crew Gate
    # --- buildings that stay
    mods = [(318, 528, 342, 538), (348, 548, 372, 556), (382, 548, 406, 556), (412, 528, 436, 538), (382, 478, 406, 486), (348, 478, 372, 486)]
    bridges = [((342, 533), (352, 552)), ((372, 552), (382, 552)), ((406, 552), (416, 538)), ((424, 528), (400, 486)), ((382, 482), (372, 482)), ((350, 486), (330, 528))]
    for (a, b) in bridges:
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#5f6b80" stroke-width="7" stroke-linecap="round"/>' % (*P(*a), *P(*b)))
    for m in mods:
        rect(s, *m, "#e8553a", 1.6)
    rect(s, 225, 320, 268, 342, "#5f8fcf", 1.8)
    for (x, y) in mp_tanks():
        circ(s, x, y, 6 * S, "#dcdfe6", INK, 1.6)
    rect(s, 168, 285, 222, 376, "none", 2.4, 0, BLOCK, 'stroke-dasharray="8 3"')                        # the bund (kept)
    rect(s, 575, 300, 645, 350, "#3e8f7a", 1.8)
    rect(s, 830, 262, 885, 304, "#8d97a8", 1.8, 10)
    for (x, y) in ((900, 250), (900, 270)):
        cx, cy = P(x, y)
        s.add('<ellipse cx="%.1f" cy="%.1f" rx="%.1f" ry="%.1f" fill="#2e3a4c" stroke="%s"/>' % (cx, cy, 9 * S, 5 * S, INK))
    rect(s, 886, 238, 914, 282, "none", 2, 0, BLOCK, 'stroke-dasharray="8 3"')
    rect(s, 728, 394, 742, 406, "#e8553a", 1.6)
    gon(s, [(806, 492), (868, 538), (872, 532), (812, 486)], fill="#cfd6df", stroke=INK, stroke_width=1.8)
    gon(s, [(814, 552), (866, 482), (873, 488), (821, 558)], fill="#cfd6df", stroke=INK, stroke_width=1.6)
    gon(s, [(862, 528), (874, 545), (879, 541), (870, 524)], fill="#f08a24", stroke=INK, stroke_width=1.4)
    rect(s, 312, 202, 348, 230, "#efe7d6", 1.2)
    rect(s, 316, 205, 328, 213, "#3e8f7a", 1.2)
    circ(s, 585, 135, 10 * S, "#fbf6ea", INK, 2.2)
    gon(s, [(245, 690), (350, 688), (372, 700), (350, 712), (245, 710)], fill="#c8382e", stroke=INK, stroke_width=2)
    rect(s, 250, 692, 272, 708, "#f3efe6", 1.6)
    gon(s, [(476, 592), (500, 590), (506, 604), (482, 610)], fill="#9ad8ee", stroke=INK, stroke_width=1.8)
    # --- new story places
    w = math.radians(WIND_TO)
    for (x, y) in CARGO_LINES:                                                                           # the Cargo Lines
        ex, ey = x + math.cos(w) * CARGO_LEN, y + math.sin(w) * CARGO_LEN
        poly(s, [(x, y), (ex, ey)], stroke="#cfc4ae", stroke_width=6 * S, stroke_linecap="butt")
        poly(s, [(x, y), (ex, ey)], stroke=BLOCK, stroke_width=2, stroke_dasharray="12 5")
    rect(s, *RETRO, "#d8cdb8", 1.2, 0, INK, 'stroke-dasharray="5 3"')                                    # the Retro Yard
    for (x, y) in ((596, 554), (612, 566), (628, 556), (604, 580), (626, 578)):
        rect(s, x - 4, y - 3, x + 4, y + 3, "#8a6f52", 0.8)
    rect(s, 722, 336, 734, 346, "#e8553a", 1.4)                                                         # Arrivals hut (Air Gate)
    rect(s, 736, 340, 754, 352, "none", 1.4, 2, "#c0213a")
    rect(s, 276, 582, 294, 594, "none", 1.4, 2, "#c0213a")                                               # Shore Gate
    rect(s, 296, 590, 304, 597, "#e8553a", 1.2)
    for (x, y, c) in ((100, 368, "#e8553a"), (112, 376, "#e8553a"), (122, 364, "#f2c230"), (104, 382, "#f2c230"), (116, 388, "#f2c230")):
        rect(s, x - 4, y - 3, x + 4, y + 3, c, 1)                                                        # Strain Camp
    circ(s, 338, 220, 5, "#e8553a")                                                                     # the met mast
    # the lifts (they run on station power)
    poly(s, ICE_ROAD, stroke=ROAD, stroke_width=11, stroke_linejoin="round", stroke_linecap="round", stroke_opacity=0.6)
    poly(s, ICE_ROAD, stroke="#f7f3ea", stroke_width=3.4, stroke_linejoin="round")
    poly(s, [(353, 578), (353, 592)], stroke=ROAD, stroke_width=11, stroke_opacity=0.6)
    for (bx0, by0, bx1, by1) in (FREIGHT_LIFT, MAN_LIFT):
        rect(s, bx0, by0, bx1, by1, "#f2c230", 2)
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="1.6"/>' % (*P(bx0, by0), *P(bx1, by1), INK))
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="%s" stroke-width="1.6"/>' % (*P(bx0, by1), *P(bx1, by0), INK))
    for hx in (344, 362):
        rect(s, hx - 1.5, 590, hx + 1.5, 602, "#1d2433", 0.5)                                           # the headframe's legs
    rect(s, 364, 582, 372, 589, "#e8553a", 1.2)                                                         # the winch house
    # watchtowers
    for (x, y) in ((584, 472), (421, 372)):
        px, py = P(x, y)
        s.add('<rect x="%.1f" y="%.1f" width="13" height="13" fill="#1d2433" stroke="#ffffff" stroke-width="1.5"/>' % (px - 6.5, py - 6.5))
    # --- sniper nests: view cones
    s.add('<g clip-path="url(#mapclip)">')
    for (nid, name, x, y, c, h, r) in NESTS:
        wedge(s, x, y, c, h, r, "#d98a00")
    s.add('</g>')
    # --- the deliberate long lanes
    for (a, b, label) in LANES:
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#c0213a" stroke-width="1.8" stroke-dasharray="6 5" '
              'marker-start="url(#arrR)" marker-end="url(#arrR)"/>' % (*P(*a), *P(*b)))
        mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        vertical = abs(a[0] - b[0]) < 5
        px, py = P(mx + (9 if vertical else 0), my + (0 if vertical else 5))
        s.text(px, py, label, 12, "#c0213a", "bold", "middle", rot=-90 if vertical else 0)
    # --- ziplines
    for z, (a, b) in ZIPS.items():
        pa, pb = P(a[0], a[1]), P(b[0], b[1])
        s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#12907f" stroke-width="2.6"/>' % (*pa, *pb))
        for p in (pa, pb):
            s.add('<circle cx="%.1f" cy="%.1f" r="4" fill="#ffffff" stroke="#12907f" stroke-width="2"/>' % p)
        s.text((pa[0] + pb[0]) / 2 + 7, (pa[1] + pb[1]) / 2 + (-22 if z == "Z3" else 0), z, 13, "#0c6d60", "bold")
    # --- main routes (players)
    routes = [
        [(545, 765), (560, 690), (566, 625), (520, 584), (500, 482)],                       # S2 - sea cave / fan - the breach
        [(20, 700), (150, 660), (270, 668), (286, 600), (296, 520), (330, 505)],            # S1 - pier - cut - Stilts
        [(905, 770), (760, 690), (665, 640), (662, 596), (640, 520), (598, 392)],           # S3 - slump - cargo lines - Assay Gate
        [(90, 112), (240, 200), (296, 290), (290, 340)],                                    # S4 - swale - Met - Power Plant
        [(745, 40), (660, 190), (655, 258), (640, 296)],                                    # S5 - swale - Cat Barn
        [(940, 400), (860, 380), (800, 345), (748, 345)],                                   # S6 - skiway crossing - Air Gate
        [(400, 352), (330, 300), (318, 160), (300, 60)],                                    # to X1
    ]
    for r in routes:
        poly(s, r, stroke="#1c7a3e", stroke_width=2.6, stroke_dasharray="2 6", stroke_linejoin="round", stroke_linecap="round", marker_end="url(#arrG)")
    # --- labels: the big places (kept) and the new story places
    def label(x, y, name, tier=None, sub=None, anchor="middle", size=17, col=INK):
        px, py = P(x, y)
        s.text(px, py, name, size, col, "bold", anchor)
        if tier:
            bx = px + (len(name) * size * 0.3 + 6 if anchor == "middle" else len(name) * size * 0.6 + 6)
            c = {"L4": "#c0213a", "L3": "#e2660f", "L2": "#2f7fbf", "L1": "#6b7a8f"}.get(tier[:2], "#6b7a8f")
            wd = 28 + (12 if "-" in tier else 0)
            s.add('<rect x="%.1f" y="%.1f" width="%d" height="18" rx="4" fill="%s"/>' % (bx, py - 14, wd, c))
            s.text(bx + wd / 2, py - 1, tier, 12, "#ffffff", "bold", "middle", halo=False)
        if sub:
            s.text(px, py + 15, sub, 12, "#46506a", "normal", anchor)
    label(497, 462, "THE GLASS YARD", "L4", "the drill, the core store", size=15)
    label(377, 520, "THE STILTS", "L3", None, size=15)
    label(178, 276, "POWER PLANT", "L2", "fuel farm in its bund")
    label(610, 328, "CAT BARN", "L2", "gantry hall, the Loft", size=15)
    label(672, 108, "RADAR KNOLL", "L3")
    label(352, 196, "MET GARDEN", "L1", None, "start", 15)
    label(860, 252, "HANGAR", "L2", None, size=15)
    label(876, 560, "THE PLANE", "L3")
    label(250, 728, "THE SHIP", "L3", None, "end")
    label(90, 420, "CREVASSE FIELD", "L1-L2", None, size=15)
    c2 = "#7a2c10"
    label(596, 408, "Assay Gate", None, None, "start", 13, c2)
    label(404, 438, "Crew Gate", None, None, "end", 13, c2)
    label(497, 492, "fence flattened", None, None, "middle", 12, "#c0213a")
    label(470, 530, "THE BLOWOUT FAN", None, "brine glaze, blue ice", size=13, col="#1f6a8a")
    label(270, 584, "Shore Gate", None, None, "end", 13, c2)
    label(272, 636, "THE CUT 9 m", None, None, "end", 13, c2)
    label(336, 668, "ICE PIER", "L2", None, "start", 13, c2)
    label(668, 520, "THE CARGO LINES", "L2", None, size=13, col=c2)
    label(616, 534, "RETRO YARD", "L1", None, size=13, col=c2)
    label(700, 322, "AIR GATE", "L2", "arrivals hut", "end", 13, c2)
    label(110, 344, "STRAIN CAMP", "L1-L2", None, size=13, col=c2)
    label(430, 300, "THE DRIFT LINE (snow fences, 2.5 m banks)", None, None, size=12, col=BLOCK)
    label(640, 652, "EAST SLUMP 22 m", None, None, "end", 12, "#2d4f86")
    label(690, 618, "SLUMP HOIST", None, None, "start", 12, c2)
    label(366, 616, "PIER LIFT", None, None, "start", 12, c2)
    label(146, 618, "THE GULLY 9 m", None, None, "start", 12, "#2d4f86")
    label(730, 376, "TOWER", "L1", None, "end", 13)
    s.text(*P(808, 300), "SKIWAY (north 350 m groomed)", 12, "#5a4e3c", "bold", "start", rot=-90)
    s.text(*P(640, 780), "SEA ICE  z 0", 18, "#38607c", "bold", "middle", italic=True)
    s.text(*P(880, 592), "ICE CLIFF 12 m, snow lip", 12, "#2d4f86", "bold", "middle")
    s.text(*P(400, 248), "THE FETCH (open on purpose)", 13, "#2f5f9f", "bold", "middle", italic=True)
    s.text(*P(92, 300), "WEST FLAT", 12, "#2f5f9f", "bold", "middle", italic=True)
    s.text(*P(868, 462), "EAST PLAIN", 12, "#2f5f9f", "bold", "middle", italic=True)
    s.text(*P(500, 618), "serac", 12, "#1f6a8a", "bold", "middle")
    s.text(*P(520, 34), "nunatak ridge z 25-44", 13, "#4b3f52", "normal", "middle")
    s.text(*P(355, 368), "utilidor (below)", 11, "#5a3fb0", "bold", "middle", italic=True, rot=-13)
    # the old big shapes that go
    # --- nests' ids
    for (nid, name, x, y, c, h, r) in NESTS:
        px, py = P(x, y)
        s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="#d98a00" stroke="%s" stroke-width="1.4"/>'
              % (px, py - 9, px + 9, py, px, py + 9, px - 9, py, INK))
        s.text(px + 11, py - 6, nid, 13, "#8a5200", "bold")
    # --- small points of interest
    for (n, name, x, y) in SMALL:
        px, py = P(x, y)
        s.add('<circle cx="%.1f" cy="%.1f" r="9.5" fill="#ffffff" stroke="#7a2c10" stroke-width="2"/>' % (px, py))
        s.text(px, py + 4, str(n), 11, "#7a2c10", "bold", "middle", halo=False)
    # --- kept though they fail the real place test
    for (k, x, y) in KEPT_FAILS:
        px, py = P(x, y)
        s.add('<rect x="%.1f" y="%.1f" width="22" height="16" rx="3" fill="#c0213a"/>' % (px - 11, py - 8))
        s.text(px, py + 4, k, 11, "#ffffff", "bold", "middle", halo=False)
    # --- spawns and extracts
    for sid, (name, side, x0, y0, x1, y1) in mp.SPAWNS.items():
        col = "#2f6fd0" if side == "Sea" else "#7a3fb0"
        rect(s, x0, y0, x1, y1, col, 1.5, 0, col, 'fill-opacity="0.25"')
        cx, cy = P((x0 + x1) / 2, (y0 + y1) / 2)
        s.add('<polygon points="%.1f,%.1f %.1f,%.1f %.1f,%.1f" fill="%s" stroke="%s" stroke-width="1"/>' % (cx, cy - 8, cx + 8, cy + 6, cx - 8, cy + 6, col, INK))
        lx = cx + 14 if x1 < 900 else cx - 14
        s.text(lx, cy + 5 if (x1 - x0) < 30 else cy + 22, "%s %s" % (sid, name), 12, col, "bold", "start" if x1 < 900 else "end")
    ext = dict((k, (v[0], v[1], v[2], v[4])) for k, v in mp.EXTRACTS.items())
    ext["X6"] = ("Cliff Relay", 700, 600, "ICE SPIKES")
    for xid, (name, x, y, kind) in ext.items():
        px, py = P(x, y)
        s.add('<circle cx="%.1f" cy="%.1f" r="12" fill="#1c9a56" stroke="%s" stroke-width="1.6"/>' % (px, py, INK))
        s.add('<circle cx="%.1f" cy="%.1f" r="16.5" fill="none" stroke="#1c9a56" stroke-width="1.6"/>' % (px, py))
        s.text(px, py + 4, xid[1], 12, "#ffffff", "bold", "middle", halo=False)
        s.text(px + 20, py + (16 if xid != "X6" else -12), "%s %s (%s)" % (xid, name, kind), 11, "#0f5c33", "bold")
    # --- the wind rose
    wx, wy = P(430, 765)
    s.add('<line x1="%.1f" y1="%.1f" x2="%.1f" y2="%.1f" stroke="#4a6fa8" stroke-width="4" marker-end="url(#arrW)"/>'
          % (wx + 14, wy + 38, wx - 14, wy - 38))
    s.text(wx + 22, wy + 6, "WIND", 13, "#4a6fa8", "bold")
    s.text(wx + 22, wy + 21, "from SSE", 11, "#4a6fa8")
    legend(s)
    s.save(os.path.join(OUT, "story_plan.svg"), DEFS)

def mp_tanks():
    return ((182, 300), (182, 330), (182, 360), (208, 300))

def legend(s):
    x = PX
    s.add('<rect x="%d" y="96" width="%d" height="1240" fill="#fbfbfd" stroke="#c9ceda" stroke-width="1"/>' % (x, CW - x - 18))
    s.text(x + 14, 122, "LEGEND", 19, INK, "bold", halo=False)
    y = [146]
    def row(draw, text, sub=None, col=0):
        bx = x + 14 + col * 395
        draw(bx, y[0])
        s.text(bx + 50, y[0] + 5, text, 13, INK, halo=False)
        if sub:
            s.text(bx + 50, y[0] + 19, sub, 11, "#5a6478", halo=False)
    def line(colr, w, dash=""):
        return lambda bx, by: s.add('<line x1="%d" y1="%d" x2="%d" y2="%d" stroke="%s" stroke-width="%s" stroke-dasharray="%s"/>' % (bx, by, bx + 38, by, colr, w, dash))
    def box(fill, stroke=INK, dash=""):
        return lambda bx, by: s.add('<rect x="%d" y="%d" width="38" height="14" fill="%s" stroke="%s" stroke-width="1.4" stroke-dasharray="%s"/>' % (bx, by - 7, fill, stroke, dash))
    left = [
        (line(ROAD, 8), "Road in use (the train ploughs it)", "orange dashes: the train's haul loop"),
        (line(ROAD, 5, "3 9"), "Track drifted over since the season", "flags only; walk it, the train does not"),
        (line(BLOCK, 3.2), "Blocks ground views", "boarded fence, snow fence and bank, berm, windrow"),
        (line("#4b5568", 2, "5 3"), "Mesh fence (see and shoot through)", "red box: a gate; red dots: flattened"),
        (line("#b01f8a", 1.6, "10 3 2 3"), "Power: pole line from the generator hall", None),
        (line("#2a2a2a", 2.6), "Fuel line: ship to the fuel farm", None),
        (line("#d99a12", 2.2, "2 5"), "Hand line with storm lamps", None),
        (line("#111111", 1.6, "2 7"), "Black-flag line (crevasse hazard)", None),
        (line("#7f95bd", 7), "Swale: a fold 1.5 m deep to walk in", None),
        (box("#c9d8f2", "#7f95bd"), "Drift: only in a building's lee or behind a fence", None),
        (box("url(#glaze)", "#3d93b8"), "Blowout fan: brine-glazed blue ice", None),
        (box("url(#open)", "#5b8fd0", "3 6"), "Open on purpose", None),
    ]
    right = [
        (line("#c0213a", 1.8, "6 5"), "Deliberate long lane, with its length", None),
        (lambda bx, by: s.add('<path d="M%d %d L%d %d A40 40 0 0 0 %d %d Z" fill="#d98a00" fill-opacity="0.25" stroke="#d98a00" stroke-dasharray="6 4"/>' % (bx, by + 6, bx + 38, by - 8, bx + 38, by + 16)),
         "Sniper nest N1-N9 and its view cone", "each is a place with a story, a way up and a blind side"),
        (lambda bx, by: (s.add('<circle cx="%d" cy="%d" r="9.5" fill="#ffffff" stroke="#7a2c10" stroke-width="2"/>' % (bx + 19, by)), s.text(bx + 19, by + 4, "7", 11, "#7a2c10", "bold", "middle", halo=False)),
         "Small point of interest 1-21", "list below"),
        (line("#1c7a3e", 2.6, "2 6"), "Main route from a spawn", None),
        (lambda bx, by: s.add('<circle cx="%d" cy="%d" r="9" fill="#1c9a56" stroke="%s"/>' % (bx + 19, by, INK)), "Extract X1-X6 (beam station)", "X6 needs ICE SPIKES"),
        (box("#2f6fd0"), "Drop zone, Sea side S1-S3", None),
        (box("#7a3fb0"), "Drop zone, Land side S4-S6", None),
        (lambda bx, by: s.add('<rect x="%d" y="%d" width="13" height="13" fill="#1d2433"/>' % (bx + 12, by - 6)), "Watchtower (a PICKET turret's post)", None),
        (line("#12907f", 2.6), "Zipline Z1-Z3", "Z1 is now the radar's supply ropeway"),
        (box("#f2c230"), "Lift (runs on station power)", "the Pier Lift (freight) and the Slump Hoist"),
        (lambda bx, by: (s.add('<rect x="%d" y="%d" width="22" height="16" rx="3" fill="#c0213a"/>' % (bx + 8, by - 8)), s.text(bx + 19, by + 4, "K", 11, "#ffffff", "bold", "middle", halo=False)),
         "Kept though it fails the real place test", "K2 guard towers, K3 the knoll's shoulders"),
        (box("#c0213a"), "Loot tier badge L1-L4", None),
    ]
    y0 = y[0]
    for (d, t, sub) in left:
        row(d, t, sub, 0); y[0] += 34
    y[0] = y0
    for (d, t, sub) in right:
        row(d, t, sub, 1); y[0] += 34
    yy = y0 + 13 * 34 + 14
    s.text(x + 14, yy, "SNIPER NESTS (height, longest view in clear weather)", 15, INK, "bold", halo=False)
    nest_txt = [
        "N1 Monkey board z 34: wind walls on three sides, opens north-west. 190 m. Up: the caged stair, Z2.",
        "N2 Knoll ledge z 32: between two rock shoulders, sees the spine and the yard's south fence. 270 m. Up: road, two chutes.",
        "N3 Ship's bridge z 19: the pier, the Pier Lift, the Cut's mouth (not into it). 220 m. Blind astern. Up: the breach, the stair.",
        "N4 Skiway tower z 18: windows east only: the skiway, the plane, the hangar. 200 m. Up: the stair on its blind west side.",
        "N5 Met mast platform z 21: storm wall to the south-east; sees the Power Plant and the west flat. 200 m. One ladder.",
        "N6 North tower z 18: the Rim Road, the fan, the Retro Yard. 130 m.   N7 South tower z 18: Crew Gate, Ship Road. 130 m.",
        "N8 Plane's tail z 17: the skiway's north half and the Apron Road. 200 m. Up: the wing. Blind north and east.",
        "N9 Survey cairn z 34 (ridge outcrop): the Fetch and the knoll's west chute; cannot see X1. 230 m. Up: the saddle path.",
    ]
    yy += 20
    for t in nest_txt:
        s.text(x + 14, yy, t, 11.5, "#2a3348", halo=False); yy += 17
    yy += 12
    s.text(x + 14, yy, "SMALL POINTS OF INTEREST (one about every 100-140 m of a walk)", 15, INK, "bold", halo=False)
    yy += 20
    for i, (n, name, px_, py_) in enumerate(SMALL):
        cx = x + 14 + (i % 2) * 395
        s.text(cx, yy + (i // 2) * 17, "%d  %s" % (n, name), 12, "#2a3348", halo=False)
    yy += 11 * 17 + 14
    s.text(x + 14, yy, "HOW FAR YOU SEE", 15, INK, "bold", halo=False)
    yy += 20
    for t in ["CLEAR 420 m (today 650), SNOWFALL 160 m (new), WHITEOUT 35 m (as today).",
              "In clear weather the layout itself stops the views: no place on the ground sees further than 290 m,",
              "no nest sees more than two places, and no nest sees an always-open extract."]:
        s.text(x + 14, yy, t, 12, "#2a3348", halo=False); yy += 17
    yy += 12
    s.text(x + 14, yy, "WHAT GOES", 15, INK, "bold", halo=False)
    yy += 20
    for t in ["The two 55 m wide drift ramps (now two lifts on station power, the Cut, the Gully, the slump); the loop round nothing;",
              "about 1,330 open-ground fill pieces; the two drifts across the skiway; three of the four blue-ice ponds."]:
        s.text(x + 14, yy, t, 12, "#2a3348", halo=False); yy += 17
    # scale
    sy = 1296
    s.text(x + 14, sy - 14, "SCALE", 15, INK, "bold", halo=False)
    for i in range(4):
        s.add('<rect x="%.1f" y="%d" width="%.1f" height="9" fill="%s" stroke="%s" stroke-width="1"/>' % (x + 14 + i * 50 * S, sy, 50 * S, INK if i % 2 == 0 else "#ffffff", INK))
    for i in range(5):
        s.text(x + 14 + i * 50 * S, sy + 26, "%d%s" % (i * 50, " m" if i == 4 else ""), 12, INK, anchor="middle", halo=False)
    nx = CW - 70
    s.add('<polygon points="%d,150 %d,112 %d,150 %d,142" fill="%s"/>' % (nx - 11, nx, nx + 11, nx, INK))
    s.text(nx, 168, "N", 16, INK, "bold", "middle", halo=False)

def tables():
    L = sum(dist(LOOP[i], LOOP[i + 1]) for i in range(len(LOOP) - 1))
    print("haul loop: %.0f m, %.1f min at 5 m/s (two stops, 40 s)" % (L, (L / 5.0 + 40) / 60))
    def path(*p):
        return sum(dist(p[i], p[i + 1]) for i in range(len(p) - 1))
    print("Stilts to the ship's gangway by the Cut: %.0f m, %.0f s" % (path((375, 515), (296, 520), (285, 588), (288, 662), (305, 684)),
          path((375, 515), (296, 520), (285, 588), (288, 662), (305, 684)) / 7.0))
    print("S1 to the Cut's foot: %.0f m; to the Gully: %.0f m" % (dist((15, 702), (288, 662)), dist((15, 702), (130, 640))))
    print("S3 to the East Slump: %.0f m; X6 to the slump: %.0f m" % (dist((915, 775), (662, 640)), dist((700, 600), (662, 620))))
    pl = [(n, x, y) for (n, _, x, y) in SMALL] + [(k, v[0], v[1]) for k, v in mp.POIS.items()] + \
         [("cargo", 660, 440), ("retro", 615, 568), ("pierlift", 353, 596), ("hoist", 680, 600), ("air", 738, 345), ("shore", 285, 588), ("camp", 110, 372), ("pier", 300, 676)]
    worst = []
    for (n, x, y) in pl:
        d = min(dist((x, y), (q[1], q[2])) for q in pl if q[0] != n)
        worst.append((d, n))
    worst.sort(key=lambda w: w[0])
    print("nearest-neighbour distance between places: min %.0f m (%s), median %.0f m, max %.0f m (%s)"
          % (worst[0][0], worst[0][1], worst[len(worst) // 2][0], worst[-1][0], worst[-1][1]))
    # the emptiest spot on the shelf and the sea ice: how far from any place
    far, at = 0, None
    for gx in range(20, 950, 10):
        for gy in range(110, 790, 10):
            d = min(dist((gx, gy), (q[1], q[2])) for q in pl)
            if d > far:
                far, at = d, (gx, gy)
    print("the emptiest spot: %s, %.0f m from the nearest place; places: %d" % (at, far, len(pl)))

def before_after():
    from PIL import Image, ImageDraw, ImageFont
    top = Image.open(os.path.join(OUT, "..", "..", "..", "art", "mocks", "maps", "rimewell", "capture", "top.png")).convert("RGB")
    plan_png = Image.open(os.path.join(OUT, "story_plan.png")).convert("RGB")
    # the plan's map area only (no legend)
    crop = plan_png.crop((OX - 40, OY - 10, int(OX + W_M * S) + 12, int(OY + H_M * S) + 30))
    # top.png is an ortho 980 m wide over the play area: crop it to the 960 x 800 m bounds about its middle
    tw, th = top.size
    mpp = 980.0 / tw
    cw, ch = int(960 / mpp), int(800 / mpp)
    left, upper = (tw - cw) // 2, max(0, (th - ch) // 2)
    t = top.crop((left, upper, left + cw, min(th, upper + ch)))
    Hh = 1000
    a = t.resize((int(t.width * Hh / t.height), Hh), Image.LANCZOS)
    b = crop.resize((int(crop.width * Hh / crop.height), Hh), Image.LANCZOS)
    pad, head = 24, 86
    sheet = Image.new("RGB", (a.width + b.width + pad * 3, Hh + head + pad), "#ffffff")
    d = ImageDraw.Draw(sheet)
    try:
        f1 = ImageFont.truetype("segoeuib.ttf", 34); f2 = ImageFont.truetype("segoeui.ttf", 20)
    except OSError:
        f1 = f2 = ImageFont.load_default()
    d.text((pad, 10), "TODAY (in-game, from above)", font=f1, fill="#1d2433")
    d.text((pad, 52), "about 1,770 fill pieces spread evenly; two 55 m drift ramps; a loop road round nothing", font=f2, fill="#46506a")
    d.text((a.width + pad * 2, 10), "THE STORY LAYOUT (plan, to approve)", font=f1, fill="#1d2433")
    d.text((a.width + pad * 2, 52), "roads between places, a perimeter with gates and towers, cover from what the site holds, open ground left open", font=f2, fill="#46506a")
    sheet.paste(a, (pad, head)); sheet.paste(b, (a.width + pad * 2, head))
    sheet.save(os.path.join(OUT, "story_before_after.png"))
    print("wrote story_before_after.png", sheet.size)

if __name__ == "__main__":
    if "--before-after" in sys.argv:
        before_after()
    else:
        plan()
        tables()
        print("wrote story_plan.svg")
