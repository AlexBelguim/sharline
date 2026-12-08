"""Tideglass (design/maps/deep_city): draws plan.svg and section.svg and prints the route table.

A proposal layout. Design frame: x east, y north, z up, metres. Origin at the map's south-west corner.
Seabed datum z = 0 (the sand on the shelf), dome floors at z = 4, the sea surface at z = 40.

Run:  python make_plan.py      (writes ../plan.svg, ../section.svg; prints routes as a markdown table)
"""
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.dirname(HERE)

W, H = 600, 480  # map bounds, metres

# ----------------------------------------------------------------------------------------------- layout data
DOMES = {  # id: (x, y, r, label)
    "commons": (300, 240, 50, "THE COMMONS"),
    "greenhouse": (160, 300, 38, "THE GREENHOUSE"),
    "B1": (420, 300, 13, ""), "B2": (448, 330, 12, ""), "B3": (476, 296, 11, ""),
    "B4": (486, 354, 12, ""), "B5": (446, 372, 11, ""), "B6": (514, 326, 13, ""),
}
NODES = {  # junction nodes (small domes with a pressure door and stairs down to the Undercroft)
    "N node": (300, 302, 7), "E node": (362, 240, 7), "S node": (300, 178, 7), "W node": (238, 240, 7),
    "Gallery node": (392, 404, 7),
}
BOXES = {  # id: (x0, y0, x1, y1, label, fill)
    "archive": (265, 392, 335, 428, "THE ARCHIVE", "#E6E1F2"),
    "wetdock": (260, 67, 340, 103, "THE WET DOCK", "#E9E4D8"),
    "drydock": (120, 70, 200, 102, "THE DRY DOCK", "#E9E4D8"),
    "ventworks": (420, 95, 500, 150, "THE VENTWORKS", "#F3E2D0"),
    "capsules": (530, 337, 556, 353, "", "#F7E3DA"),
}
PUMP_HALL = (247, 277, 265, 291)  # under the Commons' north-west, on the Undercroft (z -4)
VAULT = (282, 398, 318, 422)  # under the Archive (z 0)
MOON_POOL = (282, 79, 318, 91)
DRY_RING = (175, 86, 6)
TUBES = [  # (points, width m, name)
    ([(300, 240), (300, 302), (300, 392)], 6, "N spoke"),
    ([(300, 240), (362, 240), (420, 300)], 6, "E spoke"),
    ([(300, 240), (300, 178), (300, 103)], 6, "S spoke"),
    ([(300, 240), (238, 240), (160, 300)], 6, "W spoke"),
    ([(335, 410), (392, 404), (446, 372)], 5, "Reef Gallery"),
    ([(260, 86), (200, 86)], 6, "Hangar Link"),
    ([(340, 90), (392, 90), (420, 108)], 5, "Pipe Gallery"),
    ([(420, 300), (448, 330)], 4, ""), ([(420, 300), (476, 296)], 4, ""), ([(448, 330), (486, 354)], 4, ""),
    ([(448, 330), (446, 372)], 4, ""), ([(476, 296), (514, 326)], 4, ""), ([(486, 354), (514, 326)], 4, ""),
    ([(514, 326), (531, 340)], 4, ""),
]
UNDERCROFT_R = 62
SEA_GATES = [45, 225, 315]  # degrees; the Pump Hall's own gate is at 135
WET_PORCHES = [(122, 300), (160, 338), (264.6, 275.4), (335.4, 275.4), (264.6, 204.6), (335.4, 204.6),
               (265, 402), (486, 366), (476, 285), (500, 122), (460, 95), (392, 397), (160, 70)]
PENS = [(198, 402), (214, 420), (232, 402), (198, 436), (232, 436), (250, 420)]
VENTS = [(515, 92), (542, 138), (520, 186), (563, 72), (566, 172)]
CURTAINS = [((250, 112), (250, 162), "C1"), ((372, 112), (372, 162), "C2"), ((330, 46), (480, 46), "C3")]
PIPE_ROAD = [(420, 135), (215, 135), (200, 102)]
SUB_CHANNEL = (290, 0, 310, 67)
WRECK = (548, 248, 58, 13, 78)  # centre x, y, length, width, heading deg
BOMMIES = [(110, 200, 9), (225, 165, 7), (380, 200, 8), (400, 430, 10), (520, 420, 12), (120, 150, 6),
           (90, 340, 8), (560, 440, 9), (230, 470, 10), (470, 225, 7), (210, 370, 6)]

EXTRACTS = {  # id: (x, y, name, kind, for)
    "X1": (300, 240, "Glass Lift", "scheduled", "all"),
    "X2": (300, 85, "The Mule", "timed", "all"),
    "X3": (175, 86, "Dry Dock", "drain", "north"),
    "X4": (543, 345, "Capsule Bay", "no pack", "south"),
    "X5": (150, 462, "North Bell", "always", "south"),
    "X6": (430, 22, "South Bell", "always", "north"),
}
SPAWNS = {  # id: (x0, y0, x1, y1, name, side)
    "S1": (12, 388, 52, 446, "Kelp North", "north"),
    "S2": (305, 448, 365, 472, "Reef Crest", "north"),
    "S3": (556, 282, 576, 336, "Wreck Shelf", "north"),
    "S4": (12, 28, 52, 92, "Kelp South", "south"),
    "S5": (215, 8, 275, 28, "Sand Flats", "south"),
    "S6": (550, 100, 576, 160, "Vent Field", "south"),
}
MOVERS = {  # id: (x, y, short name)
    "M1": (312, 252, "Glass Lift"), "M2": (300, 72, "The Mule"), "M3": (328, 98, "Dock crane"),
    "M4": (238, 206, "Ballast flood"), "M5": (172, 286, "Carousels"), "M6": (324, 399, "Vault door"),
    "M7": (462, 124, "Purge"), "M8": (262, 116, "Curtains"), "M9": (528, 200, "Vent lifts"),
    "M10": (128, 108, "Drain lever"), "M11": (240, 254, "Seals"), "M12": (543, 328, "Capsules"),
}
SEALS = [(300, 302), (362, 240), (300, 178), (238, 240), (392, 404), (230, 86), (380, 90)]
ENEMIES = {  # id: (x, y, text)
    "E1": (283, 222, "2 Ratter"), "E2": (148, 318, "3 Ratter, Limpet"), "E3": (318, 418, "Bulkhead, 2 Ratter, 2 Limpet"),
    "E4": (462, 342, "2 Ratter"), "E5": (482, 140, "Bulkhead, 2 Ratter, Limpet"), "E6": (276, 96, "2 Ratter, Limpet"),
    "E7": (70, 250, "2 Skate"), "E8": (345, 124, "2 Skate"), "E9": (528, 268, "2 Skate"),
}
BOSS_LAIRS = [(256, 284, "A"), (152, 92, "B")]
BOSS_PATROL = [(256, 284), (238, 240), (256.2, 196.2), (300, 178), (300, 103), (280, 86), (200, 86), (160, 86),
               (160, 70), (160, 58), (205, 118), (215, 135), (240, 170), (245.2, 185.2), (256.2, 196.2), (238, 240),
               (256, 284)]
LOOT = {  # label position: (x, y, tier)
    "commons": (300, 266, "L3"), "greenhouse": (160, 344, "L2"), "archive": (300, 433, "L4"),
    "bubbles": (470, 392, "L2-L3"), "ventworks": (460, 156, "L3"), "wetdock": (300, 108, "L3"),
    "drydock": (160, 108, "L2-L3"), "wreck": (534, 242, "L2-L3"), "undercroft": (300, 170, ""),
}

# ----------------------------------------------------------------------------------------------- routes
DRY, WET, FLOOD = 7.0, 4.2, 4.2  # sprint speeds: dry, in the sea, in the flooded Undercroft


def seg_len(pts):
    return sum(math.dist(a, b) for a, b in zip(pts, pts[1:]))


ROUTES = [  # (name, [(points, medium), ...], note)
    ("Commons rim to Greenhouse rim (W spoke)", [([(250, 240), (238, 240), (189, 277)], DRY)], ""),
    ("Commons rim to Archive door (N spoke)", [([(300, 290), (300, 392)], DRY)], ""),
    ("Commons rim to the Bubbles' B1 (E spoke)", [([(350, 240), (362, 240), (411, 291)], DRY)], ""),
    ("Commons rim to the Wet Dock door (S spoke)", [([(300, 190), (300, 103)], DRY)], ""),
    ("Wet Dock to Dry Dock (Hangar Link)", [([(260, 86), (200, 86)], DRY)], ""),
    ("Wet Dock to Ventworks (Pipe Gallery)", [([(340, 90), (392, 90), (420, 108)], DRY)], ""),
    ("Archive to the Bubbles' B5 (Reef Gallery)", [([(335, 410), (392, 404), (435, 376)], DRY)], ""),
    ("Undercroft, a full lap, dry", [([(300 + 62 * math.cos(math.radians(a)), 240 + 62 * math.sin(math.radians(a)))
                                       for a in range(0, 361, 5)], DRY)], "flooded: see next row"),
    ("Undercroft, a full lap, flooded", [([(300 + 62 * math.cos(math.radians(a)), 240 + 62 * math.sin(math.radians(a)))
                                           for a in range(0, 361, 5)], FLOOD)], ""),
    ("Greenhouse to Archive, outside through the pens", [([(160, 338), (215, 420), (265, 402)], WET)], "seabed"),
    ("Greenhouse to Dry Dock, outside through the kelp edge", [([(122, 300), (100, 200), (160, 70)], WET)], "seabed"),
    ("Bubbles to Ventworks, outside past the wreck", [([(476, 285), (500, 220), (500, 122)], WET)], "seabed"),
    ("Pipe Road, Ventworks to Dry Dock", [(PIPE_ROAD, WET)], "seabed, 2 curtains"),
    ("S1 Kelp North to the Greenhouse porch", [([(32, 417), (122, 300)], WET)], ""),
    ("S2 Reef Crest to the Archive porch", [([(335, 460), (265, 402)], WET)], ""),
    ("S3 Wreck Shelf to the Bubbles' B4 porch", [([(566, 309), (486, 366)], WET)], ""),
    ("S4 Kelp South to the Dry Dock porch", [([(32, 60), (160, 70)], WET)], ""),
    ("S5 Sand Flats into the moon pool (sub channel)", [([(245, 18), (300, 30), (300, 85)], WET)], "swim up the pool"),
    ("S6 Vent Field to the Ventworks porch", [([(563, 130), (500, 122)], WET)], ""),
    ("S1 to X6 South Bell, through the city", [([(32, 417), (122, 300)], WET), ([(160, 300), (238, 240), (300, 240), (300, 178),
                                              (300, 90), (392, 90), (420, 108), (460, 100)], DRY),
                                              ([(460, 95), (430, 22)], WET)], "the shortest mixed route"),
    ("S3 to X6 South Bell, all outside", [([(566, 309), (540, 200), (500, 80), (430, 22)], WET)], ""),
    ("S4 to X5 North Bell, up the kelp", [([(32, 60), (40, 250), (150, 462)], WET)], "outside"),
    ("S6 to X5 North Bell, through the city", [([(563, 130), (500, 122)], WET), ([(460, 122), (420, 108), (392, 90), (340, 90),
                                               (300, 90), (300, 240), (238, 240), (160, 300)], DRY),
                                               ([(160, 338), (150, 462)], WET)], ""),
    ("S2 to X3 Dry Dock, through the city", [([(335, 460), (265, 402)], WET), ([(300, 410), (300, 240), (300, 178), (300, 86),
                                              (200, 86), (175, 86)], DRY)], ""),
    ("S5 to X4 Capsule Bay, through the city", [([(245, 18), (300, 30), (300, 85)], WET), ([(300, 85), (300, 240), (362, 240),
                                               (420, 300), (476, 296), (514, 326), (543, 345)], DRY)], ""),
    ("Commons park to X2 The Mule (S spoke)", [([(300, 240), (300, 85)], DRY)], ""),
]


def route_rows():
    rows = []
    for name, legs, note in ROUTES:
        dist = sum(seg_len(p) for p, _ in legs)
        t = sum(seg_len(p) / v for p, v in legs)
        dry = sum(seg_len(p) for p, v in legs if v == DRY)
        rows.append((name, dist, dry, t, note))
    return rows


# ----------------------------------------------------------------------------------------------- plan.svg
S = 2.8
OX, OY = 40, 110


def P(x, y):
    return OX + x * S, OY + (H - y) * S


def fmt(v):
    return f"{v:.1f}"


def poly(pts):
    return " ".join(f"{fmt(P(x, y)[0])},{fmt(P(x, y)[1])}" for x, y in pts)


def text(x, y, s, size=16, weight="normal", fill="#1d2433", anchor="middle", extra=""):
    return (f'<text x="{fmt(x)}" y="{fmt(y)}" font-size="{size}" font-weight="{weight}" fill="{fill}" '
            f'text-anchor="{anchor}" {extra}>{s}</text>')


def halo_text(x, y, s, size=16, weight="bold", fill="#1d2433", anchor="middle"):
    return (text(x, y, s, size, weight, "white", anchor, 'stroke="white" stroke-width="5" stroke-linejoin="round"')
            + text(x, y, s, size, weight, fill, anchor))


def plan_svg():
    o = []
    WID, HEI = 2000, 1500
    o.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{WID}" height="{HEI}" viewBox="0 0 {WID} {HEI}" '
             f'font-family="Segoe UI, Arial, sans-serif">')
    o.append("""<defs>
<pattern id="kelp" width="22" height="22" patternUnits="userSpaceOnUse">
  <rect width="22" height="22" fill="#B9DDA6"/><path d="M4 20 q3 -8 0 -16 M14 21 q-3 -9 1 -18" stroke="#5E9E5A" stroke-width="2" fill="none"/></pattern>
<pattern id="reef" width="26" height="26" patternUnits="userSpaceOnUse">
  <rect width="26" height="26" fill="#F7CFC4"/><circle cx="7" cy="8" r="3" fill="#F29A8A"/><circle cx="19" cy="18" r="4" fill="#E9A2E0"/><circle cx="20" cy="6" r="2" fill="#FFD27A"/></pattern>
<pattern id="vents" width="24" height="24" patternUnits="userSpaceOnUse">
  <rect width="24" height="24" fill="#E3D3C1"/><path d="M3 21 l5 -9 l5 9 z" fill="#B49A85"/><circle cx="18" cy="7" r="2.4" fill="#fff" stroke="#9a8"/></pattern>
<pattern id="glass" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <rect width="10" height="10" fill="#D5F1F6"/><line x1="0" y1="0" x2="0" y2="10" stroke="#A9DDE8" stroke-width="2"/></pattern>
<linearGradient id="drop" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="#7FB8D9"/><stop offset="1" stop-color="#2F6FA3"/></linearGradient>
<marker id="arr" viewBox="0 0 10 10" refX="5" refY="5" markerWidth="5" markerHeight="5" orient="auto"><path d="M0 0 L10 5 L0 10 z" fill="#C92A2A"/></marker>
</defs>""")
    o.append(f'<rect width="{WID}" height="{HEI}" fill="#FBFAF6"/>')
    o.append(text(40, 46, "TIDEGLASS (deep_city): top-down plan, proposal v0.1", 30, "bold", anchor="start"))
    o.append(text(40, 80, "A seabed city on the ocean moon's shelf. x east, y north, metres. Seabed z 0, dome floors z 4, "
                          "sea surface z 40. Map 600 x 480 m.", 17, anchor="start", fill="#444"))
    x0, y0 = P(0, H)
    # seabed
    o.append(f'<rect x="{x0}" y="{y0}" width="{W * S}" height="{H * S}" fill="#F3E7C9" stroke="#333" stroke-width="2"/>')
    # sand flats (lighter)
    fx, fy = P(0, 55)
    o.append(f'<rect x="{fx}" y="{fy}" width="{W * S}" height="{55 * S}" fill="#FAF1DA"/>')
    # kelp
    kx, ky = P(0, H)
    o.append(f'<rect x="{kx}" y="{ky}" width="{85 * S}" height="{H * S}" fill="url(#kelp)" opacity="0.95"/>')
    o.append(f'<polygon points="{poly([(85, 360), (110, 330), (100, 250), (85, 220)])}" fill="url(#kelp)"/>')
    # reef crest
    rx, ry = P(0, H)
    o.append(f'<path d="M{fmt(rx)} {fmt(ry)} H{fmt(P(600, 0)[0])} V{fmt(P(0, 446)[1])} '
             f'Q{fmt(P(450, 430)[0])} {fmt(P(450, 430)[1])} {fmt(P(340, 440)[0])} {fmt(P(340, 440)[1])} '
             f'T{fmt(P(0, 444)[0])} {fmt(P(0, 444)[1])} Z" fill="url(#reef)"/>')
    for x, y, r in BOMMIES:
        cx, cy = P(x, y)
        o.append(f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{r * S}" fill="url(#reef)" stroke="#D98476" stroke-width="1.5"/>')
    # vent field
    o.append(f'<polygon points="{poly([(505, 60), (578, 60), (578, 205), (520, 205), (500, 160)])}" fill="url(#vents)" opacity="0.9"/>')
    # drop-off
    dx, dy = P(578, H)
    o.append(f'<rect x="{dx}" y="{dy}" width="{22 * S}" height="{H * S}" fill="url(#drop)"/>')
    o.append(halo_text(*P(589, 240), "THE DROP-OFF", 15, fill="#0d3b66").replace('text-anchor="middle"', 'text-anchor="middle" transform="rotate(90 %s %s)"' % tuple(fmt(v) for v in P(589, 240))))
    # sub channel
    sx, sy = P(SUB_CHANNEL[0], SUB_CHANNEL[3])
    o.append(f'<rect x="{sx}" y="{sy}" width="{20 * S}" height="{67 * S}" fill="#8EC3DD" stroke="#3b7fa8" stroke-dasharray="6 4"/>')
    o.append(halo_text(P(300, 30)[0] + 34, P(300, 30)[1], "sub channel z -8", 13, fill="#1d5c85", anchor="start"))
    # pens
    for x, y in PENS:
        cx, cy = P(x, y)
        o.append(f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{6 * S}" fill="none" stroke="#2a7f8f" stroke-width="2" stroke-dasharray="3 3"/>')
    o.append(halo_text(*P(225, 447), "Mariculture pens", 14, fill="#1d5c6a"))
    # pipe road
    o.append(f'<polyline points="{poly(PIPE_ROAD)}" fill="none" stroke="#8a6f55" stroke-width="{3.5 * S}" stroke-linecap="round" opacity="0.55"/>')
    o.append(f'<polyline points="{poly(PIPE_ROAD)}" fill="none" stroke="#5a4636" stroke-width="2" stroke-dasharray="10 6"/>')
    o.append(halo_text(*P(336, 141), "PIPE ROAD", 14, fill="#5a4636"))
    # wreck
    cx, cy, L, Wd, hd = WRECK
    px, py = P(cx, cy)
    o.append(f'<g transform="translate({fmt(px)} {fmt(py)}) rotate({-hd})"><path d="M{-L / 2 * S} {-Wd / 2 * S} H{L / 2 * S - 18} '
             f'Q{L / 2 * S + 14} 0 {L / 2 * S - 18} {Wd / 2 * S} H{-L / 2 * S} Z" fill="#D9CBB7" stroke="#6b5a48" stroke-width="2.5"/>'
             f'<rect x="-20" y="{-Wd / 2 * S + 6}" width="44" height="{Wd * S - 12}" fill="#C4B49C" stroke="#6b5a48"/></g>')
    o.append(halo_text(px - 40, py + 6, "WRECK", 15, fill="#5a4636"))
    o.append(halo_text(px - 40, py + 24, "KITTIWAKE", 13, fill="#5a4636"))
    # undercroft ring (below)
    ux, uy = P(300, 240)
    o.append(f'<circle cx="{ux}" cy="{uy}" r="{UNDERCROFT_R * S}" fill="none" stroke="#7C5CC4" stroke-width="{5 * S}" opacity="0.28"/>')
    o.append(f'<circle cx="{ux}" cy="{uy}" r="{UNDERCROFT_R * S}" fill="none" stroke="#5B3FA8" stroke-width="2" stroke-dasharray="8 6"/>')
    for a in SEA_GATES + [135]:
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        o.append(f'<line x1="{fmt(P(300 + 62 * ca, 240 + 62 * sa)[0])}" y1="{fmt(P(300 + 62 * ca, 240 + 62 * sa)[1])}" '
                 f'x2="{fmt(P(300 + 80 * ca, 240 + 80 * sa)[0])}" y2="{fmt(P(300 + 80 * ca, 240 + 80 * sa)[1])}" '
                 f'stroke="#5B3FA8" stroke-width="{3 * S}" stroke-dasharray="5 4" opacity="0.8"/>')
        gx, gy = P(300 + 84 * ca, 240 + 84 * sa)
        o.append(f'<rect x="{fmt(gx - 7)}" y="{fmt(gy - 7)}" width="14" height="14" fill="#5B3FA8" transform="rotate(45 {fmt(gx)} {fmt(gy)})"/>')
    # pump hall
    px0, py0 = P(PUMP_HALL[0], PUMP_HALL[3])
    o.append(f'<rect x="{px0}" y="{py0}" width="{18 * S}" height="{14 * S}" fill="#CFC2EE" stroke="#5B3FA8" stroke-width="2" stroke-dasharray="6 3"/>')
    o.append(halo_text(*P(236, 296), "PUMP HALL z -4", 13, fill="#4a2f94"))
    o.append(halo_text(*P(372, 184), "THE UNDERCROFT", 14, fill="#4a2f94", anchor="start"))
    o.append(halo_text(*P(372, 177), "Ballast Ring, z -2, below the city", 12, "normal", fill="#4a2f94", anchor="start"))
    # tubes
    for pts, w, name in TUBES:
        o.append(f'<polyline points="{poly(pts)}" fill="none" stroke="#1C6E8C" stroke-width="{w * S + 4}" stroke-linejoin="round"/>')
        o.append(f'<polyline points="{poly(pts)}" fill="none" stroke="#CDEFF5" stroke-width="{w * S}" stroke-linejoin="round"/>')
    # boxes
    for k, (a, b, c, d, label, fill) in BOXES.items():
        bx, by = P(a, d)
        o.append(f'<rect x="{bx}" y="{by}" width="{(c - a) * S}" height="{(d - b) * S}" fill="{fill}" stroke="#3a3a3a" stroke-width="3" rx="4"/>')
    # vault and moon pool and dry dock ring
    vx, vy = P(VAULT[0], VAULT[3])
    o.append(f'<rect x="{vx}" y="{vy}" width="{36 * S}" height="{24 * S}" fill="none" stroke="#6a55b5" stroke-width="2" stroke-dasharray="5 4"/>')
    mx, my = P(MOON_POOL[0], MOON_POOL[3])
    o.append(f'<rect x="{mx}" y="{my}" width="{36 * S}" height="{12 * S}" fill="#7EC4E0" stroke="#1C6E8C" stroke-width="2"/>')
    o.append(f'<rect x="{mx + 6}" y="{my + 6}" width="{32 * S}" height="{8 * S - 12}" rx="14" fill="#FFD24A" stroke="#333" stroke-width="2" opacity="0.85"/>')
    ddx, ddy = P(122, 100)
    o.append(f'<rect x="{ddx}" y="{ddy}" width="{76 * S}" height="{28 * S}" fill="#A8D6EA" opacity="0.6"/>')
    # domes
    for k, (x, y, r, label) in DOMES.items():
        cx, cy = P(x, y)
        o.append(f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{r * S}" fill="url(#glass)" stroke="#1C6E8C" stroke-width="3"/>')
    for k, (x, y, r) in NODES.items():
        cx, cy = P(x, y)
        o.append(f'<circle cx="{fmt(cx)}" cy="{fmt(cy)}" r="{r * S}" fill="#E8F7FA" stroke="#1C6E8C" stroke-width="2.5"/>')
    # commons interior: pond, island, promenade, crown walk, zips
    cx, cy = P(300, 240)
    o.append(f'<circle cx="{cx}" cy="{cy}" r="{50 * S - 3}" fill="none" stroke="#E0A800" stroke-width="{6 * S}" opacity="0.25"/>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="{20 * S}" fill="#9AD4E6" stroke="#1C6E8C" stroke-width="2"/>')
    for a in (0, 90, 180, 270):
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        o.append(f'<line x1="{fmt(P(300 + 8 * ca, 240 + 8 * sa)[0])}" y1="{fmt(P(300 + 8 * ca, 240 + 8 * sa)[1])}" '
                 f'x2="{fmt(P(300 + 21 * ca, 240 + 21 * sa)[0])}" y2="{fmt(P(300 + 21 * ca, 240 + 21 * sa)[1])}" stroke="#8a6f55" stroke-width="{3 * S}"/>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="{8 * S}" fill="#F6E7B0" stroke="#333" stroke-width="2"/>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="{33.5 * S}" fill="none" stroke="#ffffff" stroke-width="3" stroke-dasharray="4 5"/>')
    for (a, b) in [((300 - 44, 240), (300 - 9, 240)), ((300 + 44, 240), (300 + 9, 240))]:
        o.append(f'<line x1="{fmt(P(*a)[0])}" y1="{fmt(P(*a)[1])}" x2="{fmt(P(*b)[0])}" y2="{fmt(P(*b)[1])}" stroke="#2B8A3E" stroke-width="2.5" stroke-dasharray="2 4"/>')
    for (x, y) in [(270, 262), (330, 220), (275, 214), (326, 266), (288, 272), (312, 208)]:
        tx, ty = P(x, y)
        o.append(f'<circle cx="{fmt(tx)}" cy="{fmt(ty)}" r="9" fill="#8CCB6E" stroke="#3a7a32" stroke-width="1.5"/>')
    # greenhouse carousels
    for x in (140, 160, 180):
        for y in (290, 310):
            gx, gy = P(x - 4, y + 1.5)
            o.append(f'<rect x="{fmt(gx)}" y="{fmt(gy)}" width="{8 * S}" height="{3 * S}" fill="#7BC47F" stroke="#2f6b35" stroke-width="1.5"/>')
    # ventworks inner: turbine hall
    tx, ty = P(440, 140)
    o.append(f'<rect x="{tx}" y="{ty}" width="{40 * S}" height="{35 * S}" fill="#F0C9A6" stroke="#9a5b2a" stroke-width="2" stroke-dasharray="6 3"/>')
    for x in (452, 468):
        o.append(f'<circle cx="{fmt(P(x, 122)[0])}" cy="{fmt(P(x, 122)[1])}" r="{6 * S}" fill="#F7DDC4" stroke="#9a5b2a" stroke-width="2"/>')
    # capsules
    for i in range(3):
        o.append(f'<circle cx="{fmt(P(536 + i * 7, 345)[0])}" cy="{fmt(P(536 + i * 7, 345)[1])}" r="7" fill="#FF8A5B" stroke="#333" stroke-width="1.5"/>')
    # dry dock receiver
    rx_, ry_ = P(DRY_RING[0], DRY_RING[1])
    o.append(f'<circle cx="{rx_}" cy="{ry_}" r="{DRY_RING[2] * S}" fill="none" stroke="#2F9E44" stroke-width="3"/>')
    o.append(f'<ellipse cx="{fmt(P(150, 86)[0])}" cy="{fmt(P(150, 86)[1])}" rx="{18 * S}" ry="{4 * S}" fill="#E8590C" opacity="0.65" stroke="#333"/>')
    # wet porches
    for x, y in WET_PORCHES:
        wx, wy = P(x, y)
        o.append(f'<circle cx="{fmt(wx)}" cy="{fmt(wy)}" r="7" fill="#22B8CF" stroke="#0b4f5c" stroke-width="2"/>')
    # curtains
    for a, b, n in CURTAINS:
        o.append(f'<line x1="{fmt(P(*a)[0])}" y1="{fmt(P(*a)[1])}" x2="{fmt(P(*b)[0])}" y2="{fmt(P(*b)[1])}" stroke="#ffffff" stroke-width="10" stroke-linecap="round"/>')
        o.append(f'<line x1="{fmt(P(*a)[0])}" y1="{fmt(P(*a)[1])}" x2="{fmt(P(*b)[0])}" y2="{fmt(P(*b)[1])}" stroke="#D6336C" stroke-width="3" stroke-dasharray="2 5" stroke-linecap="round"/>')
        mxp = P((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        o.append(halo_text(mxp[0] + (16 if a[0] == b[0] else 0), mxp[1] + (5 if a[0] == b[0] else -10), n, 13, fill="#A61E4D", anchor="start" if a[0] == b[0] else "middle"))
    # vents
    for i, (x, y) in enumerate(VENTS):
        vx_, vy_ = P(x, y)
        o.append(f'<circle cx="{fmt(vx_)}" cy="{fmt(vy_)}" r="10" fill="#ffffff" stroke="#D6336C" stroke-width="3"/>'
                 f'<path d="M{fmt(vx_)} {fmt(vy_ + 5)} V{fmt(vy_ - 6)} M{fmt(vx_ - 4)} {fmt(vy_ - 2)} L{fmt(vx_)} {fmt(vy_ - 7)} L{fmt(vx_ + 4)} {fmt(vy_ - 2)}" stroke="#D6336C" stroke-width="2" fill="none"/>')
    # seals
    for x, y in SEALS:
        sx_, sy_ = P(x, y)
        o.append(f'<rect x="{fmt(sx_ - 7)}" y="{fmt(sy_ - 7)}" width="14" height="14" fill="#343A40" stroke="#fff" stroke-width="1.5"/>'
                 f'<line x1="{fmt(sx_ - 4)}" y1="{fmt(sy_)}" x2="{fmt(sx_ + 4)}" y2="{fmt(sy_)}" stroke="#FFD43B" stroke-width="2.5"/>')
    # boss patrol
    o.append(f'<polyline points="{poly(BOSS_PATROL)}" fill="none" stroke="#C92A2A" stroke-width="3" stroke-dasharray="10 5" marker-mid="url(#arr)"/>')
    for x, y, n in BOSS_LAIRS:
        bx, by = P(x, y)
        o.append(f'<path d="M{fmt(bx)} {fmt(by - 16)} L{fmt(bx + 16)} {fmt(by)} L{fmt(bx)} {fmt(by + 16)} L{fmt(bx - 16)} {fmt(by)} Z" fill="#C92A2A" stroke="#fff" stroke-width="2"/>')
        o.append(text(bx, by + 5, n, 14, "bold", "#fff"))
    # enemies
    for k, (x, y, t) in ENEMIES.items():
        ex, ey = P(x, y)
        o.append(f'<path d="M{fmt(ex)} {fmt(ey - 9)} L{fmt(ex + 9)} {fmt(ey + 7)} L{fmt(ex - 9)} {fmt(ey + 7)} Z" fill="#495057" stroke="#fff" stroke-width="1.5"/>')
        o.append(halo_text(ex + 12, ey + 5, k, 12, fill="#343a40", anchor="start"))
    # spawns
    for k, (a, b, c, d, n, side) in SPAWNS.items():
        col = "#1971C2" if side == "north" else "#E8590C"
        sx_, sy_ = P(a, d)
        o.append(f'<rect x="{sx_}" y="{sy_}" width="{(c - a) * S}" height="{(d - b) * S}" fill="{col}" fill-opacity="0.22" stroke="{col}" stroke-width="3"/>')
        lx, ly = P((a + c) / 2, (b + d) / 2)
        o.append(halo_text(lx, ly + 6, k, 18, fill=col))
    # extracts
    for k, (x, y, n, kind, side) in EXTRACTS.items():
        ex, ey = P(x, y)
        o.append(f'<circle cx="{fmt(ex)}" cy="{fmt(ey)}" r="17" fill="#2F9E44" stroke="#fff" stroke-width="3"/>')
        o.append(text(ex, ey + 6, k, 15, "bold", "#fff"))
    # movers
    for k, (x, y, n) in MOVERS.items():
        mx_, my_ = P(x, y)
        o.append(f'<circle cx="{fmt(mx_)}" cy="{fmt(my_)}" r="15" fill="#D6336C" stroke="#fff" stroke-width="2.5"/>')
        o.append(text(mx_, my_ + 5, k, 12, "bold", "#fff"))
    # labels
    o.append(halo_text(*P(300, 280), "THE COMMONS", 22, fill="#7a5a00"))
    o.append(halo_text(*P(300, 272) , "hub dome, park, Glass Lift", 13, "normal", fill="#555"))
    o.append(halo_text(*P(160, 352) , "THE GREENHOUSE", 19, fill="#2b6a2f"))
    o.append(halo_text(*P(300, 437) , "THE ARCHIVE", 19, fill="#4a2f94"))
    o.append(halo_text(*P(300, 416) , "vault z 0", 12, "normal", fill="#4a2f94"))
    o.append(halo_text(*P(470, 400) , "THE BUBBLES", 19, fill="#b3402a"))
    o.append(halo_text(*P(543, 362) , "Capsule Bay", 13, "normal", fill="#b3402a"))
    o.append(halo_text(*P(460, 162) , "THE VENTWORKS", 19, fill="#9a4a12"))
    o.append(halo_text(*P(300, 113) , "THE WET DOCK", 18, fill="#5a4636"))
    o.append(halo_text(*P(160, 113) , "THE DRY DOCK", 18, fill="#5a4636"))
    o.append(halo_text(*P(536, 62) , "VENT FIELD", 16, fill="#7a4a2a"))
    o.append(halo_text(*P(40, 470) , "KELP FOREST", 16, fill="#2b6a2f"))
    o.append(halo_text(*P(470, 466) , "REEF CREST (rises to z 18)", 15, fill="#a4423a"))
    o.append(halo_text(*P(140, 30) , "SAND FLATS", 16, fill="#7a6a40"))
    o.append(halo_text(*P(392, 418) , "Reef Gallery", 13, "normal", fill="#1C6E8C"))
    o.append(halo_text(*P(230, 80) , "Hangar Link", 12, "normal", fill="#1C6E8C"))
    o.append(halo_text(*P(380, 80) , "Pipe Gallery", 12, "normal", fill="#1C6E8C"))
    o.append(halo_text(*P(222, 222), "W spoke", 12, "normal", fill="#1C6E8C"))
    o.append(halo_text(*P(380, 268), "E spoke", 12, "normal", fill="#1C6E8C"))
    o.append(halo_text(*P(292, 140), "S spoke", 12, "normal", fill="#1C6E8C", anchor="end"))
    o.append(halo_text(*P(308, 350), "N spoke", 12, "normal", fill="#1C6E8C", anchor="start"))
    for k, (x, y, t) in LOOT.items():
        if not t:
            continue
        lx, ly = P(x, y)
        wdt = 14 + 9 * len(t)
        o.append(f'<rect x="{fmt(lx - wdt / 2)}" y="{fmt(ly + 8)}" width="{wdt}" height="20" rx="10" fill="#FFF3BF" stroke="#E0A800" stroke-width="1.5"/>')
        o.append(text(lx, ly + 23, t, 13, "bold", "#7a5a00"))
    for k, (x, y, n, kind, side) in EXTRACTS.items():
        ex, ey = P(x, y)
        dxp = 22
        if k == "X1":
            ex, ey, dxp = ex + 0, ey + 44, -60
        o.append(halo_text(ex + dxp, ey - 10, f"{k} {n}", 14, fill="#1f6b2e", anchor="start"))
    # scale bar and north arrow (inside the map, bottom left is the sand flats)
    sbx, sby = P(450, 8)[0], P(450, 8)[1] - 34
    # legend column
    LX = 1740
    o.append(f'<rect x="{LX}" y="110" width="245" height="1344" fill="#ffffff" stroke="#ccc"/>')
    ly = 140
    o.append(text(LX + 14, ly, "LEGEND", 20, "bold", anchor="start"))
    ly += 30

    def leg(sym, label, sub=None):
        nonlocal ly
        o.append(sym(LX + 28, ly - 6))
        o.append(text(LX + 52, ly, label, 14, anchor="start"))
        if sub:
            ly += 17
            o.append(text(LX + 52, ly, sub, 12, fill="#666", anchor="start"))
        ly += 28

    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="12" fill="url(#glass)" stroke="#1C6E8C" stroke-width="2.5"/>', "Glass dome (dry)", "glass stops bullets")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 6}" width="28" height="12" fill="#CDEFF5" stroke="#1C6E8C" stroke-width="2"/>', "Glass tube (dry)", "on 4 m stilts: walk under")
    leg(lambda x, y: f'<rect x="{x - 13}" y="{y - 10}" width="26" height="20" fill="#E9E4D8" stroke="#3a3a3a" stroke-width="2"/>', "Opaque building (dry)")
    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="9" fill="#E8F7FA" stroke="#1C6E8C" stroke-width="2"/>', "Junction node", "stairs to the Undercroft")
    leg(lambda x, y: f'<line x1="{x - 14}" y1="{y}" x2="{x + 14}" y2="{y}" stroke="#5B3FA8" stroke-width="5" stroke-dasharray="6 4"/>', "Undercroft (below)", "floods on a 300 s cycle")
    leg(lambda x, y: f'<rect x="{x - 6}" y="{y - 6}" width="12" height="12" fill="#5B3FA8" transform="rotate(45 {x} {y})"/>', "Sea gate", "open only when flooded")
    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="7" fill="#22B8CF" stroke="#0b4f5c" stroke-width="2"/>', "Wet porch", "walk out of the sea")
    leg(lambda x, y: f'<rect x="{x - 7}" y="{y - 7}" width="14" height="14" fill="#343A40"/><line x1="{x - 4}" y1="{y}" x2="{x + 4}" y2="{y}" stroke="#FFD43B" stroke-width="2.5"/>', "Pressure door + seal", "40 s seal lever")
    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="13" fill="#D6336C" stroke="#fff" stroke-width="2"/><text x="{x}" y="{y + 4}" font-size="10" fill="#fff" text-anchor="middle" font-weight="bold">M</text>', "Mover / switch (M1-M12)")
    leg(lambda x, y: f'<line x1="{x - 14}" y1="{y}" x2="{x + 14}" y2="{y}" stroke="#D6336C" stroke-width="3" stroke-dasharray="2 4"/>', "Bubble curtain", "sight screen, 20 s on")
    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="9" fill="#fff" stroke="#D6336C" stroke-width="3"/>', "Vent lift", "up-current to z 20")
    leg(lambda x, y: f'<circle cx="{x}" cy="{y}" r="13" fill="#2F9E44" stroke="#fff" stroke-width="2"/><text x="{x}" y="{y + 4}" font-size="10" fill="#fff" text-anchor="middle" font-weight="bold">X</text>', "Extract (X1-X6)")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 9}" width="28" height="18" fill="#1971C2" fill-opacity="0.25" stroke="#1971C2" stroke-width="2.5"/>', "Spawn, north side", "S1-S3")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 9}" width="28" height="18" fill="#E8590C" fill-opacity="0.25" stroke="#E8590C" stroke-width="2.5"/>', "Spawn, south side", "S4-S6")
    leg(lambda x, y: f'<path d="M{x} {y - 10} L{x + 10} {y + 7} L{x - 10} {y + 7} Z" fill="#495057"/>', "Robot group (E1-E9)")
    leg(lambda x, y: f'<path d="M{x} {y - 12} L{x + 12} {y} L{x} {y + 12} L{x - 12} {y} Z" fill="#C92A2A"/>', "UNDERTOW lair A / B", "35 % a raid")
    leg(lambda x, y: f'<line x1="{x - 14}" y1="{y}" x2="{x + 14}" y2="{y}" stroke="#C92A2A" stroke-width="3" stroke-dasharray="8 4"/>', "Boss patrol", "about 7 min a loop")
    leg(lambda x, y: f'<rect x="{x - 16}" y="{y - 9}" width="32" height="18" rx="9" fill="#FFF3BF" stroke="#E0A800"/>', "Loot tier L1-L4")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 9}" width="28" height="18" fill="url(#kelp)"/>', "Kelp forest", "sight 15-25 m")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 9}" width="28" height="18" fill="url(#reef)"/>', "Coral reef / bommie")
    leg(lambda x, y: f'<rect x="{x - 14}" y="{y - 9}" width="28" height="18" fill="url(#vents)"/>', "Vent field")
    leg(lambda x, y: f'<line x1="{x - 14}" y1="{y}" x2="{x + 14}" y2="{y}" stroke="#2B8A3E" stroke-width="2.5" stroke-dasharray="2 4"/>', "Zipline (in the dome)")
    leg(lambda x, y: f'<line x1="{x - 14}" y1="{y}" x2="{x + 14}" y2="{y}" stroke="#bbb" stroke-width="3" stroke-dasharray="4 5"/>', "Crown Walk (dome top)", "outside ring, z 20")
    ly += 6
    o.append(text(LX + 14, ly, "Movers and switches", 15, "bold", anchor="start"))
    ly += 22
    for k, (x, y, n) in MOVERS.items():
        o.append(text(LX + 14, ly, f"{k}  {n}", 13, anchor="start"))
        ly += 18
    ly += 10
    o.append(text(LX + 14, ly, "Extracts", 15, "bold", anchor="start"))
    ly += 22
    for k, (x, y, n, kind, side) in EXTRACTS.items():
        o.append(text(LX + 14, ly, f"{k} {n}: {kind}, {side}", 13, anchor="start"))
        ly += 18
    # north arrow on the map (reef, top right)
    nx, ny = P(552, 452)
    o.append(f'<circle cx="{fmt(nx)}" cy="{fmt(ny)}" r="30" fill="#ffffff" stroke="#333" stroke-width="2"/>'
             f'<path d="M{fmt(nx)} {fmt(ny - 24)} L{fmt(nx + 11)} {fmt(ny + 10)} L{fmt(nx)} {fmt(ny + 3)} L{fmt(nx - 11)} {fmt(ny + 10)} Z" fill="#333"/>'
             f'<text x="{fmt(nx)}" y="{fmt(ny + 24)}" font-size="13" font-weight="bold" text-anchor="middle">N</text>')
    # big scale bar on the map too (sand flats, bottom right)
    bx0 = P(470, 0)[0]
    byy = P(0, 6)[1]
    for i in range(10):
        o.append(f'<rect x="{fmt(bx0 + i * 10 * S)}" y="{fmt(byy)}" width="{10 * S}" height="8" fill="{"#333" if i % 2 == 0 else "#fff"}" stroke="#333"/>')
    o.append(halo_text(bx0, byy - 6, "0", 12, "normal"))
    o.append(halo_text(bx0 + 100 * S, byy - 6, "100 m", 12, "normal"))
    # grid ticks
    for gx in range(0, W + 1, 100):
        X, Y = P(gx, 0)
        o.append(text(X, Y + 20, f"x {gx}", 12, fill="#777"))
    for gy in range(0, H + 1, 100):
        X, Y = P(0, gy)
        o.append(text(X - 6, Y + 4, f"{gy}", 12, fill="#777", anchor="end"))
    o.append(text(1000, 1490, "Proposal: every number is a starting value for build mode. Robot names are placeholders until "
                              "design/systems/ENEMIES.md is reconciled.", 14, fill="#666"))
    o.append("</svg>")
    return "\n".join(o)


# ----------------------------------------------------------------------------------------------- section.svg
def section_svg():
    WID, HEI = 2000, 880
    sx = 3.7  # px per metre along y
    sz = 9.5  # px per metre up (vertical exaggeration x 2.57)
    X0, Z0 = 90, 660  # screen of (y=0, z=0)

    def Q(y, z):
        return X0 + y * sx, Z0 - z * sz

    def rect(y0, z0, y1, z1, fill, stroke="#333", sw=2, extra=""):
        a = Q(y0, z1)
        return (f'<rect x="{fmt(a[0])}" y="{fmt(a[1])}" width="{fmt((y1 - y0) * sx)}" height="{fmt((z1 - z0) * sz)}" '
                f'fill="{fill}" stroke="{stroke}" stroke-width="{sw}" {extra}/>')

    def path_pts(pts):
        return " ".join(f"{fmt(Q(y, z)[0])},{fmt(Q(y, z)[1])}" for y, z in pts)

    o = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{WID}" height="{HEI}" viewBox="0 0 {WID} {HEI}" '
         f'font-family="Segoe UI, Arial, sans-serif">']
    o.append("""<defs>
<linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8FE3E0"/><stop offset="0.55" stop-color="#47B5C9"/><stop offset="1" stop-color="#2C86AE"/></linearGradient>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9ED3F7"/><stop offset="1" stop-color="#E6F6FF"/></linearGradient>
<linearGradient id="beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFBE0" stop-opacity="0.65"/><stop offset="1" stop-color="#FFFBE0" stop-opacity="0"/></linearGradient>
<pattern id="sand" width="16" height="16" patternUnits="userSpaceOnUse"><rect width="16" height="16" fill="#EBD8A8"/><circle cx="4" cy="5" r="1.4" fill="#C9B07A"/><circle cx="12" cy="12" r="1.2" fill="#C9B07A"/></pattern>
</defs>""")
    o.append(f'<rect width="{WID}" height="{HEI}" fill="#FBFAF6"/>')
    o.append(text(40, 44, "TIDEGLASS: north-south section along x = 300, seabed to surface (the North Bell projected from x 150)", 26, "bold", anchor="start"))
    o.append(text(40, 74, "South on the left, north on the right. Horizontal 3.7 px/m, vertical 9.5 px/m (heights drawn x 2.6). "
                          "z 0 = the sand on the shelf; sea surface z 40.", 16, fill="#444", anchor="start"))
    # sky and sea
    o.append(f'<rect x="{fmt(Q(0, 56)[0])}" y="{fmt(Q(0, 56)[1])}" width="{fmt(480 * sx)}" height="{fmt(16 * sz)}" fill="url(#sky)"/>')
    o.append(f'<rect x="{fmt(Q(0, 40)[0])}" y="{fmt(Q(0, 40)[1])}" width="{fmt(480 * sx)}" height="{fmt(52 * sz)}" fill="url(#sea)"/>')
    # sunbeams
    for yb in (40, 130, 210, 330, 420):
        a, b = Q(yb, 40), Q(yb + 25, -4)
        c = Q(yb + 45, -4)
        d = Q(yb + 12, 40)
        o.append(f'<polygon points="{fmt(a[0])},{fmt(a[1])} {fmt(d[0])},{fmt(d[1])} {fmt(c[0])},{fmt(c[1])} {fmt(b[0])},{fmt(b[1])}" fill="url(#beam)"/>')
    # waves
    wpts = " ".join(f"{fmt(Q(y, 40 + 0.5 * math.sin(y / 6))[0])},{fmt(Q(y, 40 + 0.5 * math.sin(y / 6))[1])}" for y in range(0, 481, 3))
    o.append(f'<polyline points="{wpts}" fill="none" stroke="#1C6E8C" stroke-width="3"/>')
    o.append(halo_text(Q(58, 41.3)[0], Q(58, 41.3)[1], "SEA SURFACE z 40", 15, fill="#0d4f6a", anchor="start"))
    # seabed profile (south to north): sand flats, sub channel (no: channel is at x 290-310 so on this cut),
    ground = [(0, -8), (103, -8), (106, 0), (170, 0), (230, 1), (300, 1), (360, 1.5),
              (390, 3), (392, 3), (430, 6), (445, 10), (460, 15), (470, 18), (480, 18)]
    gp = [(0, -14)] + ground + [(480, -14)]
    o.append(f'<polygon points="{path_pts(gp)}" fill="url(#sand)" stroke="#8a6f45" stroke-width="2.5"/>')
    # channel note: sub channel from y 0 to 67 at z -8 along the cut (x 300): draw as recess
    o.append(f'<line x1="{fmt(Q(0, 0)[0])}" y1="{fmt(Q(0, 0)[1])}" x2="{fmt(Q(106, 0)[0])}" y2="{fmt(Q(106, 0)[1])}" stroke="#8a6f45" stroke-width="2" stroke-dasharray="6 5"/>')
    o.append(halo_text(Q(34, -5)[0], Q(34, -5)[1], "the cut runs down the sub channel (z -8)", 13, fill="#0d4f6a"))
    o.append(halo_text(Q(34, -2.2)[0], Q(34, -2.2)[1], "sand flats either side: z 0 (dashed)", 12, "normal", fill="#0d4f6a"))
    # reef coral on crest
    for y, z, r, c in [(440, 8, 3, "#F29A8A"), (452, 12.5, 4, "#E9A2E0"), (466, 18.5, 3, "#FFD27A"), (474, 19, 2.6, "#F29A8A")]:
        cx, cy = Q(y, z)
        o.append(f'<ellipse cx="{fmt(cx)}" cy="{fmt(cy)}" rx="{r * sx}" ry="{r * sz * 0.5}" fill="{c}" stroke="#333" stroke-width="1.5"/>')
    o.append(halo_text(Q(452, 3)[0], Q(452, 3)[1], "REEF CREST (rises to z 18)", 14, fill="#a4423a"))
    # Wet Dock y 67-103, floor 4, roof 20, moon pool 79-91
    o.append(rect(67, 4, 103, 20, "#E9E4D8", sw=3))
    o.append(rect(67, -8, 103, 4, "#5FB0CF", stroke="none", sw=0, extra='opacity="0.7"'))
    o.append(rect(67, 3, 79, 4, "#9C8F7A"))
    o.append(rect(91, 3, 103, 4, "#9C8F7A"))
    o.append(rect(67, 9, 73, 9.4, "#666"))  # mezzanine
    # the Mule in the pool
    mule = [(76, 3.6), (79, 5.6), (91, 5.6), (95, 3.6), (93, 1), (78, 1)]
    o.append(f'<polygon points="{path_pts(mule)}" fill="#FFD24A" stroke="#222" stroke-width="2.5"/>')
    o.append(rect(83, 5.6, 87, 7.6, "#FFD24A", stroke="#222"))
    o.append(f'<line x1="{fmt(Q(70, 17)[0])}" y1="{fmt(Q(70, 17)[1])}" x2="{fmt(Q(100, 17)[0])}" y2="{fmt(Q(100, 17)[1])}" stroke="#E0A800" stroke-width="6"/>')
    o.append(halo_text(Q(85, 22.2)[0], Q(85, 22.2)[1], "WET DOCK (M2 the Mule, M3 crane)", 14, fill="#5a4636"))
    o.append(halo_text(Q(85, 10.5)[0], Q(85, 10.5)[1], "X2", 13, fill="#1f6b2e"))
    # S spoke tube y 103-190 at floor 4 on stilts
    o.append(rect(103, 4, 190, 8.5, "#CDEFF5", stroke="#1C6E8C", sw=2.5))
    for y in range(110, 190, 14):
        o.append(rect(y, 0.3, y + 1, 4, "#9C8F7A", sw=1))
    o.append(halo_text(Q(146, 10)[0], Q(146, 10)[1], "S spoke (glass tube on stilts)", 13, fill="#1C6E8C"))
    # S node with stair down to Undercroft y 178
    o.append(rect(171, 4, 185, 10, "#E8F7FA", stroke="#1C6E8C"))
    # Undercroft cross sections at y 178 and 302 (ring 5 m wide), floor -2, ceiling 2.5
    for yc in (178, 302):
        o.append(rect(yc - 2.5, -2, yc + 2.5, 2.5, "#CFC2EE", stroke="#5B3FA8", sw=2.5))
        o.append(rect(yc - 2.5, -2, yc + 2.5, 1.4, "#5FB0CF", stroke="none", sw=0, extra='opacity="0.6"'))
        o.append(f'<line x1="{fmt(Q(yc + 3, 4)[0])}" y1="{fmt(Q(yc + 3, 4)[1])}" x2="{fmt(Q(yc + 1, -1.5)[0])}" y2="{fmt(Q(yc + 1, -1.5)[1])}" stroke="#5B3FA8" stroke-width="3"/>')
    o.append(halo_text(Q(178, -4.6)[0], Q(178, -4.6)[1], "UNDERCROFT z -2 (floods)", 13, fill="#4a2f94"))
    o.append(halo_text(Q(302, -4.6)[0], Q(302, -4.6)[1], "UNDERCROFT", 13, fill="#4a2f94"))
    # Commons dome y 190-290, plinth 0-4, cap to 30
    o.append(rect(190, 0, 290, 4, "#D8D2C4", sw=2.5))
    cap = []
    R = (50 ** 2 + 26 ** 2) / (2 * 26)
    zc = 30 - R
    for i in range(0, 101):
        yy = 190 + i
        dy = yy - 240
        zz = zc + math.sqrt(max(R * R - dy * dy, 0))
        cap.append((yy, zz))
    o.append(f'<polygon points="{path_pts([(190, 4)] + cap + [(290, 4)])}" fill="#E6F7FA" fill-opacity="0.75" stroke="#1C6E8C" stroke-width="3.5"/>')
    # dome ribs
    for yy in range(200, 290, 12):
        dy = yy - 240
        zz = zc + math.sqrt(max(R * R - dy * dy, 0))
        o.append(f'<line x1="{fmt(Q(yy, 4)[0])}" y1="{fmt(Q(yy, 4)[1])}" x2="{fmt(Q(yy, zz)[0])}" y2="{fmt(Q(yy, zz)[1])}" stroke="#9fd6e2" stroke-width="1"/>')
    # promenade z 12 ring at both sides
    o.append(rect(190, 11.6, 197, 12, "#555"))
    o.append(rect(283, 11.6, 290, 12, "#555"))
    o.append(rect(190, 4, 197, 11.6, "#F3E6C9", stroke="#8a6f45", sw=1.5))
    o.append(rect(283, 4, 290, 11.6, "#F3E6C9", stroke="#8a6f45", sw=1.5))
    # crown walk z 20 at r 33.5
    for yy in (206.5, 273.5):
        o.append(rect(yy - 2, 20, yy + 2, 20.6, "#ffffff", stroke="#333", sw=1.5))
    o.append(halo_text(Q(206, 22)[0] - 10, Q(206, 22)[1], "Crown Walk z 20 (outside)", 12, fill="#333", anchor="end"))
    # park: pond, island, trees
    o.append(rect(220, 3.2, 260, 4, "#7EC4E0", stroke="none", sw=0))
    o.append(rect(232, 4, 248, 6, "#F6E7B0", stroke="#333"))
    for yy, h in ((205, 7), (214, 6), (268, 7.5), (277, 6)):
        cx, cy = Q(yy, 4 + h)
        o.append(f'<line x1="{fmt(cx)}" y1="{fmt(Q(yy, 4)[1])}" x2="{fmt(cx)}" y2="{fmt(cy)}" stroke="#7a5a3a" stroke-width="3"/>')
        o.append(f'<ellipse cx="{fmt(cx)}" cy="{fmt(cy)}" rx="{3 * sx}" ry="{2 * sz}" fill="#8CCB6E" stroke="#2f6b35" stroke-width="2"/>')
    # zips from promenade to island
    o.append(f'<line x1="{fmt(Q(197, 12)[0])}" y1="{fmt(Q(197, 12)[1])}" x2="{fmt(Q(232, 7)[0])}" y2="{fmt(Q(232, 7)[1])}" stroke="#2B8A3E" stroke-width="2.5" stroke-dasharray="3 4"/>')
    o.append(f'<line x1="{fmt(Q(283, 12)[0])}" y1="{fmt(Q(283, 12)[1])}" x2="{fmt(Q(248, 7)[0])}" y2="{fmt(Q(248, 7)[1])}" stroke="#2B8A3E" stroke-width="2.5" stroke-dasharray="3 4"/>')
    # Glass lift shaft: open cage 6-16, glass sleeve 16-30, sea tube 30-40, buoy 40-48, mast to 54
    o.append(rect(237.5, 6, 242.5, 16, "none", stroke="#D6336C", sw=2.5, extra='stroke-dasharray="4 3"'))
    o.append(rect(237.5, 16, 242.5, 30, "#D5F1F6", stroke="#1C6E8C", sw=2.5))
    o.append(rect(237.5, 30, 242.5, 40, "#D5F1F6", stroke="#1C6E8C", sw=2.5))
    o.append(rect(236.5, 9, 243.5, 12, "#FFD24A", stroke="#222", sw=2))  # the car (shown mid-climb)
    buoy = [(228, 40), (252, 40), (249, 44.5), (231, 44.5)]
    o.append(f'<polygon points="{path_pts(buoy)}" fill="#FF8A5B" stroke="#222" stroke-width="2.5"/>')
    o.append(rect(236, 44.5, 244, 47.5, "#ffffff", stroke="#222"))
    o.append(f'<line x1="{fmt(Q(240, 47.5)[0])}" y1="{fmt(Q(240, 47.5)[1])}" x2="{fmt(Q(240, 54)[0])}" y2="{fmt(Q(240, 54)[1])}" stroke="#222" stroke-width="3"/>')
    o.append(f'<circle cx="{fmt(Q(240, 54.3)[0])}" cy="{fmt(Q(240, 54.3)[1])}" r="7" fill="#2F9E44" stroke="#222" stroke-width="2"/>')
    o.append(halo_text(Q(254, 50)[0], Q(254, 50)[1], "BUOY STATION + beam receiver (scenery; X1 locks here)", 14, fill="#1f6b2e", anchor="start"))
    o.append(halo_text(Q(246, 14)[0], Q(246, 14)[1], "M1 open cage z 6-16: riders can be shot (8 s)", 13, fill="#A61E4D", anchor="start"))
    o.append(halo_text(Q(246, 24)[0], Q(246, 24)[1], "glass sleeve z 16-30: safe", 13, fill="#1C6E8C", anchor="start"))
    o.append(halo_text(Q(246, 35)[0], Q(246, 35)[1], "sea tube z 30-40", 13, fill="#1C6E8C", anchor="start"))
    o.append(halo_text(Q(240, 32.2)[0] - 6, Q(240, 32.2)[1], "", 13))
    o.append(halo_text(Q(222, 26.5)[0], Q(222, 26.5)[1], "THE COMMONS", 17, fill="#7a5a00"))
    o.append(halo_text(Q(222, 24)[0], Q(222, 24)[1], "floor z 4, apex z 30", 12, "normal", fill="#555"))
    # N spoke y 290-392 rising z 4 -> 6
    tube = [(290, 4), (392, 6), (392, 10.5), (290, 8.5)]
    o.append(f'<polygon points="{path_pts(tube)}" fill="#CDEFF5" stroke="#1C6E8C" stroke-width="2.5"/>')
    for y in range(300, 392, 14):
        zf = 4 + (y - 290) / 102 * 2
        gz = 1 if y < 360 else 1.5 + (y - 360) / 30 * 1.5
        o.append(rect(y, gz, y + 1, zf, "#9C8F7A", sw=1))
    o.append(rect(295, 4, 309, 10, "#E8F7FA", stroke="#1C6E8C"))
    o.append(halo_text(Q(345, 12.5)[0], Q(345, 12.5)[1], "N spoke", 13, fill="#1C6E8C"))
    # Archive y 392-428 floor 6, roof 16, vault 398-422 floor 0 (dug)
    o.append(rect(392, 6, 428, 16, "#E6E1F2", sw=3))
    o.append(rect(398, 0, 422, 6, "#D2C9EC", stroke="#6a55b5", sw=2.5))
    o.append(rect(398, 0.0, 400, 5, "#343A40", sw=1))
    o.append(halo_text(Q(410, 18)[0], Q(410, 18)[1], "THE ARCHIVE z 6", 15, fill="#4a2f94"))
    o.append(halo_text(Q(410, 2.6)[0], Q(410, 2.6)[1], "vault z 0 (M6)", 12, fill="#4a2f94"))
    # North Bell projected at y 462, on the crest z 18: bell 18-22, snorkel tube to surface
    o.append(f'<path d="M{fmt(Q(458, 18)[0])} {fmt(Q(458, 18)[1])} L{fmt(Q(458.5, 22)[0])} {fmt(Q(458.5, 22)[1])} Q{fmt(Q(462, 24.5)[0])} {fmt(Q(462, 24.5)[1])} {fmt(Q(465.5, 22)[0])} {fmt(Q(465.5, 22)[1])} L{fmt(Q(466, 18)[0])} {fmt(Q(466, 18)[1])} Z" fill="#FFD24A" stroke="#222" stroke-width="2.5"/>')
    o.append(rect(461, 23.5, 463, 42, "#ffffff", stroke="#222", sw=2))
    o.append(f'<circle cx="{fmt(Q(462, 43)[0])}" cy="{fmt(Q(462, 43)[1])}" r="7" fill="#2F9E44" stroke="#222" stroke-width="2"/>')
    o.append(halo_text(Q(456, 31)[0], Q(456, 31)[1], "X5 NORTH BELL", 13, fill="#1f6b2e", anchor="end"))
    o.append(halo_text(Q(456, 29.2)[0], Q(456, 29.2)[1], "dry snorkel tube: the beam goes down it", 11, "normal", fill="#1f6b2e", anchor="end"))
    # South Bell projected at y 22 on sand flats (from x 430)
    o.append(f'<path d="M{fmt(Q(18, 0)[0])} {fmt(Q(18, 0)[1])} L{fmt(Q(18.5, 4)[0])} {fmt(Q(18.5, 4)[1])} Q{fmt(Q(22, 6.5)[0])} {fmt(Q(22, 6.5)[1])} {fmt(Q(25.5, 4)[0])} {fmt(Q(25.5, 4)[1])} L{fmt(Q(26, 0)[0])} {fmt(Q(26, 0)[1])} Z" fill="#FFD24A" stroke="#222" stroke-width="2.5"/>')
    o.append(rect(21, 5.5, 23, 42, "#ffffff", stroke="#222", sw=2))
    o.append(f'<circle cx="{fmt(Q(22, 43)[0])}" cy="{fmt(Q(22, 43)[1])}" r="7" fill="#2F9E44" stroke="#222" stroke-width="2"/>')
    o.append(halo_text(Q(28, 12)[0], Q(28, 12)[1], "X6 SOUTH BELL (from x 430)", 13, fill="#1f6b2e", anchor="start"))
    # a frame for scale on the sand flats and a pod sinking
    fx, fy = Q(45, 0)
    o.append(f'<rect x="{fmt(fx - 2)}" y="{fmt(fy - 1.7 * sz)}" width="5" height="{fmt(1.7 * sz)}" fill="#1971C2"/>')
    o.append(halo_text(fx + 8, fy - 4, "frame 1.7 m", 11, "normal", anchor="start"))
    px_, py_ = Q(118, 33)
    o.append(f'<path d="M{fmt(px_ - 6)} {fmt(py_ - 14)} h12 v16 l-6 9 l-6 -9 z" fill="#ADB5BD" stroke="#222" stroke-width="2"/>')
    for k in range(5):
        o.append(f'<circle cx="{fmt(px_ + (k % 2) * 6 - 3)}" cy="{fmt(py_ - 22 - k * 16)}" r="{3 + k}" fill="none" stroke="#fff" stroke-width="2"/>')
    o.append(halo_text(px_ + 12, py_ + 4, "drop pod sinks, about 4 s", 12, "normal", anchor="start"))
    # heights axis
    for z in range(-12, 57, 4):
        X, Y = Q(0, z)
        o.append(f'<line x1="{fmt(X - 6)}" y1="{fmt(Y)}" x2="{fmt(X)}" y2="{fmt(Y)}" stroke="#555"/>')
        o.append(text(X - 10, Y + 4, f"z {z}", 12, fill="#555", anchor="end"))
    for y in range(0, 481, 40):
        X, Y = Q(y, -14)
        o.append(text(X, Y + 20, f"y {y}", 12, fill="#555"))
    o.append(text(Q(0, -14)[0], Q(0, -14)[1] + 44, "SOUTH (sand flats)", 15, "bold", anchor="start"))
    o.append(text(Q(480, -14)[0], Q(480, -14)[1] + 44, "NORTH (reef crest)", 15, "bold", anchor="end"))
    o.append(text(1000, 865, "Ceiling clip outside: z 30. Underwater: no jetpack, jumps reach 2.5 m, fog fades the view from 20 m to 75 m.",
                  15, fill="#555"))
    o.append("</svg>")
    return "\n".join(o)


if __name__ == "__main__":
    with open(os.path.join(OUT, "plan.svg"), "w", encoding="utf-8") as f:
        f.write(plan_svg())
    with open(os.path.join(OUT, "section.svg"), "w", encoding="utf-8") as f:
        f.write(section_svg())
    print("| Route | Length (m) | Of it dry (m) | Sprint time |  |")
    print("|---|---|---|---|---|")
    for name, d, dry, t, note in route_rows():
        print(f"| {name} | {d:.0f} | {dry:.0f} | {t:.0f} s | {note} |")
