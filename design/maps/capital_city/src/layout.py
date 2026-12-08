"""CHARTER CROSS, the capital city centre (map id `charter_cross`): the layout, the single source of truth for the
plan, the section and the tables in MAP.md.

Design frame: metres, x east, y north, z up, origin at the map's south-west corner (as every map in design/maps/).
Bevy = (x, z, -y). z 0 is the street level of the city grid.

v0.2 (DIRECTION_LOG 59): the map grew from 720 x 600 m to 900 x 750 m. The core of v0.1 (Assembly Square and the
blocks round it) is unchanged in shape; it moved 120 m east (CORE_DX). New districts round it: Cooper Yards (a
residential quarter, west), the Saltmarket (a second market, north), the bus garage and Kiln Court (north), the
Coldline (a cold-chain hub, east), and a longer river front (the Wend Boatyard, Chandlers Row, the Coldline Quay).
The empty driverless buses (M8) are part of the build now (BUSES).

Everything here is a proposal (MAP.md, "Status").
"""

W_M, H_M = 900.0, 750.0  # bounds, metres
CEILING_Z = 40.0         # player clip: nothing above it is reachable, so tower tops never matter for play
CORE_DX = 120.0          # how far the v0.1 core moved east (make_plan.py draws its decorations with it)

# ---------------------------------------------------------------------------------------------- out of bounds
RIVER = (0, 0, 900, 22)          # the Wend, water z -6, behind a quay wall (kill volume: deep water shorts a frame)
CUT = (0, 722, 900, 750)         # the Cut: a sunken expressway 8 m below the street, behind barriers
WEST_CLIP = (0, 0, 10, 750)      # hoardings of the unfinished district beyond
EAST_CLIP = (880, 0, 900, 750)   # the Ring Road viaduct's wall

# ---------------------------------------------------------------------------------------------- streets (z 0)
# (name, (x0, y0, x1, y1), kind). kind: road, avenue (wide), lane, promenade (z -2), alley (gated: through only
# in a curfew), plaza, market (a pedestrian market street with stalls), garden.
STREETS = [
    ("Embankment", (10, 22, 880, 40), "promenade"),
    ("Embankment Road", (10, 40, 880, 56), "road"),
    ("Mercer Street", (10, 150, 880, 164), "road"),
    ("Charter Boulevard", (10, 286, 880, 326), "avenue"),
    ("Halden Street", (10, 448, 880, 462), "road"),
    ("Kiln Street", (10, 554, 880, 572), "road"),
    ("Tallow Mews (west)", (10, 634, 228, 642), "lane"),
    ("Tallow Mews (east)", (495, 634, 680, 642), "lane"),
    ("Cut Road", (10, 704, 880, 722), "road"),
    ("Cooper Street", (118, 56, 132, 704), "road"),
    ("Cooper Lane", (60, 164, 66, 554), "lane"),
    ("West Row", (216, 56, 228, 704), "road"),
    ("Assembly Avenue", (465, 56, 495, 150), "avenue"),
    ("Assembly Walk", (465, 572, 495, 704), "lane"),
    ("Exchange Lane W", (398, 164, 410, 286), "lane"),
    ("Exchange Lane E", (550, 164, 562, 286), "lane"),
    ("Hall Lane W", (398, 326, 410, 448), "lane"),
    ("Hall Lane E", (550, 326, 562, 448), "lane"),
    ("Rail Street", (680, 56, 698, 704), "road"),
    ("Ring Lane", (804, 56, 820, 704), "lane"),
    ("The Saltmarket", (228, 628, 465, 648), "market"),
    ("Assembly Square", (410, 240, 550, 376), "plaza"),
    ("Assembly Gardens", (410, 462, 550, 554), "garden"),
    ("Brand Plaza", (708, 250, 798, 284), "plaza"),
    ("Market Lane", (306, 164, 312, 286), "alley"),
    ("Lamp Alley", (270, 326, 276, 448), "alley"),
    ("Tanner Alley", (384, 56, 390, 150), "alley"),
    ("Salt Alley", (346, 572, 352, 628), "alley"),
]

# ---------------------------------------------------------------------------------------------- buildings
# id: (name, (x0, y0, x1, y1), height m, kind, tier, floors (z of each walkable floor, or (z, share fitted)), note)
# kinds:
#   enter  an enterable building, several floors (the eight deep buildings, plus the Market Hall and Salt Hall)
#   civic  an enterable building in the hot zone
#   shops  street-level shophouses or tenements: some ground-floor units open, some shuttered (SHOP_FRONTS)
#   open   an open structure you walk through (car park decks, the Fit-Out's frame, sheds, the bus garage)
#   shell  sealed: a facade and a roof, no interior
#   tower  a sealed podium with a skyscraper on it (TOWERS); its lobby glass shows a dressed lobby you cannot enter
#   yard   open ground with a fence (site yards, lorry yards)
_WREN = [(0, 0.5), (3.5, 0.35), (7, 0.35), (10.5, 0.35), (14, 0.35), (17.5, 0.35), 21]
BUILDINGS = {
    # --- the hot zone: Assembly Square and its two civic buildings
    "exchange": ("The Exchange", (412, 166, 548, 238), 22, "civic", "L3", [0, (8, 0.3), 22],
                 "the city's beam hall: receiver gates (X1), a glass barrel vault, galleries, a roof catwalk; the metro below"),
    "hall": ("Assembly Hall", (412, 382, 548, 446), 14, "civic", "L3", [0, (6, 0.3), 14],
             "the Charter's chamber under a dome (to z 30); wings with roof terraces (the Skyway); the Treasury below"),
    # --- the core, west
    "watch": ("Watch House", (134, 186, 190, 274), 13.5, "enter", "L3-L4", [(-4, 0.4), 0, 4.5, 9, 13.5],
              "the Civic Watch post: front desk, cells, the armoury, a garage, roof mast; basement to the Watch tunnel"),
    "watchyard": ("Watch House yard", (190, 186, 212, 274), 3, "open", "L2", [0], "patrol cars, a gate, kerb turrets"),
    "carpark": ("West Row Car Park", (134, 334, 210, 442), 14, "open", "L1", [0, 3.5, 7, 10.5, 14],
                "open decks on ramps; stalled autonomous cars; the roof is a low perch over West Row"),
    "fitframe": ("Fit-Out frame", (156, 476, 214, 540), 24, "open", "L2", [0, 4, 8, 12, 16, 20, 24],
                 "a half-built tower: bare floors, scaffold stairs, a tower crane (no facade)"),
    "fityard": ("Fit-Out yard", (134, 466, 310, 550), 0, "yard", "L2", [0], "site cabins, rebar, formwork, a hoist"),
    "wick": ("Wick House", (318, 468, 396, 548), 12, "tower", "L1", [0], "sealed; a 70 m tower"),
    "rowshops": ("Row Shops", (230, 330, 270, 446), 9, "shops", "L1-L2", [0, 4.5], "shophouses on West Row and Lamp Alley"),
    "lattice": ("Lattice Tower", (280, 334, 396, 444), 18, "enter", "L3", [0, (6, 0.5), (10, 0.5), (14, 0.5), 18],
                "the office tower: lobby atrium, fitted floors 2-4 of the podium, podium roof; the tower above is sealed"),
    "marketw": ("Mercer Market (west)", (230, 166, 304, 284), 9, "shops", "L2", [0, 4.5], "shophouses, stalls, awnings"),
    "markets": ("Mercer Market (south row)", (314, 166, 396, 198), 8, "shops", "L2", [0, 4.5], "shophouses on Mercer Street"),
    "markethall": ("Market Hall", (316, 202, 394, 250), 9, "enter", "L2", [0, 9],
                   "a covered food market: stalls, a cold store; its roof takes Z4"),
    "marketn": ("Mercer Market (boulevard row)", (314, 252, 396, 284), 8, "shops", "L2", [0, 4.5],
                "shophouses on the boulevard"),
    "wrenw": ("Wren Court (west wing)", (240, 62, 270, 146), 21, "enter", "L2", _WREN,
              "deck-access flats round a courtyard open to the river; shops on the ground floor"),
    "wrenn": ("Wren Court (north bar)", (270, 116, 352, 146), 21, "enter", "L2", _WREN, ""),
    "wrene": ("Wren Court (east wing)", (352, 62, 382, 146), 21, "enter", "L2", _WREN, ""),
    "quayshops": ("Quay Shops", (392, 62, 462, 146), 8, "shops", "L1-L2", [0, 4], "a chandler, a bike shop, a café"),
    # --- the core, south and east
    "registry": ("Charter Registry", (500, 62, 590, 146), 28, "shell", "-", [0],
                 "sealed; a colonnade of stone piers along its fronts (cover)"),
    "larch": ("Larch House", (598, 62, 676, 146), 12, "tower", "-", [0], "sealed; a 95 m tower"),
    "quaytower": ("Quay Tower", (706, 62, 800, 146), 10, "tower", "-", [0], "sealed; a 120 m tower"),
    "arcade": ("Glasshouse Arcade", (566, 168, 676, 282), 15, "enter", "L2-L3", [(-7, 0.15), 0, 5.5, (11, 0.4), 15],
               "a covered mall: two shop levels, the food court in the glass roof, a lower level to the metro"),
    "brand": ("Brand Tower", (708, 168, 798, 250), 16, "tower", "-", [0], "sealed; the city's tallest, 300 m"),
    "larkspur": ("Larkspur Hotel", (566, 334, 676, 444), 15, "enter", "L3", [0, (5, 0.5), (10, 0.7), 15],
                 "lobby, mezzanine bar, ballroom floor, the pool terrace with the Skyport pad (X2); guest tower sealed"),
    "coal": ("Coal Tower", (708, 336, 798, 444), 15, "tower", "-", [0], "sealed; a 180 m orange-glass tower"),
    "haldenrow": ("Halden Row", (566, 468, 676, 548), 10, "tower", "L1", [0], "sealed; towers of 110 and 85 m"),
    "depot": ("Overline Depot", (706, 468, 802, 548), 10, "open", "L2", [0], "the train shed, a stabled car, the yard"),
    # --- new in v0.2: the river front, west
    "outfallpump": ("Outfall pump house", (14, 60, 54, 100), 6, "shell", "L1", [0], "sealed; the storm drain's pumps"),
    "boatyard": ("Wend Boatyard", (60, 60, 114, 146), 10, "open", "L1-L2", [0, (6, 0.4)],
                 "boat sheds with a gallery, a slipway to the river, hulls on cradles, a travel hoist"),
    "chandlers": ("Chandlers Row", (136, 62, 212, 146), 9, "shops", "L1-L2", [0, 4.5],
                  "ship chandlers, net lofts and a ferry office on Embankment Road and Cooper Street"),
    # --- new: Cooper Yards, the residential quarter (west)
    "cooper1": ("Cooper Yards (Mercer block, west)", (14, 168, 58, 282), 16, "shops", "L1-L2", [0, 4.5],
                "tenements: ground-floor shops and stair halls; the flats above are boarded ('not yet let')"),
    "cooper2": ("Cooper Yards (Mercer block, east)", (68, 168, 114, 282), 16, "shops", "L1-L2", [0, 4.5],
                "tenements over a launderette, a noodle bar, a corner shop"),
    "cooper3": ("Cooper Yards (Halden block, west)", (14, 330, 58, 444), 16, "shops", "L1-L2", [0, 4.5],
                "tenements; washing lines across Cooper Lane"),
    "cooper4": ("Cooper Yards (Halden block, east)", (68, 330, 114, 444), 16, "shops", "L1-L2", [0, 4.5],
                "tenements; a pocket park in the court"),
    "baths": ("Cooper Baths", (14, 466, 58, 550), 12, "shell", "L1", [0], "sealed; the old public baths"),
    "cooper6": ("Cooper Yards (Kiln block)", (68, 466, 114, 550), 16, "shops", "L1-L2", [0, 4.5],
                "tenements over a pharmacy and a repair shop"),
    # --- new: the north band (Kiln Street to Cut Road)
    "kilnterr": ("Kiln Terraces", (14, 576, 114, 630), 16, "shops", "L1-L2", [0, 4.5], "tenements on Kiln Street"),
    "tallowpod": ("Tallow House", (14, 646, 114, 700), 12, "tower", "-", [0], "sealed; an 85 m tower"),
    "kilnworks": ("Kiln Works", (136, 576, 212, 630), 8, "open", "L2", [0],
                  "workshops round a yard: kilns, a gantry crane, stacked pallets of tiles"),
    "mewsshops": ("Mews workshops", (136, 646, 212, 700), 8, "shops", "L1", [0, 4], "lock-up garages and workshops"),
    "saltS1": ("Saltmarket (south row, west)", (232, 576, 342, 624), 9, "shops", "L2", [0, 4.5],
               "shophouses between Kiln Street and the Saltmarket"),
    "saltS2": ("Saltmarket (south row, east)", (356, 576, 461, 624), 9, "shops", "L2", [0, 4.5], ""),
    "salthall": ("Salt Hall", (232, 652, 342, 700), 9, "enter", "L2", [0, 9],
                 "the covered fish-and-spice hall at the Saltmarket's west end: cold counters, ice stores"),
    "saltN": ("Saltmarket (north row)", (356, 652, 461, 700), 9, "shops", "L2", [0, 4.5], ""),
    "garage": ("Charter Transit bus garage", (500, 576, 676, 630), 9, "open", "L1-L2", [0, (5, 0.2)],
               "bus bays, a wash line, the dispatch office on a mezzanine; Route 3's garage stop"),
    "kilncourt": ("Kiln Court", (500, 646, 600, 700), 18, "shops", "L1-L2", [0, 4.5], "tenements on Tallow Mews"),
    "signal": ("Signal House", (606, 646, 676, 700), 14, "shell", "-", [0], "sealed; the Overline's control centre"),
    "ringside": ("Ringside", (706, 576, 800, 700), 14, "tower", "-", [0], "sealed; a 140 m tower"),
    # --- new: the Coldline (east strip)
    "coldquay": ("Coldline Quay", (824, 60, 876, 146), 10, "open", "L2", [0, (5, 0.3)],
                 "a cold store and a barge dock on the river"),
    "coldhub": ("Coldline hub", (824, 168, 876, 282), 10, "open", "L2", [0, (5, 0.3)],
                "the parcel-sorting hall: conveyors, loading docks on Ring Lane, parcel lockers"),
    "ringgarage": ("Ring Road garage", (824, 330, 876, 444), 12, "shell", "-", [0], "sealed"),
    "ringexch": ("Ring Exchange", (824, 466, 876, 550), 16, "shell", "-", [0], "sealed; a telephone exchange"),
    "lorryyard": ("Coldline lorry yard", (824, 576, 876, 700), 0, "yard", "L1", [0], "stalled autonomous lorries"),
}

# Skyscrapers (sealed shells above their podiums): (name, footprint, height). They block sight and frame the skyline.
TOWERS = {
    "brand": ("Brand Tower", (724, 184, 784, 240), 300),
    "coal": ("Coal Tower", (724, 356, 784, 426), 180),
    "lattice": ("Lattice Tower", (298, 352, 376, 428), 190),
    "larkspur": ("Larkspur Hotel tower", (584, 372, 652, 434), 160),
    "quaytower": ("Quay Tower", (720, 74, 786, 134), 120),
    "haldenA": ("Halden Row A", (572, 474, 620, 540), 110),
    "haldenB": ("Halden Row B", (628, 480, 672, 540), 85),
    "larch": ("Larch House", (610, 76, 664, 136), 95),
    "wick": ("Wick House", (326, 476, 388, 540), 70),
    "tallow": ("Tallow House", (24, 652, 104, 694), 85),
    "ringside": ("Ringside", (720, 590, 790, 690), 140),
}
# Far shells beyond the bounds (skyline only, no collision): (x, y, w, d, h)
SKYLINE_RING = [
    (-60, 120, 40, 40, 90), (-70, 300, 50, 40, 140), (-50, 470, 40, 50, 75), (-60, 640, 50, 40, 110),
    (120, 790, 50, 40, 160), (360, 800, 60, 50, 110), (590, 780, 40, 40, 200), (790, 800, 50, 50, 130),
    (950, 600, 40, 60, 150), (960, 380, 50, 50, 240), (950, 160, 40, 40, 100), (640, -70, 50, 40, 70),
    (320, -80, 60, 40, 55),
]

# The Assembly Hall's dome and the Charter Stone (the square's monument)
DOME = dict(c=(480, 414), r=26, z=30)
STONE = dict(c=(480, 306), plinth_r=7, plinth_z=3.5, z=14)
EXCHANGE_CANOPY = (420, 238, 540, 248, 6.5)  # x0, y0, x1, y1, z

# ---------------------------------------------------------------------------------------------- underground
CONCOURSE = (416, 214, 544, 346, -7)          # Charter Square station's ticket hall (x0, y0, x1, y1, floor z)
PLATFORM = (410, 262, 550, 276, -13)          # island platform; tracks either side (y 254-262, 276-284)
TRACKS = (0, 254, 900, 284, -13)              # the tunnel runs off the map both ways (platform screen doors)
MARKET_PASSAGE = (368, 190, 416, 202, -7)     # to the stair E4 in Mercer Market
ARCADE_UNDERPASS = (544, 226, 566, 244, -7)   # to the Arcade's lower level
ARCADE_LOWER = (566, 214, 620, 256, -7)
WATCH_TUNNEL = [(410, 250, -13), (320, 250, -13), (230, 248, -9), (190, 236, -4)]  # service walkway to the Watch House
TREASURY = (452, 396, 508, 432, -6)           # the vault under the chamber
TREASURY_DOCK = [(556, 404, 0), (540, 404, -3), (508, 414, -6)]  # a ramp from Hall Lane E: open only in a curfew
METRO_ENTRANCES = {  # id: (x, y, note)
    "E1": (418, 368, "Square NW: stairs (gated in a curfew)"),
    "E2": (542, 368, "Square NE: stairs (gated in a curfew)"),
    "E3": (480, 222, "in the Exchange: escalators"),
    "E4": (372, 196, "Mercer Market: stairs"),
    "E5": (590, 235, "the Arcade's lower level, by the underpass"),
}

# ---------------------------------------------------------------------------------------------- the Overline
OVERLINE_X = 689.0
OVERLINE_Z = 12.0
STATIONS = {"halden": ("Halden Station", (682, 452, 696, 500)), "mercer": ("Mercer Station", (682, 138, 696, 186))}
OVERLINE = dict(a=(689, 478, 12), b=(689, 162, 12), speed=14.0, ease_s=3.0, dwell_s=22.0, trains=2)

# ---------------------------------------------------------------------------------------------- the Skyway
# Glass sky bridges (fire doors shut in a curfew): id: (from (x, y, z), to (x, y, z), note)
SKYWAY = {
    "SB1": ((396, 420, 14), (412, 420, 14), "Lattice floor 4 to the Hall's west roof terrace, over Hall Lane W"),
    "SB2": ((548, 420, 14), (566, 420, 15), "the Hall's east roof terrace to the Larkspur pool terrace"),
    "SB3": ((676, 440, 15), (686, 456, 12), "the Larkspur terrace to Halden Station, over Halden Street"),
    "SB4": ((620, 334, 15), (620, 282, 15), "the Boulevard Bridge: the Larkspur terrace to the Arcade roof"),
    "SB5": ((676, 176, 11), (683, 176, 12), "the Arcade food court to Mercer Station, over Rail Street"),
}
GONDOLA = dict(at=(399, 362), z=(0, 18), speed=0.6, wait_s=12.0, seats=3)   # the window-cleaning cradle on Lattice
LIFTS = {"lattice": ((356, 400), (0, 14), 2.0), "larkspur": ((640, 352), (0, 15), 2.0)}
SKYPORT = (590, 352, 15)

# ---------------------------------------------------------------------------------------------- the buses (M8)
# CAIRN's empty driverless buses: moving cover, built now (DIRECTION_LOG 59). Each runs a closed loop on a fixed
# path (a spline through these corners, 12 m corner radius) at a pure function of the match tick: it never waits for
# a player, it pushes and never hurts. id: (name, corners [(x, y)], stops [(x, y, name)], note)
BUSES = {
    "bus1": ("Route 1, the west loop", [(125, 319), (404, 319), (404, 455), (125, 455)],
             [(320, 319, "Lattice stop"), (125, 390, "Cooper stop")],
             "the boulevard's north lanes east to the square's corner, Hall Lane W, Halden Street, Cooper Street"),
    "bus2": ("Route 2, the east loop", [(808, 291), (556, 291), (556, 157), (808, 157)],
             [(620, 291, "Arcade stop"), (808, 225, "Coldline stop")],
             "the boulevard's south lanes west to the square's corner, Exchange Lane E, Mercer Street, Ring Lane"),
    "bus3": ("Route 3, the north loop", [(222, 568), (684, 568), (684, 709), (222, 709)],
             [(349, 568, "Saltmarket stop"), (588, 568, "Garage stop")],
             "Kiln Street east, Rail Street north under the viaduct, Cut Road west, West Row south"),
}
BUS = dict(speed=6.0, accel=1.5, stop_s=15.0, length_m=12.0, width_m=2.6, height_m=3.2, cover_z=1.2,
           corner_r=12.0, push_mps=3.0, seats=10)

# ---------------------------------------------------------------------------------------------- shop fronts
# (block id, the street it faces, (x0, y0, x1, y1) strip, axis 'x' or 'y'). Units are about 9 m wide.
SHOP_FRONTS = [
    # the core
    ("rowshops", "West Row", (230, 330, 234, 446), "y"),
    ("rowshops", "Lamp Alley", (266, 330, 270, 446), "y"),
    ("marketw", "Mercer Street", (230, 166, 304, 170), "x"),
    ("marketw", "Charter Boulevard", (230, 280, 304, 284), "x"),
    ("marketw", "West Row", (230, 170, 234, 280), "y"),
    ("marketw", "Market Lane", (300, 170, 304, 280), "y"),
    ("markets", "Mercer Street", (314, 166, 396, 170), "x"),
    ("marketn", "Charter Boulevard", (314, 280, 396, 284), "x"),
    ("quayshops", "Embankment Road", (392, 62, 462, 66), "x"),
    ("quayshops", "Mercer Street", (392, 142, 462, 146), "x"),
    ("wrenw", "West Row", (240, 62, 244, 146), "y"),
    ("wrenn", "Mercer Street", (270, 142, 352, 146), "x"),
    ("arcade", "Charter Boulevard", (566, 278, 676, 282), "x"),
    ("arcade", "Mercer Street", (566, 168, 676, 172), "x"),
    ("lattice", "Charter Boulevard", (280, 334, 330, 338), "x"),
    ("larkspur", "Charter Boulevard", (640, 334, 676, 338), "x"),
    # the new districts
    ("chandlers", "Embankment Road", (136, 62, 212, 66), "x"),
    ("chandlers", "Cooper Street", (136, 66, 140, 146), "y"),
    ("cooper1", "Cooper Lane", (54, 168, 58, 282), "y"),
    ("cooper2", "Cooper Street", (110, 168, 114, 282), "y"),
    ("cooper2", "Charter Boulevard", (68, 278, 110, 282), "x"),
    ("cooper3", "Charter Boulevard", (14, 330, 58, 334), "x"),
    ("cooper4", "Cooper Lane", (68, 334, 72, 444), "y"),
    ("cooper6", "Kiln Street", (68, 546, 114, 550), "x"),
    ("kilnterr", "Kiln Street", (14, 576, 114, 580), "x"),
    ("mewsshops", "Tallow Mews", (136, 646, 212, 650), "x"),
    ("saltS1", "The Saltmarket", (232, 620, 342, 624), "x"),
    ("saltS1", "Kiln Street", (232, 576, 342, 580), "x"),
    ("saltS2", "The Saltmarket", (356, 620, 461, 624), "x"),
    ("saltS2", "Assembly Walk", (457, 580, 461, 620), "y"),
    ("saltN", "The Saltmarket", (356, 652, 461, 656), "x"),
    ("kilncourt", "Tallow Mews", (500, 646, 600, 650), "x"),
]
# The state pattern repeats along each front: O open (walk in, loot), S shuttered for good (a facade),
# C open, but its shutter drops in a curfew. About 40 % open, 35 % curfew shutters, 25 % shut.
SHOP_PATTERN = "OSCOOCSCOSOC"

# ---------------------------------------------------------------------------------------------- places (nodes)
# id: (name, x, y, z): points for routes, travel times, labels and sightlines.
NODES = {
    # the hot zone
    "square": ("Assembly Square", 480, 306, 0), "exch": ("The Exchange", 480, 202, 0),
    "exchroof": ("Exchange roof catwalk", 420, 200, 22), "conc": ("Metro concourse", 480, 280, -7),
    "plat": ("Metro platform", 480, 269, -13), "hall": ("Assembly Hall", 480, 414, 0),
    "hallroofW": ("Hall roof (west)", 416, 420, 14), "hallroofE": ("Hall roof (east)", 544, 420, 14),
    "treasury": ("Treasury vault", 480, 414, -6), "gardens": ("Assembly Gardens", 480, 508, 0),
    # the core, west
    "lattice": ("Lattice Tower lobby", 340, 390, 0), "latticeF4": ("Lattice floor 4", 356, 410, 14),
    "latticeroof": ("Lattice podium roof", 320, 440, 18), "rowshops": ("Row Shops", 250, 390, 0),
    "carpark": ("West Row Car Park", 172, 388, 0), "carparkroof": ("Car park roof", 180, 340, 14),
    "watch": ("Watch House", 162, 230, 0), "watchroof": ("Watch House roof", 160, 270, 13.5),
    "watchbase": ("Watch House basement", 170, 236, -4),
    "market": ("Market Hall", 356, 226, 0), "marketroof": ("Market Hall roof", 350, 230, 9),
    "wren": ("Wren Court courtyard", 310, 90, 0), "wrenroof": ("Wren Court roof", 310, 140, 21),
    "quayshops": ("Quay Shops", 426, 104, 0), "fitout": ("Fit-Out yard", 250, 508, 0),
    "fitouttop": ("Fit-Out frame top", 190, 508, 24),
    "wr_blvd": ("West Row x Boulevard", 222, 306, 0), "wr_mercer": ("West Row x Mercer", 222, 157, 0),
    "wr_halden": ("West Row x Halden", 222, 455, 0), "blvd_w": ("Charter Boulevard (west)", 320, 306, 0),
    "merc_w": ("Mercer Street (market)", 356, 157, 0),
    "emb_w": ("Embankment (Wren Court)", 270, 31, -2), "emb_mid": ("Embankment (Water Steps)", 480, 31, -2),
    # the core, east
    "larkspur": ("Larkspur lobby", 620, 360, 0), "larkterr": ("Larkspur terrace (Skyport)", 590, 352, 15),
    "arcade": ("Glasshouse Arcade", 620, 225, 0), "arcadefc": ("Arcade food court", 650, 200, 11),
    "arcaderoof": ("Arcade roof", 660, 176, 15), "arcadelow": ("Arcade lower level", 590, 235, -7),
    "haldenstn": ("Halden Station", 689, 478, 12), "mercerstn": ("Mercer Station", 689, 162, 12),
    "brand": ("Brand Plaza", 752, 267, 0), "coal": ("Coal forecourt", 752, 331, 0),
    "depot": ("Overline Depot", 754, 508, 0),
    "registry": ("Registry colonnade", 545, 104, 0), "pier": ("Water-taxi pier", 655, 14, -2),
    "blvd_e": ("Charter Boulevard (east)", 620, 306, 0), "rail_blvd": ("Rail St x Boulevard", 689, 306, 0),
    "rail_mercer": ("Rail St x Mercer", 689, 157, 0), "rail_halden": ("Rail St x Halden", 689, 455, 0),
    "axis_halden": ("Halden St (axis)", 480, 455, 0), "axis_mercer": ("Mercer St (axis)", 480, 157, 0),
    "ringlane": ("Ring Lane x Boulevard", 812, 306, 0), "emb_e": ("Embankment (east)", 720, 31, -2),
    "emb_arc": ("Embankment (Arcade stair)", 660, 34, -2),
    # new: the river front and Cooper Yards (west)
    "outfall": ("The Outfall", 30, 31, -2), "emb_far_w": ("Embankment (Boatyard)", 90, 31, -2),
    "boatyard": ("Wend Boatyard", 87, 100, 0), "chandlers": ("Chandlers Row", 174, 104, 0),
    "co_emb": ("Cooper St x Embankment Rd", 125, 48, 0), "co_mercer": ("Cooper St x Mercer", 125, 157, 0),
    "co_blvd": ("Cooper St x Boulevard", 125, 306, 0), "co_halden": ("Cooper St x Halden", 125, 455, 0),
    "co_kiln": ("Cooper St x Kiln", 125, 563, 0), "co_cut": ("Cooper St x Cut Road", 125, 713, 0),
    "cooper": ("Cooper Yards", 63, 230, 0), "cooperN": ("Cooper Yards (north)", 63, 390, 0),
    "cooperK": ("Cooper Yards (Kiln block)", 63, 508, 0),
    # new: the north band
    "kilnterr": ("Kiln Terraces", 64, 603, 0), "kilnworks": ("Kiln Works", 174, 603, 0),
    "wr_kiln": ("West Row x Kiln", 222, 563, 0), "wr_salt": ("West Row x Saltmarket", 222, 638, 0),
    "wr_cut": ("West Row x Cut Road", 222, 713, 0), "kiln_salt": ("Kiln St (Salt Alley)", 349, 563, 0),
    "salt": ("The Saltmarket", 400, 638, 0), "salthall": ("Salt Hall", 287, 676, 0),
    "axis_kiln": ("Kiln St (axis)", 480, 563, 0), "axis_salt": ("Assembly Walk (Saltmarket)", 480, 638, 0),
    "axis_cut": ("Cut Road (axis)", 480, 713, 0), "garage": ("Bus garage", 588, 603, 0),
    "kilncourt": ("Kiln Court", 550, 673, 0), "rail_kiln": ("Rail St x Kiln", 689, 563, 0),
    "rail_cut": ("Rail St x Cut Road", 689, 713, 0), "cutramp": ("Cut Ramp", 730, 713, -2),
    # new: the Coldline (east)
    "ring_mercer": ("Ring Lane x Mercer", 812, 157, 0), "ring_halden": ("Ring Lane x Halden", 812, 455, 0),
    "ring_kiln": ("Ring Lane x Kiln", 812, 563, 0), "ring_cut": ("Ring Lane x Cut Road", 812, 713, 0),
    "coldhub": ("Coldline hub", 850, 225, 0), "coldquay": ("Coldline Quay", 850, 100, 0),
    "emb_far_e": ("Embankment (Coldline)", 850, 31, -2),
    "lorryyard": ("Coldline lorry yard", 850, 640, 0),
    # spawns (drop pods)
    "S1": ("S1 Kiln Street West", 16, 563, 0), "S2": ("S2 Boulevard West", 16, 306, 0),
    "S3": ("S3 Embankment West", 175, 31, -2), "S4": ("S4 West Row North", 222, 713, 0),
    "S5": ("S5 Kiln Street East", 868, 563, 0), "S6": ("S6 Ring Road", 868, 306, 0),
    "S7": ("S7 Embankment East", 860, 31, -2), "S8": ("S8 Water-taxi pier", 655, 10, -2),
}

# ---------------------------------------------------------------------------------------------- routes (edges)
# (a, b, kind, note). kinds:
#   walk      streets, stairs, ramps (costed by length and climb)
#   shop      through a shop or a building's street door whose shutter drops in a curfew
#   sqgate    the square's metro stairs (gated in a curfew)
#   skyway    a sky bridge (fire doors shut in a curfew)
#   alley     a back alley's locked gate: open ONLY in a curfew
#   vault     the Treasury: open only in a curfew (or with the VAULT CARD)
#   lift, gondola, overline, zip, jet
EDGES = [
    # the hot zone
    ("square", "exch", "walk", "the Exchange's north doors"), ("square", "hall", "walk", "the Hall steps"),
    ("square", "conc", "sqgate", "E1/E2"), ("exch", "conc", "walk", "E3 escalators"), ("conc", "plat", "walk", ""),
    ("exch", "exchroof", "walk", "roof stair"), ("hall", "hallroofW", "walk", "stair"),
    ("hall", "hallroofE", "walk", "stair"), ("hall", "gardens", "walk", "the Hall's north doors"),
    ("hall", "treasury", "vault", "the vault stair: time lock"), ("treasury", "hallroofE", "vault", "the Treasury dock"),
    ("exch", "axis_mercer", "walk", "the Exchange's south doors"),
    ("square", "blvd_w", "walk", "Charter Boulevard"), ("square", "blvd_e", "walk", "Charter Boulevard"),
    ("square", "lattice", "walk", "Hall Lane W, Lattice's east door"),
    ("square", "larkspur", "walk", "Hall Lane E, Larkspur's side door"),
    # the core, west
    ("blvd_w", "wr_blvd", "walk", ""), ("blvd_w", "lattice", "shop", "Lattice's boulevard doors"),
    ("blvd_w", "market", "shop", "through a boulevard shophouse"), ("blvd_w", "market", "alley", "Market Lane"),
    ("lattice", "latticeF4", "walk", "stair core"), ("lattice", "latticeF4", "lift", "scenic lift"),
    ("latticeF4", "latticeroof", "walk", "roof stair"), ("lattice", "latticeroof", "gondola", "the facade cradle"),
    ("lattice", "wr_halden", "walk", "Lattice's north door, Halden St"), ("lattice", "rowshops", "alley", "Lamp Alley"),
    ("rowshops", "wr_blvd", "walk", ""), ("rowshops", "wr_halden", "walk", ""),
    ("carpark", "wr_blvd", "walk", ""), ("carpark", "wr_halden", "walk", ""), ("carpark", "carparkroof", "walk", "ramps"),
    ("watch", "wr_blvd", "walk", ""), ("watch", "wr_mercer", "walk", ""), ("watch", "watchroof", "walk", "stair"),
    ("watch", "watchbase", "walk", "stair"), ("watchbase", "plat", "walk", "the Watch tunnel"),
    ("market", "merc_w", "walk", "the hall's south doors"), ("market", "marketroof", "walk", "ladder"),
    ("market", "conc", "walk", "E4 and the market passage"), ("merc_w", "wr_mercer", "walk", "Mercer Street"),
    ("merc_w", "axis_mercer", "walk", "Mercer Street"), ("wr_mercer", "wr_blvd", "walk", "West Row"),
    ("wren", "emb_w", "walk", "the courtyard opens to the river"), ("wren", "wr_mercer", "walk", ""),
    ("wren", "wrenroof", "walk", "stair cores"), ("wren", "quayshops", "alley", "Tanner Alley"),
    ("wr_mercer", "emb_w", "walk", "West Row south"), ("quayshops", "emb_mid", "walk", ""),
    ("quayshops", "axis_mercer", "walk", "Assembly Avenue"), ("emb_w", "emb_mid", "walk", "the Embankment"),
    ("axis_mercer", "emb_mid", "walk", "Assembly Avenue"),
    ("fitout", "wr_halden", "walk", ""), ("fitout", "fitouttop", "walk", "scaffold stairs (J2 saves two flights)"),
    ("wr_halden", "axis_halden", "walk", "Halden Street"), ("axis_halden", "gardens", "walk", ""),
    ("wr_halden", "wr_blvd", "walk", "West Row"),
    # the core, east
    ("blvd_e", "larkspur", "shop", "the hotel's main doors"), ("blvd_e", "arcade", "shop", "the Arcade's north doors"),
    ("blvd_e", "rail_blvd", "walk", ""), ("exch", "arcade", "shop", "Exchange Lane E, the Arcade's west doors"),
    ("arcade", "rail_mercer", "shop", "the Arcade's south doors"), ("arcade", "arcadefc", "walk", "escalators"),
    ("arcadefc", "arcaderoof", "walk", "roof stair"), ("arcade", "arcadelow", "walk", "escalators"),
    ("arcadelow", "conc", "walk", "the underpass (E5)"), ("larkspur", "larkterr", "walk", "stair"),
    ("larkspur", "larkterr", "lift", "hotel lift"), ("larkspur", "axis_halden", "walk", "the hotel's north door"),
    ("axis_halden", "rail_halden", "walk", "Halden Street"), ("rail_halden", "haldenstn", "walk", "station stair"),
    ("rail_mercer", "mercerstn", "walk", "station stair"), ("rail_mercer", "rail_blvd", "walk", "Rail Street"),
    ("rail_blvd", "rail_halden", "walk", "Rail Street"), ("rail_blvd", "brand", "walk", ""), ("rail_blvd", "coal", "walk", ""),
    ("brand", "ringlane", "walk", ""), ("coal", "ringlane", "walk", ""), ("rail_halden", "depot", "walk", ""),
    ("rail_mercer", "emb_e", "walk", "Rail Street south"), ("axis_mercer", "registry", "walk", ""),
    ("registry", "rail_mercer", "walk", "Mercer Street"), ("registry", "emb_mid", "walk", ""),
    ("emb_mid", "emb_arc", "walk", "the Embankment"), ("emb_arc", "emb_e", "walk", "the Embankment"),
    ("emb_mid", "pier", "walk", "the Water Steps"), ("axis_mercer", "rail_mercer", "walk", "Mercer Street"),
    ("mercerstn", "haldenstn", "walk", "the trackside walkway (z 12, exposed)"),
    ("mercerstn", "haldenstn", "overline", "the Overline"),
    # the Skyway
    ("latticeF4", "hallroofW", "skyway", "SB1"), ("hallroofE", "larkterr", "skyway", "SB2"),
    ("larkterr", "haldenstn", "skyway", "SB3"), ("larkterr", "arcaderoof", "skyway", "SB4"),
    ("arcadefc", "mercerstn", "skyway", "SB5"),
    # fast lines
    ("fitouttop", "latticeroof", "zip", "Z1"), ("wrenroof", "exchroof", "zip", "Z2"),
    ("arcaderoof", "emb_arc", "zip", "Z3"), ("watchroof", "marketroof", "zip", "Z4"),
    # new: the river front and Cooper Yards
    ("emb_w", "emb_far_w", "walk", "the Embankment"), ("emb_far_w", "outfall", "walk", ""),
    ("emb_far_w", "boatyard", "walk", "the slipway"), ("emb_far_w", "co_emb", "walk", ""),
    ("co_emb", "boatyard", "walk", ""), ("co_emb", "chandlers", "walk", ""), ("chandlers", "wr_mercer", "walk", ""),
    ("co_emb", "co_mercer", "walk", "Cooper Street"), ("co_mercer", "co_blvd", "walk", "Cooper Street"),
    ("co_blvd", "co_halden", "walk", "Cooper Street"), ("co_halden", "co_kiln", "walk", "Cooper Street"),
    ("co_kiln", "co_cut", "walk", "Cooper Street"),
    ("co_mercer", "wr_mercer", "walk", "Mercer Street"), ("co_blvd", "wr_blvd", "walk", "Charter Boulevard"),
    ("co_halden", "wr_halden", "walk", "Halden Street"), ("co_kiln", "wr_kiln", "walk", "Kiln Street"),
    ("co_cut", "wr_cut", "walk", "Cut Road"),
    ("cooper", "co_mercer", "walk", "Cooper Lane"), ("cooper", "co_blvd", "walk", "Cooper Lane"),
    ("cooper", "watch", "shop", "through a tenement's stair hall and across Cooper Street"),
    ("cooperN", "co_blvd", "walk", "Cooper Lane"), ("cooperN", "co_halden", "walk", "Cooper Lane"),
    ("cooperK", "co_halden", "walk", "Cooper Lane"), ("cooperK", "co_kiln", "walk", "Cooper Lane"),
    # new: the north band
    ("kilnterr", "co_kiln", "walk", ""), ("kilnterr", "co_cut", "walk", "Tallow Mews"),
    ("kilnworks", "co_kiln", "walk", ""), ("kilnworks", "wr_kiln", "walk", ""), ("kilnworks", "wr_salt", "walk", "Tallow Mews"),
    ("wr_kiln", "wr_halden", "walk", "West Row (through the Fit-Out site)"), ("wr_kiln", "fitout", "walk", ""),
    ("wr_kiln", "wr_salt", "walk", "West Row"), ("wr_salt", "wr_cut", "walk", "West Row"),
    ("wr_salt", "salt", "walk", "the Saltmarket"), ("salt", "axis_salt", "walk", "the Saltmarket"),
    ("salt", "salthall", "walk", "Salt Hall's doors"), ("salthall", "wr_cut", "walk", ""),
    ("wr_kiln", "kiln_salt", "walk", "Kiln Street"), ("kiln_salt", "axis_kiln", "walk", "Kiln Street"),
    ("kiln_salt", "salt", "shop", "through a Saltmarket shophouse"), ("kiln_salt", "salt", "alley", "Salt Alley"),
    ("axis_kiln", "gardens", "walk", ""), ("axis_kiln", "axis_salt", "walk", "Assembly Walk"),
    ("axis_salt", "axis_cut", "walk", "Assembly Walk"), ("axis_kiln", "rail_kiln", "walk", "Kiln Street"),
    ("axis_kiln", "garage", "walk", "the garage's south bays"), ("garage", "rail_kiln", "walk", ""),
    ("garage", "kilncourt", "walk", "Tallow Mews"), ("kilncourt", "axis_cut", "walk", ""),
    ("kilncourt", "axis_salt", "walk", "Tallow Mews"),
    ("rail_halden", "rail_kiln", "walk", "Rail Street"), ("rail_kiln", "rail_cut", "walk", "Rail Street"),
    ("axis_cut", "rail_cut", "walk", "Cut Road"), ("wr_cut", "axis_cut", "walk", "Cut Road"),
    ("rail_cut", "cutramp", "walk", "Cut Road"), ("ring_cut", "cutramp", "walk", "Cut Road"),
    # new: the Coldline and Ring Lane
    ("ringlane", "ring_mercer", "walk", "Ring Lane"), ("ringlane", "ring_halden", "walk", "Ring Lane"),
    ("ring_halden", "ring_kiln", "walk", "Ring Lane"), ("ring_kiln", "ring_cut", "walk", "Ring Lane"),
    ("ring_halden", "depot", "walk", "the depot yard's gate"), ("ring_kiln", "rail_kiln", "walk", "Kiln Street"),
    ("ring_mercer", "rail_mercer", "walk", "Mercer Street"), ("ring_mercer", "emb_far_e", "walk", "Ring Lane south"),
    ("emb_e", "emb_far_e", "walk", "the Embankment"), ("coldhub", "ring_mercer", "walk", "loading docks"),
    ("coldhub", "ringlane", "walk", ""), ("coldquay", "emb_far_e", "walk", "the barge dock"),
    ("coldquay", "ring_mercer", "walk", ""),
    ("lorryyard", "ring_kiln", "walk", ""), ("lorryyard", "ring_cut", "walk", ""),
    # spawns
    ("S1", "co_kiln", "walk", ""), ("S1", "kilnterr", "walk", ""), ("S2", "co_blvd", "walk", ""), ("S2", "cooper", "walk", ""),
    ("S3", "emb_far_w", "walk", ""), ("S3", "emb_w", "walk", ""), ("S3", "co_emb", "walk", ""),
    ("S4", "wr_cut", "walk", ""), ("S4", "salthall", "walk", ""),
    ("S5", "ring_kiln", "walk", ""), ("S6", "ringlane", "walk", ""), ("S6", "coldhub", "walk", ""),
    ("S7", "emb_far_e", "walk", ""), ("S7", "coldquay", "walk", ""), ("S8", "pier", "walk", ""),
]

ZIPLINES = {  # id: (from node, to node, note)
    "Z1": ("fitouttop", "latticeroof", "the Fit-Out frame to the Lattice podium roof"),
    "Z2": ("wrenroof", "exchroof", "Wren Court's roof to the Exchange's roof catwalk: into the hot zone, high"),
    "Z3": ("arcaderoof", "emb_arc", "the Arcade roof down to the Embankment: the fast way out east"),
    "Z4": ("watchroof", "marketroof", "the Watch House roof to the Market Hall roof, over the boulevard's west end"),
}
JETS = {  # id: (where, gap m, rise m, note)
    "J1": ((270, 172), 3.0, 3.5, "Mercer Market: street, awning (z 3.5), first-floor balcony (z 4.5)"),
    "J2": ((188, 508), 3.0, 4.0, "Fit-Out frame: two missing stair flights; jet floor to floor (4 m)"),
    "J3": ((450, 250), 6.0, 3.5, "a kiosk roof (z 3) to the Exchange's canopy (z 6.5), over the queue"),
}

EXTRACTS = {  # id: (name, node, condition, who)
    "X1": ("The Exchange", "exch", "open except in a curfew; one party a beam, 40 s to recharge", "everyone"),
    "X2": ("Skyport", "larkterr", "called once a raid at the Larkspur's concierge desk; arrives 75 s later, 4 seats",
           "everyone"),
    "X3": ("Charter Square metro", "plat", "timed: the train calls at 09:00, 17:00 and 25:00 and waits 45 s",
           "everyone"),
    "X4": ("The Outfall", "outfall", "always open (the storm drain under the Embankment's west end)", "east spawns"),
    "X5": ("Cut Ramp", "cutramp", "always open (the expressway's on-ramp, down into the Cut)", "west spawns"),
}
SPAWN_SIDE = {"S1": "W", "S2": "W", "S3": "W", "S4": "W", "S5": "E", "S6": "E", "S7": "E", "S8": "E"}
SIDE_EXTRACTS = {"W": ["X1", "X2", "X3", "X5"], "E": ["X1", "X2", "X3", "X4"]}

# Things that block sight that are not buildings: (name, x, y, radius, z0, z1)
BLOCKERS = [
    ("the Charter Stone", 480, 306, 4.0, 0.0, 14.0),
    ("the Exchange canopy", 480, 243, 60.0, 5.8, 6.6),
    ("the Overline's signal cabin (boulevard span)", 689, 306, 6.0, 12.0, 16.0),
    ("Halden Station's roof", 689, 476, 8.0, 12.0, 17.0),
    ("Mercer Station's roof", 689, 162, 8.0, 12.0, 17.0),
]
# The boulevard's median trees (canopy z 3-9) and the Queue (buses and cars, to z 3.2), as rows of blockers.
for _x in range(16, 880, 14):  # the v0.1 trees, moved with the core, continued both ways
    if not 406 < _x < 554 and not 676 < _x < 702 and not 114 < _x < 136 and not 212 < _x < 232:
        BLOCKERS.append(("the median trees", _x, 306, 3.5, 3.0, 9.0))
for _x in range(250, 406, 18):
    BLOCKERS.append(("the Queue (stalled buses)", _x, 294, 3.0, 0.0, 3.2))
for _x in range(572, 676, 18):
    BLOCKERS.append(("the Queue (stalled buses, east)", _x, 318, 3.0, 0.0, 3.2))
BLOCKERS += [
    ("the viaduct's boulevard pier", 689, 306, 2.0, 0.0, 11.0),
    ("the Watch barricade (patrol vans)", 724, 298, 3.0, 0.0, 2.6),
    ("the Watch barricade (patrol vans)", 724, 318, 3.0, 0.0, 2.6),
    ("a bus slewed across West Row", 222, 300, 5.0, 0.0, 3.2),
    ("a mobile crane parked on West Row", 222, 468, 4.0, 0.0, 4.0),
    # new in v0.2: the long streets of the new districts each have something across them
    ("the Cooper Street checkpoint (booth and vans)", 125, 220, 4.0, 0.0, 3.0),
    ("a skip lorry on Cooper Street", 125, 500, 4.0, 0.0, 3.5),
    ("the Kiln Street barricade (jersey barriers, a van)", 349, 559, 4.0, 0.0, 2.6),
    ("a stalled lorry on Kiln Street", 640, 559, 3.5, 0.0, 3.8),
    ("a jack-knifed lorry on Cut Road", 300, 718, 3.5, 0.0, 4.0),
    ("a stalled lorry on Cut Road", 640, 718, 3.5, 0.0, 3.8),
    ("skips in Tallow Mews", 120, 638, 3.0, 0.0, 2.2),
    ("skips in Tallow Mews", 560, 638, 3.0, 0.0, 2.2),
    ("lorries at the Coldline docks", 814, 240, 3.5, 0.0, 3.8),
    ("a van slewed across Ring Lane", 812, 500, 3.0, 0.0, 2.6),
]
for _x in range(242, 462, 16):
    if not 460 < _x:
        BLOCKERS.append(("the Saltmarket's stalls", _x, 638, 3.0, 0.0, 2.8))
for _x in (150, 330, 560, 780):
    BLOCKERS.append(("an Embankment kiosk", _x, 31, 3.5, -2.0, 1.5))
for _x, _y in [(420, 258), (438, 270), (460, 262), (500, 262), (522, 270), (540, 258)]:
    BLOCKERS.append(("the Queue (cars at the Exchange)", _x, _y, 2.2, 0.0, 1.6))

# The Gate screens: two gantries of civic screens spanning the boulevard where it enters the square (CAIRN's notices
# run on them). Clear below z 4.5; they block the long lines from roofs into the square. (x0, y0, x1, y1, z0, z1)
SCREENS = [("the west Gate screen", 400, 286, 404, 326, 4.5, 12.0), ("the east Gate screen", 556, 286, 560, 326, 4.5, 12.0)]

# Sightlines to check: (id, from (x, y, z), to (x, y, z), what it is). Eye height 1.7 m above the floor.
SIGHTLINES = [
    ("V1", (16, 306, 1.7), (868, 306, 1.7), "Charter Boulevard end to end, at eye height"),
    ("V2", (16, 296, 1.7), (868, 296, 1.7), "Charter Boulevard's south lanes, end to end"),
    ("V3", (390, 342, 19.7), (480, 290, 1.7), "Lattice podium roof > the square (intended overwatch)"),
    ("V4", (572, 342, 16.7), (480, 290, 1.7), "Larkspur terrace > the square (intended overwatch)"),
    ("V5", (420, 204, 23.7), (356, 226, 10.7), "Exchange roof > the Market Hall roof (Z4's landing)"),
    ("V6", (190, 508, 25.7), (480, 508, 1.7), "Fit-Out frame top > Assembly Gardens"),
    ("V7", (689, 470, 13.7), (689, 170, 13.7), "the trackside walkway, station to station"),
    ("V8", (480, 713, 1.7), (480, 46, 1.7), "the Assembly axis: Cut Road to the Embankment"),
    ("V9", (160, 272, 15.2), (480, 300, 1.7), "Watch House roof > the square"),
    ("V10", (222, 698, 1.7), (222, 62, 1.7), "West Row, end to end"),
    ("V11", (689, 698, 1.7), (689, 62, 1.7), "Rail Street under the viaduct, end to end"),
    ("V12", (310, 142, 22.7), (720, 32, -0.3), "Wren Court roof > the Embankment east"),
    ("V13", (180, 340, 15.7), (340, 306, 1.7), "Car park roof > the boulevard's west half"),
    ("V14", (590, 350, 16.7), (620, 230, 16.7), "Larkspur terrace > the Arcade roof (SB4's ends)"),
    ("V15", (16, 31, -0.3), (870, 31, -0.3), "the Embankment end to end (the river front)"),
    ("V16", (16, 560, 1.7), (868, 560, 1.7), "Kiln Street end to end"),
    ("V17", (125, 62, 1.7), (125, 698, 1.7), "Cooper Street end to end"),
    ("V18", (16, 717, 1.7), (868, 717, 1.7), "Cut Road end to end"),
    ("V19", (16, 638, 1.7), (868, 638, 1.7), "Tallow Mews and the Saltmarket, end to end"),
    ("V20", (812, 62, 1.7), (812, 698, 1.7), "Ring Lane end to end"),
    ("V21", (190, 508, 25.7), (400, 638, 1.7), "Fit-Out frame top > the Saltmarket"),
]

# PvE: machine groups and the boss (positions for the plan)
BOSS_ZONE = [(130, 150), (562, 150), (562, 448), (398, 448), (398, 330), (130, 330)]  # THE BAILIFF's leash
BOSS_SPAWNS = {"B1": (162, 230, "Watch House, 50 %"), "B2": (480, 330, "Assembly Square, 30 %"),
               "B3": (480, 400, "the Treasury door, 20 %")}
