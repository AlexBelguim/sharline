"""Draws story_plan.svg / story_plan.png and story_before_after.png for HOLLOW SUN's story pass (STORY_LAYOUT.md).

    cd "F:/git/val etf/design/maps/canyon_reactor/src"
    PYTHONIOENCODING=utf-8 python make_story_plan.py

The gorge, the dam and the built places come from layout.py (unchanged). Everything the story pass adds (roads, the
perimeter, utilities, the small points of interest, the nests, the lanes and the blocked views) is in STORY below, in
the design frame (metres, x east, y north). PNG rendering uses headless Chrome, as make_plan.py.
"""
import math
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFont

import make_plan as mp
from layout import *  # noqa: F401,F403
from make_plan import COL, INK, P, S, X, Y, path

OUT = mp.OUT
REPO = os.path.abspath(os.path.join(OUT, "..", "..", ".."))
TOP = os.path.join(REPO, "art", "mocks", "maps", "hollow_sun", "capture", "top.png")

PANEL_W = 470
CW, CH = int(mp.OX + mp.MAP_W + 16 + PANEL_W + 14), mp.CH

ROAD, ROAD_OLD, FENCE, PIPE, POWER, POLE = "#6E655A", "#9A8F80", "#3B3B3B", "#3F7F8C", "#E2A400", "#7A5A2E"
NEST, LANE, BLOCK, STEP, SMALL, OPEN = "#C2185B", "#E8590C", "#555555", "#A8783F", "#0B6FA4", "#8A7A52"

# ---------------------------------------------------------------------------------------------- the story layer
ROADS = {  # id: (kind, points). kind: road (used, graded), track (two ruts), foot (worn path), old (abandoned)
    "West Road": ("road", [(0, 600), (60, 598), (105, 592), (160, 572), (215, 580), (262, 625), (300, 650), (322, 660)]),
    "Mesa Road": ("road", [(322, 660), (372, 676), (404, 662), (430, 686), (446, 704)]),
    "Shore Track": ("track", [(300, 722), (318, 790), (352, 860), (392, 898)]),
    "Strip spur": ("track", [(252, 722), (247, 796)]),
    "Wells Track N": ("track", [(262, 625), (290, 560), (318, 490), (330, 452)]),
    "Wells Track S": ("track", [(330, 436), (318, 395), (304, 330), (300, 318)]),
    "Ranch Track": ("old", [(300, 288), (280, 230), (250, 180), (236, 160)]),
    "Well spur": ("track", [(322, 444), (285, 430), (215, 428)]),
    "Ranch Road": ("old", [(0, 152), (150, 152), (200, 150)]),
    "Lip Track": ("old", [(250, 160), (300, 190), (360, 205), (420, 222), (452, 232)]),
    "Rim Path": ("foot", [(322, 660), (390, 630), (462, 600)]),
    "Shore Path": ("foot", [(405, 900), (420, 830), (444, 765), (462, 730)]),
    "Ranch Trail": ("foot", [(452, 232), (440, 170), (455, 120), (420, 70), (402, 20)]),
    "Redmesa Road": ("road", [(1200, 412), (1140, 402), (1092, 392), (1000, 398), (905, 402)]),
    "Village Road": ("road", [(1100, 393), (1116, 470), (1114, 560), (1090, 625), (1052, 668), (1010, 720), (960, 768),
                              (915, 790), (850, 766), (800, 738), (752, 712)]),
    "Tower Track": ("track", [(905, 402), (925, 345), (950, 262), (985, 205)]),
    "Quarry Track": ("old", [(950, 262), (900, 190), (840, 150), (770, 118), (735, 105)]),
    "Powder spur": ("old", [(840, 150), (826, 128)]),
    "Floor Track": ("old", [(514, 53), (520, 120), (600, 190), (690, 228), (776, 290), (812, 402), (806, 486), (735, 560),
                            (650, 622), (606, 672)]),
    "West Bank Path": ("foot", [(402, 20), (455, 150), (518, 244), (536, 272), (640, 300), (728, 420), (680, 520),
                                (596, 626)]),
}
AIRSTRIP = [(62, 762), (245, 798)]
# natural steps and ribs of cap rock that break the plateaus (id: (points, what))
STEPS = {
    "Step W": [(0, 396), (90, 380), (180, 400), (262, 384), (306, 394)],
    "Step W2": [(330, 398), (420, 380), (470, 392)],
    "Notch rib S": [(92, 468), (108, 540), (104, 580)],
    "Notch rib N": [(104, 604), (98, 650), (118, 716)],
    "Step E": [(852, 592), (940, 574), (1030, 590), (1104, 574)],
    "Step E2": [(1124, 572), (1200, 586)],
    "Fin Line S": [(1122, 630), (1136, 700), (1134, 748)],
    "Fin Line N": [(1130, 792), (1126, 830), (1104, 884)],
    "North Rib": [(800, 892), (880, 872), (975, 890), (1042, 878)],
    "Step S": [(800, 210), (890, 186), (966, 172)],
    "Step S2": [(1078, 160), (1200, 140)],
}
WASHES = [  # dry washes cut 1.5-2.5 m into the mesas: the hidden ways across
    [(20, 486), (80, 474), (130, 446), (215, 436), (285, 438), (322, 450)],
    [(130, 722), (170, 692), (206, 676), (232, 650)],
    [(960, 862), (1010, 832), (1060, 842), (1110, 806), (1190, 812)],
    [(940, 424), (990, 404), (1030, 414), (1080, 364), (1140, 344), (1190, 304)],
    [(80, 204), (130, 222), (170, 202), (230, 232), (290, 214)],
    [(560, 40), (640, 70), (700, 60), (790, 80), (870, 60)],
]
PIPELINE = [(215, 428), (285, 430), (330, 448), (335, 520), (335, 668), (350, 735), (384, 782), (418, 800)]
TOWN_MAIN = [(748, 900), (830, 860), (930, 836), (990, 760), (1004, 712)]
TRUNK = [(812, 752), (880, 742), (960, 738), (1050, 748), (1130, 770), (1200, 778)]
UPLINK_SPUR = [(790, 748), (742, 716), (632, 729), (590, 746), (545, 750), (500, 743), (466, 726)] + PYLONS[1:]
FENCES = {
    "Uplink compound": ([(245, 660), (320, 660), (320, 722), (245, 722), (245, 660)], []),
    "Plant fence W": ([(418, 744), (410, 692), (436, 668), (468, 684)], [(430, 686)]),
    "Plant fence E": ([(752, 792), (842, 794), (856, 732), (796, 700), (756, 698)], [(850, 766)]),
    "Ranch fence": ([(186, 106), (292, 106), (292, 186), (186, 186), (186, 106)], [(200, 150), (250, 186)]),
    "Quarry fence": ([(646, 140), (750, 140), (750, 66)], [(735, 105)]),
}
GATES = [("West Gate", 105, 592), ("East Gate", 1092, 392)]
SIRENS = [(590, 644), (736, 446), (644, 288), (430, 62), (800, 300), (545, 756)]
SPOIL = [(1000, 318), (1060, 311), (1122, 305)]

# small points of interest: (n, name, x, y)
SMALL_POI = [
    (1, "Overrun: the seeding plane off the strip's end", 48, 756),
    (2, "Strip shade: open hangar, windsock, flare racks", 256, 806),
    (3, "Wash Camp: a Claimant crew's camp in the wash", 172, 690),
    (4, "Left Luggage: bags in rows at the Uplink gate", 330, 652),
    (5, "Water truck with a flat, hose still out", 292, 556),
    (6, "Well A and the Seep Bore's rig on its hole", 228, 430),
    (7, "Scalers' Memorial: hard hats on stakes", 462, 600),
    (8, "Fork Bridge: burnt out; a pickup in the slot", 300, 303),
    (9, "Second Tank: stock tank, dead wind pump", 360, 205),
    (10, "Ranch Gate: cattle grid, the OUR WATER sign", 150, 152),
    (11, "Shore Picnic: shelter, grills, a boat trailer", 312, 932),
    (12, "Town Intake: pump hut, pipe down the wall", 748, 900),
    (13, "Struck drone: a LOOKOUT in a scorch ring", 930, 912),
    (14, "Line crew truck: boom up under the trunk line", 1160, 762),
    (15, "Hush Queue: cars nose to tail, doors open", 782, 722),
    (16, "Grader at the Cut, mid rockfall clearing", 1114, 560),
    (17, "Stalled supply convoy at the shut gate", 1146, 404),
    (18, "Shuttle bus at the Lift Head shelter", 912, 416),
    (19, "Spoil Tips and the Tip Squat (Unlinked)", 1062, 296),
    (20, "Powder House: the quarry's bermed magazine", 826, 128),
    (21, "Gauging station: hut, cable and gauge car", 600, 644),
    (22, "The Jam: drift logs, the launch off the spillway", 618, 584),
    (23, "Washed muck cars, half buried on the bar", 738, 462),
    (24, "Buried hauler: a cab in the Talus Run's rockfall", 824, 322),
    (25, "Last Warning: siren mast, sign, a wrecked raft", 430, 62),
    (26, "Adit spill: muck cars on rails out of the portal", 528, 262),
]
# sniper nests: (id, name, x, y, [(bearing deg from east, half angle, range m)])
NESTS = [
    ("N1", "The Spire", 1060, 150, [(138.8, 16, 310)]),
    ("N2", "Anvil survey hut", 684, 404, [(31, 36, 195), (-97, 14, 155)]),
    ("N3", "Signal Edge vent-watch hut", 735, 706, [(167, 15, 215)]),
    ("N4", "Overlook viewing deck", 452, 712, [(-14, 42, 140)]),
    ("N5", "Bucket Line head", 452, 232, [(22, 17, 215)]),
    ("N6", "East Gate dust tower", 1092, 398, [(180, 8, 176), (6, 8, 110)]),
]
LANES = [  # designed long lanes: (label, a, b)
    ("L1 the crest 170 m", (468, 733), (628, 733)),
    ("L2 the strip 185 m", AIRSTRIP[0], AIRSTRIP[1]),
    ("L3 Redmesa Road 170 m", (1086, 386), (918, 394)),
    ("L6 the lower reach 225 m", (575, 225), (440, 45)),
    ("L4 Shelf straight 140 m", (848, 440), (836, 300)),
    ("L5 the tram span 170 m", (606, 546), (773, 578)),
]
BLOCKED = [  # views the layout breaks: (a, b, by)
    ((735, 706), (300, 690), "berm"),
    ((540, 600), (773, 572), "Sentinels"),
    ((230, 160), (282, 660), "Step W"),
    ((16, 610), (250, 690), "the Notch"),
    ((1184, 780), (1040, 690), "Fin Line"),
    ((860, 984), (880, 826), "North Rib"),
    ((1060, 150), (1150, 400), "spoil tips"),
    ((1010, 680), (1092, 396), "Step E"),
]
OPEN_ZONES = [("West flats", 150, 870), ("Rim flats", 470, 470), ("Signal flats", 1020, 950), ("East flats", 1010, 470),
              ("South Rim flats", 1090, 60), ("Saddle flats", 90, 290)]


def offset_rim(offsets, east, extra, y0, y1):
    o = interp(offsets) + extra
    pts = C + (N_E if east else -N_E) * o[:, None]
    return pts[(pts[:, 1] > y0) & (pts[:, 1] < y1)]


def draw():
    svg = mp.Svg(CW, CH)
    a = svg.add
    a(f'<rect width="{CW}" height="{CH}" fill="#FBF6EC"/>')
    svg.text(36, 34, "HOLLOW SUN: the story layout", 27, "bold", halo=False)
    svg.text(36, 58, "Top-down plan, to scale. What the story pass adds to today's map: roads, the perimeter, utilities, "
             "small points of interest, sniper nests, lanes and blocked views. Frame: x east, y north, metres.", 14.5,
             halo=False)
    a(f'<clipPath id="mapclip"><rect x="{mp.OX}" y="{mp.OY}" width="{mp.MAP_W}" height="{mp.MAP_H}"/></clipPath>')
    a('<g clip-path="url(#mapclip)">')
    a(f'<rect x="{mp.OX}" y="{mp.OY}" width="{mp.MAP_W}" height="{mp.MAP_H}" fill="{COL["mesa"]}"/>')
    for poly, col, op in [
        ([(640, 700), (744, 1000), (1200, 1000), (1200, 586), (1104, 574), (1030, 590), (940, 574), (852, 592),
          (700, 640)], COL["mesa_hi"], 1),
        ([(0, 0), (0, 396), (90, 380), (180, 400), (262, 384), (330, 398), (420, 380), (470, 392), (518, 244),
          (480, 150), (400, 0)], COL["mesa_lo"], 1),
        ([(0, 840), (0, 1000), (380, 1000), (392, 900), (412, 820), (300, 812), (150, 832)], COL["mesa_lo"], 1),
        ([(520, 0), (560, 80), (640, 130), (760, 185), (800, 210), (890, 186), (966, 172), (1078, 160), (1200, 140),
          (1200, 0)], COL["mesa_lo"], 0.55)]:
        a(f'<path d="{path(poly)}" fill="{col}" fill-opacity="{op}"/>')
    for w in WASHES:
        a(f'<path d="{path(smooth(w, 8), False)}" fill="none" stroke="#C9A06E" stroke-width="6" '
          f'stroke-linecap="round"/>')
    # the gorge (layout.py, as plan.svg)
    a(f'<path d="{path(GORGE)}" fill="{COL["cliff"]}"/>')
    a(f'<path d="{path(smooth(RESERVOIR_RIM, 8))}" fill="{COL["cliff"]}"/>')
    for poly in (LEDGE_W_POLY, LEDGE_E_POLY, NECK):
        a(f'<path d="{path(poly)}" fill="{COL["ledge"]}"/>')
    a(f'<path d="{path(FLOOR)}" fill="{COL["floor"]}"/>')
    a(f'<path d="{path(ANVIL_POLY)}" fill="{COL["anvil"]}" stroke="{INK}" stroke-width="2"/>')
    a(f'<path d="{path(WATER)}" fill="{COL["water"]}"/>')
    a(f'<path d="{path(smooth(RESERVOIR, 8))}" fill="{COL["res"]}"/>')
    rw, re_ = side(RIM_W, False), side(RIM_E, True)
    for pts, inward in ((rw[rw[:, 1] < 702], 1), (re_[re_[:, 1] < 702], -1)):
        a(f'<path d="{path(pts, False)}" fill="none" stroke="{INK}" stroke-width="2.4"/>')
        mp.rim_ticks(svg, pts, inward)
    rr = smooth(RESERVOIR_RIM, 8)
    a(f'<path d="{path(rr, False)}" fill="none" stroke="{INK}" stroke-width="2.4"/>')
    mp.rim_ticks(svg, rr, -1)
    for name, s in SLOTS.items():
        a(f'<path d="{path(smooth(s["pts"], 10), False)}" fill="none" stroke="{COL["slot"]}" stroke-width="8" '
          f'stroke-linecap="round" stroke-linejoin="round"/>')
    # steps and ribs of cap rock
    for name, pts in STEPS.items():
        sp = smooth(pts, 8)
        a(f'<path d="{path(sp, False)}" fill="none" stroke="{STEP}" stroke-width="5.5" stroke-linecap="round"/>')
        mp.rim_ticks(svg, sp, 1 if "rib" in name or "Fin" in name else -1, every=7, length=5, width=1.1)
    # the Talus Run's rockfall over the old haul road, and the spoil tips
    a(f'<path d="{path([(826, 338), (846, 330), (800, 286), (768, 282)])}" fill="#B98A62" stroke="{INK}" '
      f'stroke-width="1.2" stroke-dasharray="3 3"/>')
    for x, y in SPOIL:
        a(f'<ellipse cx="{X(x):.1f}" cy="{Y(y):.1f}" rx="{17*S:.1f}" ry="{12*S:.1f}" fill="#B98A62" stroke="{INK}" '
          f'stroke-width="1.4"/>')
        a(f'<ellipse cx="{X(x):.1f}" cy="{Y(y+2):.1f}" rx="{7*S:.1f}" ry="{5*S:.1f}" fill="#CFA77F"/>')
    # the dam, the halls, the towers
    dam = [(462, 724), (500, 740), (545, 747), (590, 743), (632, 726), (622, 699), (470, 699)]
    a(f'<path d="{path(dam)}" fill="{COL["concrete"]}" stroke="{INK}" stroke-width="2.2"/>')
    x0, y0, x1, y1 = TURBINE_HALL
    a(f'<path d="{path([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])}" fill="{COL["roof"]}" stroke="{INK}" '
      f'stroke-width="2"/>')
    for ix, iy in INTAKES:
        a(f'<path d="M{P((ix, 742))} L{P((ix, iy))}" stroke="{INK}" stroke-width="2"/>')
        a(f'<circle cx="{X(ix):.1f}" cy="{Y(iy):.1f}" r="{7*S:.1f}" fill="{COL["concrete"]}" stroke="{INK}" '
          f'stroke-width="2"/>')
    cx, cy = CORE["c"]
    a(f'<circle cx="{X(cx):.1f}" cy="{Y(cy):.1f}" r="{CORE["r"]*S:.1f}" fill="#FFF1C2" fill-opacity="0.8" '
      f'stroke="{INK}" stroke-width="2" stroke-dasharray="7 4"/>')
    for c, ang in [((605, 596), 35), ((684, 584), 50)]:
        a(f'<ellipse cx="{X(c[0]):.1f}" cy="{Y(c[1]):.1f}" rx="{5*S:.1f}" ry="{12*S:.1f}" '
          f'transform="rotate({ang} {X(c[0]):.1f} {Y(c[1]):.1f})" fill="{COL["cliff"]}" stroke="{INK}" '
          f'stroke-width="2"/>')
    # the Shelf (the haul road) and the airstrip
    a(f'<path d="{path(LEDGE_E_MID, False)}" stroke="{ROAD}" stroke-width="6.5" fill="none"/>')
    a(f'<path d="M{P(AIRSTRIP[0])} L{P(AIRSTRIP[1])}" stroke="#D9C39A" stroke-width="{16*S:.1f}"/>')
    a(f'<path d="M{P(AIRSTRIP[0])} L{P(AIRSTRIP[1])}" stroke="#FFFFFF" stroke-width="1.6" stroke-dasharray="14 10"/>')
    # roads
    style = {"road": (ROAD, 5.2, ""), "track": (ROAD, 3.0, ""), "old": (ROAD_OLD, 3.0, "9 6"), "foot": (ROAD, 1.8, "3 4")}
    for name, (kind, pts) in ROADS.items():
        col, w, dash = style[kind]
        d = f'stroke-dasharray="{dash}"' if dash else ""
        a(f'<path d="{path(pts, False)}" fill="none" stroke="#FFFFFF" stroke-opacity="0.7" stroke-width="{w+2.2}" '
          f'stroke-linecap="round" stroke-linejoin="round"/>')
        a(f'<path d="{path(pts, False)}" fill="none" stroke="{col}" stroke-width="{w}" stroke-linecap="round" '
          f'stroke-linejoin="round" {d}/>')
    # utilities
    for pts, col, w, dash in [(PIPELINE, PIPE, 3.4, ""), (TOWN_MAIN, PIPE, 2.2, "7 3"), (TRUNK, POWER, 3.2, "12 5"),
                              (UPLINK_SPUR, POWER, 2.4, "6 5")]:
        d = f'stroke-dasharray="{dash}"' if dash else ""
        a(f'<path d="{path(pts, False)}" fill="none" stroke="{col}" stroke-width="{w}" {d}/>')
    for pts in (TRUNK, UPLINK_SPUR[7:]):
        for x, y in pts:
            a(f'<rect x="{X(x)-4:.1f}" y="{Y(y)-4:.1f}" width="8" height="8" fill="{INK}"/>')
    for name in ("West Road", "Wells Track N", "Wells Track S", "Ranch Track", "Village Road", "Redmesa Road"):
        pts = np.asarray(ROADS[name][1], float)
        seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
        s = np.concatenate([[0], np.cumsum(seg)])
        for t in np.arange(15, s[-1], 32):
            i = min(np.searchsorted(s, t, side="right") - 1, len(pts) - 2)
            q = pts[i] + (pts[i + 1] - pts[i]) * (t - s[i]) / seg[i]
            d = (pts[i + 1] - pts[i]) / seg[i]
            q = q + np.array([-d[1], d[0]]) * 7
            a(f'<circle cx="{X(q[0]):.1f}" cy="{Y(q[1]):.1f}" r="2" fill="{POLE}"/>')
    # fences: the rim safety fence (8 m back from the lip) and the compounds
    for pts in (offset_rim(RIM_W, False, 8, 440, 690), offset_rim(RIM_E, True, 8, 410, 690)):
        a(f'<path d="{path(pts, False)}" fill="none" stroke="{FENCE}" stroke-width="1.5" stroke-dasharray="2 3 9 3"/>')
    for name, (pts, gates) in FENCES.items():
        a(f'<path d="{path(pts, False)}" fill="none" stroke="{FENCE}" stroke-width="1.8" stroke-dasharray="9 3 2 3"/>')
        for g in gates:
            a(f'<rect x="{X(g[0])-5:.1f}" y="{Y(g[1])-5:.1f}" width="10" height="10" fill="#FFFFFF" stroke="{INK}" '
              f'stroke-width="1.8"/>')
    for name, x, y in GATES:
        a(f'<rect x="{X(x)-7:.1f}" y="{Y(y)-7:.1f}" width="14" height="14" fill="#FFFFFF" stroke="{INK}" '
          f'stroke-width="2.4"/>')
        a(f'<path d="M{X(x)-7:.1f},{Y(y)+7:.1f} L{X(x)+7:.1f},{Y(y)-7:.1f}" stroke="{INK}" stroke-width="2"/>')
    # buildings of the places (schematic, to scale)

    def b(x, y, w, h, fill="#F7F3EA", rot=0):
        a(f'<rect x="{X(x)-w*S/2:.1f}" y="{Y(y)-h*S/2:.1f}" width="{w*S:.1f}" height="{h*S:.1f}" fill="{fill}" '
          f'stroke="{INK}" stroke-width="1.5" transform="rotate({rot} {X(x):.1f} {Y(y):.1f})"/>')

    mid = LEDGE_W_MID
    for i in range(4, len(mid) - 8, 4):
        p, q = mid[i], mid[i + 1]
        d = (q - p) / np.linalg.norm(q - p)
        n = np.array([-d[1], d[0]])
        c = p - n * 4
        a(f'<path d="{path([c + d*4 + n*4, c + d*4 - n*5, c - d*4 - n*5, c - d*4 + n*4])}" fill="#F7F3EA" '
          f'stroke="{INK}" stroke-width="1.3"/>')
    a(f'<path d="M{P((324, 724))} Q{P((336, 690))} {P((324, 660))}" stroke="#A0522D" stroke-width="7" fill="none"/>')
    a(f'<circle cx="{X(282):.1f}" cy="{Y(692):.1f}" r="{13*S:.1f}" fill="#DFF7FB" stroke="{INK}" stroke-width="2"/>')
    for args in [(262, 674, 18, 10), (280, 716, 12, 8), (447, 716, 16, 12), (400, 905, 16, 10, "#F7F3EA", 20),
                 (330, 444, 16, 10), (236, 150, 14, 10), (262, 132, 16, 12), (214, 168, 8, 6), (606, 540, 12, 9),
                 (773, 572, 12, 9), (836, 346, 16, 10, "#F7F3EA", 12), (840, 429, 10, 6), (840, 439, 10, 6), (902, 392, 9, 12),
                 (856, 448, 10, 8), (1090, 388, 10, 8), (880, 812, 12, 8), (700, 88, 18, 10), (670, 112, 10, 8),
                 (826, 128, 7, 5), (256, 808, 14, 10, "#EADFC8"), (748, 902, 7, 6), (600, 646, 5, 4),
                 (735, 706, 5, 4), (684, 404, 6, 5), (644, 690, 8, 6)]:
        b(*args)
    for x in (990, 1012, 1034):
        for y in (660, 680, 700):
            b(x, y, 11, 9)
    for x, y in [(352, 452), (352, 436), (1046, 700)]:
        a(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="{3.5*S:.1f}" fill="#D6DCE0" stroke="{INK}" stroke-width="1.4"/>')
    for x, y in [(866, 790), (890, 800), (872, 818)]:
        a(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="{6*S:.1f}" fill="#FFFFFF" stroke="{INK}" stroke-width="1.5"/>')
    # the Switchyard (moved to Signal Edge) and the Mirror Field
    a(f'<rect x="{X(780):.1f}" y="{Y(772):.1f}" width="{44*S:.1f}" height="{36*S:.1f}" fill="#E8E1CF" stroke="{INK}" '
      f'stroke-width="1.6"/>')
    for i in range(3):
        for j in range(2):
            b(790 + i * 12, 746 + j * 14, 6, 5, "#9BA4AA")
    for i in range(7):
        a(f'<rect x="{X(152 + i*12):.1f}" y="{Y(548):.1f}" width="{4*S:.1f}" height="{44*S:.1f}" fill="#A9D6E2" '
          f'stroke="{INK}" stroke-width="1.2"/>')
    for x, y in [(988, 178), (1004, 196), (1022, 170), (1040, 190), (1012, 150), (1048, 138), (996, 132), (1030, 208)]:
        a(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="{4*S:.1f}" fill="{COL["cliff"]}" stroke="{INK}" '
          f'stroke-width="1.3"/>')
    a(f'<path d="{path([(654, 72), (742, 72), (742, 133), (700, 120), (654, 133)])}" fill="#D9A774" stroke="{INK}" '
      f'stroke-width="1.5" fill-opacity="0.6"/>')
    # movers that are also the site's own works
    for k in ("gorge",):
        t = TRAMS[k]
        a(f'<path d="M{P(t["a"])} L{P(t["b"])}" stroke="{INK}" stroke-width="2"/>')
    t = TRAMS["overland"]
    a(f'<path d="M{P(t["a"])} L{P(t["tower"])} L{P(t["out"])}" stroke="{INK}" stroke-width="2" fill="none"/>')
    a(f'<path d="M{P(LIFT["foot"])} L{P(LIFT["head"])}" stroke="#1E7A45" stroke-width="5"/>')
    for zid, (na, nb, _) in ZIPLINES.items():
        pa, pb = mp.node(na), mp.node(nb)
        a(f'<path d="M{P(pa)} L{P(pb)}" stroke="{COL["zip"]}" stroke-width="2" stroke-dasharray="7 5"/>')
        a(f'<rect x="{X(pa[0])-4:.1f}" y="{Y(pa[1])-4:.1f}" width="8" height="8" fill="{COL["zip"]}" stroke="{INK}" '
          f'stroke-width="1"/>')
    for x, y in SIRENS:
        a(f'<path d="M{X(x):.1f},{Y(y)-7:.1f} L{X(x)+6:.1f},{Y(y)+5:.1f} L{X(x)-6:.1f},{Y(y)+5:.1f} Z" fill="#FFD23F" '
          f'stroke="{INK}" stroke-width="1.4"/>')
    # open zones
    for name, x, y in OPEN_ZONES:
        svg.text(X(x), Y(y), name, 13, fill=OPEN, anchor="middle", style="italic")
        svg.text(X(x), Y(y) + 15, "open on purpose", 11, fill=OPEN, anchor="middle", style="italic")
    # blocked views
    for pa, pb, by in BLOCKED:
        m = ((pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2)
        a(f'<path d="M{P(pa)} L{P(pb)}" stroke="{BLOCK}" stroke-width="1.6" stroke-dasharray="2 5"/>')
        a(f'<path d="M{X(m[0])-6:.1f},{Y(m[1])-6:.1f} l12,12 m0,-12 l-12,12" stroke="{BLOCK}" stroke-width="2.6"/>')
        svg.text(X(m[0]) + 9, Y(m[1]) - 7, by, 11, fill=BLOCK, style="italic")
    # nests and their view cones
    for nid, name, x, y, cones in NESTS:
        for brg, half, rng in cones:
            a0, a1 = math.radians(brg - half), math.radians(brg + half)
            p0 = (x + rng * math.cos(a0), y + rng * math.sin(a0))
            p1 = (x + rng * math.cos(a1), y + rng * math.sin(a1))
            a(f'<path d="M{P((x, y))} L{P(p0)} A{rng*S:.1f},{rng*S:.1f} 0 0 0 {P(p1)} Z" fill="{NEST}" '
              f'fill-opacity="0.13" stroke="{NEST}" stroke-width="1.2" stroke-dasharray="5 3"/>')
    # lanes
    for label, pa, pb in LANES:
        a(f'<path d="M{P(pa)} L{P(pb)}" stroke="{LANE}" stroke-width="2.6" marker-start="url(#arrl)" '
          f'marker-end="url(#arrl)"/>')
    # extracts and spawns
    for xid, (name, n, _, _) in EXTRACTS.items():
        p = mp.node(n)
        dx, dy = {"X1": (-30, -30), "X2": (30, 0), "X3": (-34, 16), "X4": (-6, -26)}[xid]
        mp.extract_badge(svg, X(p[0]) + dx, Y(p[1]) + dy, xid)
    mp.extract_badge(svg, X(545), Y(724) + 2, "X5")
    for sid, sd in SPAWN_SIDE.items():
        p = mp.node(sid)
        mp.spawn_badge(svg, min(max(X(p[0]), mp.OX + 18), mp.OX + mp.MAP_W - 18),
                       min(max(Y(p[1]), mp.OY + 20), mp.OY + mp.MAP_H - 16), sid, sd)
    for nid, name, x, y, cones in NESTS:
        a(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="11" fill="{NEST}" stroke="{INK}" stroke-width="1.8"/>')
        svg.text(X(x), Y(y) + 4.2, nid, 10.5, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    for n, name, x, y in SMALL_POI:
        a(f'<circle cx="{X(x):.1f}" cy="{Y(y):.1f}" r="9.5" fill="{SMALL}" stroke="#FFFFFF" stroke-width="1.8"/>')
        svg.text(X(x), Y(y) + 4, str(n), 10.5, "bold", fill="#FFFFFF", anchor="middle", halo=False)
    # labels: major places
    for s, x, y, anchor in [
        ("UPLINK STATION", 282, 738, "middle"), ("Mirror Field", 190, 496, "middle"), ("The Dust Strip", 150, 808, "middle"),
        ("Boathouse", 400, 926, "start"), ("Overlook", 404, 722, "end"), ("Lift Pump 2", 366, 470, "start"),
        ("Windmill Ranch", 238, 92, "middle"), ("Swallow Row", 498, 596, "end"), ("Tram West", 596, 520, "end"),
        ("The Anvil", 684, 372, "middle"), ("Bone Bar", 648, 322, "middle"), ("Drain Adit", 500, 282, "end"),
        ("Canyon Mouth", 470, 22, "start"), ("DAM CREST", 545, 770, "middle"), ("Turbine Hall", 552, 660, "middle"),
        ("CORE HALL", 700, 742, "middle"), ("Core Portal", 660, 676, "start"), ("Switchyard", 802, 780, "middle"),
        ("Comms Array", 905, 836, "start"), ("Staff Village", 1012, 634, "middle"), ("Tram East", 790, 590, "start"),
        ("Haul Camp", 866, 452, "start"), ("Cliff Lift", 802, 386, "end"), ("Lift Head", 900, 378, "start"),
        ("Overland Terminal", 818, 338, "end"), ("Tram Tower", 944, 336, "start"), ("Hoodoo Garden", 1020, 226, "middle"),
        ("South Rim Quarry", 700, 50, "middle"), ("The Strand / Ford", 640, 650, "start"), ("The Sentinels", 700, 600, "start"),
        ("The Shelf", 746, 630, "start"), ("Talus Run", 780, 270, "start"), ("West Gate (the Notch)", 108, 616, "middle"),
        ("East Gate", 1088, 372, "end"), ("Fork Gap", 322, 310, "start"),
    ]:
        big = s.isupper()
        svg.text(X(x), Y(y), s, 15 if big else 13, "bold", anchor=anchor)
    for s, x, y in [("WEST MESA z 86", 60, 920), ("SIGNAL MESA z 92", 1090, 978), ("EAST MESA z 82", 1100, 500),
                    ("SADDLEBACK z 78", 90, 60), ("SOUTH RIM z 74", 960, 60), ("RESERVOIR (low: the drought)", 560, 880),
                    ("Dry Fork", 400, 292), ("Corkscrew", 980, 520), ("Step W (4-6 m)", 60, 372),
                    ("Step E (4-8 m)", 960, 556), ("Fin Line", 1150, 690), ("North Rib", 900, 860),
                    ("to Redmesa", 1150, 432), ("trunk line to Redmesa", 1080, 730), ("the badlands", 30, 580)]:
        svg.text(X(x), Y(y), s, 12 if s.isupper() or "RES" in s else 11.5, "bold" if s.isupper() else "normal",
                 anchor="middle", style="normal" if s.isupper() else "italic")
    for label, pa, pb in LANES:
        m = ((pa[0] + pb[0]) / 2, (pa[1] + pb[1]) / 2)
        off = {"L1": (0, -8), "L2": (0, 20), "L3": (0, -9), "L4": (-66, 44), "L5": (0, 18), "L6": (58, 10)}[label[:2]]
        svg.text(X(m[0]) + off[0], Y(m[1]) + off[1], label, 11.5, "bold", fill=LANE, anchor="middle")
    a('</g>')
    a(f'<rect x="{mp.OX}" y="{mp.OY}" width="{mp.MAP_W}" height="{mp.MAP_H}" fill="none" stroke="{INK}" '
      f'stroke-width="3"/>')
    for v in range(0, 1201, 100):
        a(f'<path d="M{X(v):.1f},{Y(0):.1f} v8" stroke="{INK}" stroke-width="1.5"/>')
        svg.text(X(v), Y(0) + 24, str(v), 12, anchor="middle", halo=False)
    # scale bar and north
    bx, by = X(20), Y(52)
    a(f'<rect x="{bx-8:.1f}" y="{by-30:.1f}" width="{300*S+70:.1f}" height="50" fill="#FBF6EC" stroke="{INK}" '
      f'stroke-width="1.5"/>')
    for i in range(3):
        a(f'<rect x="{bx + i*100*S:.1f}" y="{by:.1f}" width="{100*S:.1f}" height="8" '
          f'fill="{INK if i % 2 == 0 else "#FFFFFF"}" stroke="{INK}" stroke-width="1"/>')
        svg.text(bx + (i + 1) * 100 * S, by - 8, f"{(i+1)*100} m", 12, anchor="middle", halo=False)
    nx, ny = X(1150), Y(940)
    a(f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="26" fill="#FFFFFF" stroke="{INK}" stroke-width="2"/>')
    a(f'<path d="M{nx:.1f},{ny-20:.1f} L{nx+8:.1f},{ny+8:.1f} L{nx:.1f},{ny+2:.1f} L{nx-8:.1f},{ny+8:.1f} Z" '
      f'fill="{INK}"/>')
    svg.text(nx, ny + 22, "N", 12, "bold", anchor="middle", halo=False)

    # ------------------------------------------------------------------------------------------ the legend panel
    px = mp.OX + mp.MAP_W + 16
    a(f'<rect x="{px}" y="{mp.OY}" width="{PANEL_W}" height="{mp.MAP_H}" fill="#FFFFFF" stroke="{INK}" '
      f'stroke-width="2"/>')
    y = mp.OY + 28
    tx = px + 62

    def head(s):
        nonlocal y
        svg.text(px + 14, y, s, 15.5, "bold", halo=False)
        y += 21

    def row(sym, s, size=12.5):
        nonlocal y
        a(sym(px + 34, y - 4))
        svg.text(tx, y, s, size, halo=False)
        y += 18.5

    def line(col, w, dash=""):
        d = f'stroke-dasharray="{dash}"' if dash else ""
        return lambda x, yy: f'<path d="M{x-20},{yy} h40" stroke="{col}" stroke-width="{w}" {d}/>'

    head("Connections")
    row(line(ROAD, 5.2), "Road in use (graded; the haul road on the Shelf)")
    row(line(ROAD, 3.0), "Track (two ruts)")
    row(line(ROAD_OLD, 3.0, "9 6"), "Abandoned road or track")
    row(line(ROAD, 1.8, "3 4"), "Worn footpath")
    row(line(FENCE, 1.8, "9 3 2 3"), "Fence: compounds, the plant, the rim (8 m back)")
    row(lambda x, yy: f'<rect x="{x-7}" y="{yy-7}" width="14" height="14" fill="#FFFFFF" stroke="{INK}" '
        f'stroke-width="2.2"/><path d="M{x-7},{yy+7} l14,-14" stroke="{INK}" stroke-width="2"/>',
        "Gate with a booth and a boom")
    row(line(POWER, 3.2, "12 5"), "Power: the trunk line, the Uplink spur (pylons)")
    row(lambda x, yy: "".join(f'<circle cx="{x-16+i*11}" cy="{yy}" r="2.2" fill="{POLE}"/>' for i in range(4)),
        "Pole line along a road (lamps at the gates)")
    row(line(PIPE, 3.4), "Pipeline (wells to the reservoir); dashed: town main")
    row(lambda x, yy: f'<path d="M{x},{yy-7} l6,12 h-12 Z" fill="#FFD23F" stroke="{INK}" stroke-width="1.4"/>',
        "Vent horn mast")
    row(line(COL["zip"], 2, "7 5"), "Zipline: an old cableway, its head tower at the top")
    y += 6
    head("Ground and views")
    row(line(STEP, 5.5), "Cap-rock step or rib, 4-8 m: breaks the plateau")
    row(line("#C9A06E", 6), "Dry wash, 1.5-2.5 m deep: the hidden way across")
    row(lambda x, yy: f'<ellipse cx="{x}" cy="{yy}" rx="14" ry="8" fill="#B98A62" stroke="{INK}" stroke-width="1.3"/>',
        "Spoil tip or rockfall")
    row(lambda x, yy: f'<path d="M{x-20},{yy} h40" stroke="{LANE}" stroke-width="2.6" marker-start="url(#arrl)" '
        f'marker-end="url(#arrl)"/>', "Designed long lane (L1-L6)")
    row(lambda x, yy: f'<path d="M{x-20},{yy} h40" stroke="{BLOCK}" stroke-width="1.6" stroke-dasharray="2 5"/>'
        f'<path d="M{x-5},{yy-5} l10,10 m0,-10 l-10,10" stroke="{BLOCK}" stroke-width="2.4"/>',
        "View the layout breaks, and by what")
    row(lambda x, yy: f'<path d="M{x-18},{yy+7} L{x+18},{yy-8} A40,40 0 0 1 {x+18},{yy+8} Z" fill="{NEST}" '
        f'fill-opacity="0.18" stroke="{NEST}" stroke-width="1.2" stroke-dasharray="5 3"/>',
        "A nest's view cone (what it can see, no more)")
    row(lambda x, yy: f'<rect x="{x-17}" y="{yy-10}" width="34" height="20" rx="6" fill="{COL["extract"]}" '
        f'stroke="{INK}" stroke-width="1.8"/>', "Extract X1-X4; X5 Stack Gallery (HEAT MANTLE)")
    row(lambda x, yy: f'<path d="M{x-14},{yy-10} l11,19 h-22 Z" fill="{COL["west"]}" stroke="{INK}" stroke-width="1.6"/>'
        f'<path d="M{x+12},{yy-10} l11,19 h-22 Z" fill="{COL["east"]}" stroke="{INK}" stroke-width="1.6"/>',
        "Drop-pod zones: west side, east side")
    y += 6
    head("Sniper nests (each a place with a way up and a counter)")
    for nid, name, *_ in NESTS:
        row(lambda x, yy, nid=nid: f'<circle cx="{x}" cy="{yy}" r="10" fill="{NEST}" stroke="{INK}" stroke-width="1.6"/>'
            f'<text x="{x}" y="{yy+4}" font-family="{mp.FONT}" font-size="10" font-weight="bold" fill="#FFFFFF" '
            f'text-anchor="middle">{nid}</text>', name)
    y += 6
    head("Small points of interest (one story each)")
    for n, name, *_ in SMALL_POI:
        row(lambda x, yy, n=n: f'<circle cx="{x}" cy="{yy}" r="9" fill="{SMALL}" stroke="{INK}" stroke-width="1"/>'
            f'<text x="{x}" y="{yy+4}" font-family="{mp.FONT}" font-size="10" font-weight="bold" fill="#FFFFFF" '
            f'text-anchor="middle">{n}</text>', name, 12)
    y += 8
    svg.text(px + 14, y, "Spacing: a small story every 90-140 m along a road, track or", 11.5, halo=False,
             style="italic")
    svg.text(px + 14, y + 15, "bank; never two within 60 m; nothing man-made off a road or line.", 11.5, halo=False,
             style="italic")
    defs = mp.DEFS + (f'<marker id="arrl" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" '
                      f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="{LANE}"/></marker>')
    return svg.save("story_plan.svg", defs)


def before_after(plan_png):
    """Today's top-down capture (cropped to the map's bounds) beside the plan's map."""
    top = Image.open(TOP).convert("RGB")
    mpp = 1800.0 / top.width                      # the capture is an ortho shot 1800 m wide, centred on the map
    w, h = W_M / mpp, H_M / mpp
    box = (round(top.width / 2 - w / 2), round(top.height / 2 - h / 2), round(top.width / 2 + w / 2),
           round(top.height / 2 + h / 2))
    plan = Image.open(plan_png).convert("RGB").crop((mp.OX, mp.OY, int(mp.OX + mp.MAP_W), int(mp.OY + mp.MAP_H)))
    H = 1100
    W = round(H * W_M / H_M)
    before = top.crop(box).resize((W, H), Image.LANCZOS)
    after = plan.resize((W, H), Image.LANCZOS)
    pad, bar = 24, 70
    out = Image.new("RGB", (W * 2 + pad * 3, H + bar + pad), "#FBF6EC")
    d = ImageDraw.Draw(out)
    try:
        f = ImageFont.truetype("segoeuib.ttf", 30)
        f2 = ImageFont.truetype("segoeui.ttf", 20)
    except OSError:
        f = f2 = ImageFont.load_default()
    out.paste(before, (pad, bar))
    out.paste(after, (pad * 2 + W, bar))
    d.text((pad, 8), "HOLLOW SUN today (capture/top.png)", font=f, fill=INK)
    d.text((pad, 42), "3486 fill pieces: scatter on a grid, cover every 18 m along the routes, no roads, no perimeter",
           font=f2, fill=INK)
    d.text((pad * 2 + W, 8), "The story layout (story_plan.png)", font=f, fill=INK)
    d.text((pad * 2 + W, 42), "roads, gates, lines and pipes, 26 small stories, 6 nests, steps and washes that break the views",
           font=f2, fill=INK)
    for x in (pad, pad * 2 + W):
        d.rectangle((x, bar, x + W - 1, bar + H - 1), outline=INK, width=3)
    p = os.path.join(OUT, "story_before_after.png")
    out.save(p)
    return p


def checks():
    """The spacing numbers quoted in STORY_LAYOUT.md 3."""
    big = ["crestM", "core", "turb", "portal", "overlook", "uplink", "swallowN", "swallowS", "tramW", "anvil", "bonebar",
           "mirror", "boathouse", "ranch", "adit", "comms", "staff", "tramE", "haul", "liftshelf", "terminal", "tower",
           "ranger", "hoodoo", "quarry", "strand"]
    pts = [(mp.node(n)[0], mp.node(n)[1]) for n in big] + [(330, 444), (802, 754), (150, 780), (897, 401)]
    small = [(x, y) for _, _, x, y in SMALL_POI]
    allp = np.array(pts + small, float)
    sm = np.array(small, float)
    d = np.linalg.norm(allp[:, None] - allp[None], axis=2) + np.eye(len(allp)) * 1e9
    ds = np.linalg.norm(sm[:, None] - sm[None], axis=2) + np.eye(len(sm)) * 1e9
    print(f"places: {len(allp)} ({len(pts)} big, {len(small)} small); nearest neighbour median "
          f"{np.median(d.min(1)):.0f} m, largest {d.min(1).max():.0f} m; closest two small places {ds.min():.0f} m")
    gx, gy = np.meshgrid(np.arange(10, 1200, 10), np.arange(10, 1000, 10))
    g = np.stack([gx.ravel(), gy.ravel()], 1)
    far = np.linalg.norm(g[:, None] - allp[None], axis=2).min(1)
    i = far.argmax()
    print(f"emptiest spot: ({g[i][0]:.0f}, {g[i][1]:.0f}), {far[i]:.0f} m from every place; "
          f"{(far > 150).mean() * 100:.0f} % of the map is over 150 m from a place")
    for sid in SPAWN_SIDE:
        p = mp.node(sid)[:2]
        dd = np.linalg.norm(allp - p, axis=1)
        print(f"  {sid}: nearest place {dd.min():.0f} m")
    for n in ("S1", "S2", "S3", "S7", "S8", "S4", "S5", "S6"):
        print(f"  X5 from {n}: {np.linalg.norm(mp.node(n)[:2] - np.array([545, 735])):.0f} m")


if __name__ == "__main__":
    checks()
    p = draw()
    png = os.path.join(OUT, "story_plan.png")
    mp.render(p, png, CW, CH)
    print("wrote", p, png, before_after(png))
