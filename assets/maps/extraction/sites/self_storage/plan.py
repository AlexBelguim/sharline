"""The self-storage site (L3, locked units L4) on the extraction map: the phase-A site plan.

    python plan.py

Writes plan.json (the site's buildings, every storage unit with its door state, the gates and breaches, the aisle
cover, ladders, loot spots and perches; design metres: x east, y north, z up from the storage yard, as the rest of
the map) and plan.png (the top-down plan with a scale bar, the two-storey block's floor plans and three viewsheds),
and prints the travel times, the aisle sight-line runs and the viewshed shares used in PLAN.md. Reads the built
layout (../../data/layout_build.json) for the site rect, the roads and paths that reach it, the spawns, the highway
and the woods. Phase B builds from plan.json.
"""
import json
import math
import os

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.gridspec import GridSpec  # noqa: E402
from matplotlib.lines import Line2D  # noqa: E402
from matplotlib.patches import Polygon, Rectangle  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
L = json.load(open(os.path.join(HERE, "..", "..", "data", "layout_build.json"), encoding="utf-8"))
SPRINT = L["speeds"]["sprint"]
SITE = next(p for p in L["pois"] if p["id"] == "STORAGE")["rect"]        # x 1077..1217, y 762..890
X0, Y0, X1, Y1 = SITE
YARD_Z = 3.5          # the terrain pad under the site (terrain.py), design z; heights below are above it
OUTSIDE_SOUTH_Z = 5.0  # the ground about 15 m south of the fence (it rises toward the Old Road)

# ------------------------------------------------------------------ the rows (single storey, flat roof at +3.0)
ROW_Y0, ROW_Y1 = 798.0, 878.0      # 80 m long, N-S (the layout's rows)
ROW_W = 8.0                        # two units back to back, 3.85 m deep each, a spine wall between
ROW_ROOF = 3.0                     # roof deck; the teal fascia stands 0.15 proud of it
END_DEPTH = 4.4                    # an end unit spans the row's width, its 4.6 m door faces the lane
SIDE_Y0, SIDE_Y1 = ROW_Y0 + END_DEPTH + 0.2, ROW_Y1 - END_DEPTH - 0.2
N_SIDE = 22                        # units per long face
PITCH = (SIDE_Y1 - SIDE_Y0) / N_SIDE   # about 3.2 m: the catalog roller_door's pitch (2.6 m doors, 0.6 m pilasters)
UNIT_DEPTH = 3.85
ROWS = [  # id, x0, breezeway unit index (a covered 3.2 m passage through the row at that unit) or None
    ("R1", 1089.0, None),
    ("R2", 1109.0, 13),
    ("R3", 1129.0, None),
    ("R4", 1149.0, 6),
    ("R5", 1169.0, None),
]
AISLES = [  # id, x0, x1 (the lanes between the rows and along the fences), what
    ("W", 1077.0, 1089.0, "west lane: the fence, R1's west doors, breach B2"),
    ("A1", 1097.0, 1109.0, "aisle 1"),
    ("A2", 1117.0, 1129.0, "aisle 2"),
    ("A3", 1137.0, 1149.0, "aisle 3: the main aisle from the gate"),
    ("A4", 1157.0, 1169.0, "aisle 4"),
    ("A5", 1177.0, 1189.0, "aisle 5: under the block's walkway"),
    ("E", 1207.0, 1217.0, "east lane: the block's back, breach B1"),
]

# ------------------------------------------------------------------ the other buildings
# kind rect (x0, y0, x1, y1); h = top above the yard; enter = players go in or onto it
STRUCTURES = [
    dict(id="H", name="Two-storey block", kind="rect", at=(1189.0, 806.0, 1207.0, 862.0), h=8.2, enter=True,
         floors=[0.0, 3.6], roof=7.2, parapet=1.0,
         use="Climate-controlled units on two floors, 18 x 56 m. Ground: the goods-in hall at the south end (behind "
             "the loading dock: two dock doors, the internal stair, the dead goods lift), then a central corridor "
             "with indoor units on both sides, a cross corridor to side doors west (A5) and east (east lane), a north "
             "door; drive-up units on the west and east faces. Upper (+3.6): exterior-access units off the west "
             "walkway, a central corridor with indoor units, fire doors to the walkway at the north end and mid-way. "
             "Roof (+7.2, 1 m parapet): HVAC units, reached by a hatch ladder from the upper corridor."),
    dict(id="WK", name="Upper walkway", kind="rect", at=(1187.2, 806.0, 1189.0, 862.0), h=3.6, enter=True,
         use="The external gallery along the block's west face at +3.6, 1.8 m wide, railed, posts in A5. Unit doors "
             "and two fire doors open onto it. Its south end meets the loading-bay canopy (mantle up 1.6 m)."),
    dict(id="ST", name="External stair", kind="rect", at=(1187.2, 862.0, 1189.0, 870.0), h=3.6, enter=True,
         use="A straight steel stair from the north lane up to the walkway's north end (20 risers, a mid landing)."),
    dict(id="LB", name="Covered loading bay", kind="slab", at=(1186.0, 790.0, 1209.0, 806.0), z0=4.7, h=5.0,
         enter=True,
         use="A flat steel canopy at +5.0 on three columns over the loading dock (+1.2, 18 x 3.5 m along the block's "
             "south face, steps at its west end, a ramp at its east end) and a box truck backed up to it. The "
             "canopy is a walkable perch: from the truck's box (3.2) or the walkway's end by a mantle, or a jet."),
    dict(id="OF", name="Office and reception", kind="rect", at=(1121.0, 762.0, 1139.0, 774.0), h=4.2, enter=True,
         roof=3.6, parapet=0.6,
         use="One storey, 18 x 12 m, by the front gate. Reception and shop (east half: the counter, a retail wall of "
             "boxes, tape and padlocks, a glass front door onto the gate lane); the manager's office (north-west: "
             "the key cabinet with the unit keys, a desk with a floor safe, filing cabinets); the CCTV and staff room "
             "(south-west: monitors, lockers, a kitchenette); a WC. A back door north into the yard. Flat roof "
             "(+3.6, 0.6 m parapet) with a wall ladder on the west wall."),
    dict(id="VC", name="Vehicle canopy", kind="slab", at=(1081.0, 762.0, 1115.0, 774.0), z0=3.9, h=4.2, enter=True,
         use="Four open RV and van bays under a flat steel canopy at +4.2 along the south fence: a box truck (the "
             "layout's camper), a pickup, an empty bay with an oil stain, a panel van. The roof is a low perch "
             "(a jet, or a mantle from the box truck's roof)."),
    dict(id="GI", name="Gate island", kind="rect", at=(1142.5, 766.0, 1144.5, 778.0), h=1.2, enter=False,
         use="The keypad pedestal and the boom barrier between the in and out lanes inside the front gate."),
    dict(id="SY", name="Skip yard", kind="rect", at=(1189.0, 866.0, 1207.0, 886.0), h=0.0, enter=True,
         use="North of the block: two roll-off skips, a dumpster, bin bags and a fly-tipped heap (what evicted tenants "
             "left behind)."),
]
FLOORS_H = dict(ground=0.0, upper=3.6, roof=7.2)

GATES = [
    dict(id="K8", name="Front gate", at=(1145.5, 762.0), w=9.0, kind="gate",
         note="the layout's K8: a cantilever sliding gate run two-thirds open off its track (6 m clear), the storage "
              "road from the Old Road and the gas station"),
    dict(id="GR", name="Rear gate", at=(1087.0, 890.0), w=6.0, kind="gate",
         note="a double gate, one leaf hanging open (3 m): the Forest Track (O1) and the NE woods path from S4 "
              "arrive here (moved from the greybox's west fence to the north fence, where both paths end)"),
    dict(id="B1", name="East breach", at=(1217.0, 868.0), w=5.0, kind="breach",
         note="two palisade panels cut by thieves and folded back: from the east field and S5"),
    dict(id="B2", name="West breach", at=(1077.0, 833.0), w=4.0, kind="breach",
         note="an SUV rammed through the fence, nose in the west lane: from the highway side and the NE copse"),
    dict(id="B3", name="North breach", at=(1183.0, 890.0), w=5.0, kind="breach",
         note="the bank slipped: three panels lean out over the drop at the north end of A5, from the NE woods"),
]

# ------------------------------------------------------------------ unit door states
# up = fully raised (walk in), half = raised to 1.35 m (crouch in: the crouch capsule is 1.25 m; or slide under),
# ajar = the catalog
# roller_door_ajar (0.5 m, decor: nobody fits; a bag pulled half out under it is the loot), locked = L4 behind a
# disc lock and an overlock tag (closed until the game has a roll-up door mover and keys), looted = up and emptied
# (cover and a way to flank, no loot), closed = decor (padlocked).
SPECIAL_UNITS = [
    # (row, face W/E/S/N, index, state, theme, tier)
    ("R1", "W", 17, "up", "contractor's unit: workbench, tool chest, gang box, cable drum, timber", "L3"),
    ("R2", "E", 4, "up", "a move-out left half done: wardrobe, chest of drawers, sofa and mattress spilling out", "L3"),
    ("R3", "W", 16, "half", "prepper's stash: weapon crate, ammo crates, jerry cans, shelving", "L3"),
    ("R4", "E", 9, "half", "electronics reseller: server rack, network cabinet, PC towers, boxed stock", "L3"),
    ("R5", "W", 3, "up", "hoarder: boxes to the ceiling, a fly-tip heap, a duffel bag", "L2"),
    ("R5", "N", 0, "up", "classic-car garage (end unit): a sedan, a tool chest, tyres", "L3"),
    ("R1", "E", 10, "locked", "L4: weapon crate", "L4"),
    ("R3", "E", 5, "locked", "L4: floor safe and a metal crate", "L4"),
    ("R4", "W", 18, "locked", "L4: weapon crate, ammo crate", "L4"),
    ("R1", "E", 3, "ajar", "a duffel bag pulled half out under the door", "L2"),
    ("R3", "E", 15, "ajar", "a backpack under the door", "L1"),
    ("R5", "E", 12, "ajar", "a duffel bag under the door", "L2"),
    ("R2", "W", 19, "ajar", "decor", None),
    ("R4", "W", 2, "ajar", "decor", None),
    ("R2", "W", 8, "looted", "a squatter's camp: mattress, camping stove, a cool box", "L1"),
    ("R3", "W", 4, "looted", "emptied: two boxes", None),
    ("R4", "E", 19, "looted", "door kicked in and buckled, emptied", None),
    ("R1", "S", 0, "looted", "end unit, emptied: a car-sized oil stain", None),
]
# units in the two-storey block with a state other than closed (plan level: phase B lays out the cells)
BLOCK_UNITS = [
    dict(id="H0_pharm", floor="ground", at=(1194.5, 846.0), state="half",
         theme="pharmacy stock: first-aid cabinets, a metal crate, boxed medical supplies", tier="L3"),
    dict(id="H1_guns", floor="upper", at=(1191.0, 826.0), state="half",
         theme="a gun collector's unit off the walkway: weapon case, ammo boxes", tier="L3"),
    dict(id="H1_lock", floor="upper", at=(1203.0, 848.0), state="locked", theme="L4: weapon crate, floor safe",
         tier="L4"),
    dict(id="H0_loot", floor="ground", at=(1201.5, 830.0), state="looted", theme="emptied, door up", tier=None),
]


def row_units():
    """Every storage unit of the five rows: id, row, face, index, door centre, unit centre, door width, state."""
    out = []
    special = {(r, f, k): (s, t, tr) for r, f, k, s, t, tr in SPECIAL_UNITS}
    for rid, x0, breeze in ROWS:
        x1 = x0 + ROW_W
        for face in ("W", "E"):
            for k in range(N_SIDE):
                if breeze is not None and k == breeze:
                    continue
                y = SIDE_Y0 + PITCH * (k + 0.5)
                dx = x0 if face == "W" else x1
                cx = x0 + 0.1 + UNIT_DEPTH / 2 if face == "W" else x1 - 0.1 - UNIT_DEPTH / 2
                s, t, tr = special.get((rid, face, k), ("closed", None, None))
                out.append(dict(id=f"{rid}{face}{k:02d}", row=rid, face=face, k=k, door=(dx, round(y, 3)),
                                centre=(round(cx, 3), round(y, 3)), door_w=2.6, depth=UNIT_DEPTH, state=s, theme=t,
                                tier=tr))
        for face, y in (("S", ROW_Y0), ("N", ROW_Y1)):
            s, t, tr = special.get((rid, face, 0), ("closed", None, None))
            cy = ROW_Y0 + END_DEPTH / 2 if face == "S" else ROW_Y1 - END_DEPTH / 2
            out.append(dict(id=f"{rid}{face}00", row=rid, face=face, k=0, door=(x0 + ROW_W / 2, y),
                            centre=(x0 + ROW_W / 2, round(cy, 3)), door_w=4.6, depth=END_DEPTH, state=s, theme=t,
                            tier=tr))
    return out


# ------------------------------------------------------------------ cover in the aisles and lanes
# Each aisle gets three "stations" between the row ends, staggered from aisle to aisle: the pieces of a station
# cover about two-thirds of the aisle's width at standing height and leave a walking gap of 3.5-6 m, on alternate
# sides from station to station. So a line down the aisle is broken by a station every 20-30 m, every station
# leaves a lane past it, and there is cover within about 10 m of any spot. More pieces stand at the aisle mouths in
# the north lane and the south apron. Full cover is 1.5 m or taller (it hides a standing chest), crouch 0.9-1.4 m.
#
# Aisle pieces: (aisle, u = metres east of the aisle's west edge, y, length along x, length along y, yaw degrees,
# height, what). The lanes' pieces (aisle "N" or "S") give x instead of u.
_STATIONS = [
    # W lane: the fence at u 0, R1's west doors at u 12
    ("W", 2.0, 790.0, 3.4, 2.0, 0, 1.6, "two concrete pipes"),
    ("W", 4.6, 790.5, 2.0, 1.2, 0, 1.6, "pallet stack"),
    ("W", 8.0, 812.0, 2.2, 4.8, 35, 2.4, "panel van, parked across"),
    ("W", 11.0, 812.0, 1.6, 2.4, 0, 1.6, "pallet stack"),
    ("W", 3.0, 834.0, 2.3, 4.4, 62, 1.85, "SUV rammed in through the fence (B2), nose in the lane"),
    ("W", 6.4, 835.5, 2.2, 2.2, 0, 1.8, "scrap heap"),
    ("W", 6.5, 862.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    ("W", 3.4, 879.5, 4.4, 2.0, 0, 1.6, "pallet stacks by the rear gate"),
    ("W", 8.3, 855.0, 1.1, 3.6, 0, 2.3, "garage shelving pulled out of the contractor's unit"),
    ("W", 9.5, 855.0, 1.4, 2.4, 0, 1.9, "workbench dragged out"),
    ("W", 11.05, 863.4, 1.7, 1.2, 0, 1.6, "block pallets two high"),
    ("W", 10.6, 858.6, 1.6, 2.6, 0, 0.9, "contractor's spill: timber, a tool chest, a cable drum"),
    # A1: R1's east doors at u 0, R2's west doors at u 12
    ("A1", 3.0, 789.0, 4.2, 2.0, 0, 1.6, "pallet stacks"),
    ("A1", 8.0, 806.0, 2.4, 5.3, -28, 1.9, "pickup, tailgate down"),
    ("A1", 11.0, 806.5, 1.6, 3.0, 0, 1.7, "its trailer of boxes"),
    ("A1", 0.9, 826.0, 1.4, 2.0, 0, 1.6, "pallet stack"),
    ("A1", 3.6, 826.5, 2.2, 4.8, 30, 2.4, "panel van, back doors open"),
    ("A1", 6.6, 827.0, 1.9, 2.4, 0, 1.5, "tarped stacks on pallets"),
    ("A1", 7.6, 853.0, 2.3, 4.4, 25, 1.85, "SUV"),
    ("A1", 9.9, 853.5, 1.0, 1.4, 0, 1.6, "pallet stack"),
    ("A1", 11.0, 853.0, 1.6, 1.2, 0, 1.6, "dumpster"),
    ("A1", 3.0, 874.0, 3.2, 2.0, 0, 1.6, "two concrete pipes"),
    ("A1", 6.0, 874.5, 2.6, 1.4, 0, 1.6, "insulation rolls on pallets"),
    ("A1", 0.8, 874.5, 1.2, 1.4, 0, 1.6, "pallet stack"),
    # A2: R2's east doors at u 0, R3's west doors at u 12
    ("A2", 2.1, 817.0, 3.4, 4.6, 0, 1.3, "move-out spill: sofa, mattress, boxes (crouch)"),
    ("A2", 6.4, 817.2, 4.8, 2.2, 0, 2.4, "removal van backed up to the unit, back doors open"),
    ("A2", 7.6, 839.0, 2.3, 4.4, 28, 1.85, "SUV with its boot open"),
    ("A2", 10.6, 839.5, 2.0, 1.6, 0, 1.6, "pallet stack"),
    ("A2", 1.0, 864.0, 1.8, 1.2, 0, 1.6, "dumpster"),
    ("A2", 3.3, 864.5, 2.9, 2.2, 0, 1.8, "scrap heap"),
    ("A2", 6.1, 864.0, 3.0, 2.0, 0, 1.6, "two concrete pipes"),
    # A3: R3's east doors at u 0, R4's west doors at u 12; the gate lane enters from the south
    ("A3", 6.0, 792.0, 4.0, 0.8, 0, 1.0, "water barriers across the gate lane (crouch)"),
    ("S", 1146.3, 772.5, 2.1, 4.6, 3, 1.6, "a car that died in the gate's exit lane"),
    ("S", 1143.5, 772.0, 2.0, 2.4, 0, 2.6, "the keypad kiosk on the gate island"),
    ("A3", 3.5, 806.0, 2.1, 4.6, -20, 1.6, "sedan, doors open"),
    ("A3", 0.85, 805.0, 1.6, 1.6, 0, 1.6, "pallet stack"),
    ("A3", 6.1, 807.0, 2.4, 1.4, 0, 1.6, "boxes stacked on a pallet truck"),
    ("A3", 8.0, 836.0, 2.8, 10.5, 14, 3.2, "moving truck, its ramp down"),
    ("A3", 11.2, 836.0, 1.4, 3.0, 0, 1.7, "wardrobes and boxes unloaded from it"),
    ("A3", 1.5, 848.5, 2.6, 1.8, 0, 1.7, "boxes and a shelving unit by the ajar unit"),
    ("A3", 2.0, 866.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    ("A3", 4.8, 866.0, 3.0, 1.6, 0, 1.7, "box stacks"),
    ("A3", 6.9, 866.5, 1.2, 2.3, 0, 1.4, "cable drum (crouch)"),
    # A4: R4's east doors at u 0, R5's west doors at u 12
    ("A4", 6.5, 812.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    ("A4", 9.9, 810.2, 4.0, 1.6, 0, 1.8, "hoarder's boxes stacked high"),
    ("A4", 11.0, 816.0, 1.8, 3.2, 0, 0.9, "hoarder's spill (crouch)"),
    ("A4", 1.05, 840.0, 2.0, 1.6, 0, 1.6, "pallet stack"),
    ("A4", 3.6, 840.5, 2.2, 4.6, -16, 1.6, "sedan, doors open"),
    ("A4", 6.4, 841.0, 1.2, 1.2, 0, 2.3, "IBC tanks two high"),
    ("A4", 6.4, 866.0, 3.8, 2.0, 0, 1.6, "two concrete pipes"),
    ("A4", 10.0, 866.5, 2.2, 4.8, -10, 2.4, "panel van"),
    # A5: R5's east doors at u 0, the block's west face at u 12 (walkway posts at u 10.4)
    ("A5", 5.4, 812.0, 1.8, 2.4, 0, 2.0, "gas-bottle cage"),
    ("A5", 8.0, 812.5, 2.2, 4.8, 15, 2.4, "panel van"),
    ("A5", 10.75, 812.0, 2.3, 2.0, 0, 1.6, "pallet stack, under the walkway"),
    ("A5", 1.85, 838.0, 3.2, 1.2, 0, 2.2, "drums and IBC tanks, two high"),
    ("A5", 5.4, 838.5, 2.3, 4.4, 30, 1.85, "SUV"),
    ("A5", 6.0, 864.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    ("A5", 8.7, 865.0, 3.0, 1.6, 0, 1.6, "pallet stacks"),
    ("N", 1178.6, 881.0, 2.6, 2.8, 0, 1.6, "pallet stack"),
    ("A5", 11.1, 866.0, 1.8, 8.0, 0, 3.6, "the external stair (steel)"),
    # E lane: the block's east face at u 0, the fence at u 10
    ("E", 7.6, 798.0, 3.2, 6.6, 0, 3.0, "the block's standby generator"),
    ("E", 4.7, 800.0, 1.6, 3.3, 0, 1.8, "its bunded fuel tank"),
    ("E", 1.0, 818.0, 1.4, 3.0, 0, 2.2, "condenser units two high on a frame"),
    ("E", 2.9, 818.5, 2.6, 1.6, 0, 1.6, "pallet stack"),
    ("E", 5.2, 818.0, 2.4, 2.2, 0, 1.8, "scrap heap"),
    ("E", 4.8, 840.0, 2.6, 1.6, 0, 1.6, "pallet stack"),
    ("E", 7.8, 840.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    ("E", 1.0, 856.0, 1.4, 3.0, 0, 2.2, "condenser units two high on a frame"),
    ("E", 2.95, 856.5, 2.6, 1.2, 0, 2.3, "IBC tanks two high"),
    ("E", 5.4, 856.0, 2.6, 2.0, 0, 1.6, "two concrete pipes"),
    ("E", 8.4, 878.0, 2.7, 6.2, 0, 2.8, "roll-off skip"),
    # the north lane (x given): row ends at y 878, the fence at y 890; the rear gate GR at x 1084-1090 and the
    # breach B3 at x 1180.5-1185.5 stay clear, as does the classic-car garage's door (R5's north end)
    ("N", 1103.0, 879.6, 2.0, 3.8, 0, 1.6, "pallet stacks"),
    ("N", 1103.0, 883.3, 6.2, 2.7, 0, 2.8, "roll-off skip"),
    ("N", 1122.0, 885.0, 6.2, 2.7, 0, 2.8, "roll-off skip"),
    ("N", 1122.0, 888.0, 2.0, 3.6, 0, 1.6, "pallet stack"),
    ("N", 1143.0, 879.9, 2.4, 3.6, 0, 1.6, "pallet stacks"),
    ("N", 1145.6, 883.4, 2.6, 2.6, 0, 1.8, "scrap heap"),
    ("N", 1162.0, 886.0, 6.2, 2.7, 0, 2.8, "roll-off skip of furniture"),
    ("N", 1162.0, 888.6, 2.0, 2.4, 0, 1.6, "pallet stack"),
    ("N", 1194.0, 880.0, 6.2, 2.7, 0, 2.8, "roll-off skip (skip yard)"),
    ("N", 1203.5, 873.0, 2.7, 6.2, 0, 2.8, "roll-off skip (skip yard)"),
    ("N", 1199.0, 882.8, 1.6, 2.4, 0, 1.6, "two dumpsters (skip yard)"),
    ("N", 1205.0, 883.0, 3.0, 2.2, 0, 0.9, "fly-tip heap (crouch)"),
    # the south apron (x given): the office and the vehicle canopy stand along the fence; the gate lane x 1141-1150
    ("S", 1085.2, 768.6, 2.8, 10.5, 0, 3.2, "box truck in RV bay 1 (stands in for the layout's camper)"),
    ("S", 1093.8, 767.0, 2.4, 5.3, 0, 1.9, "pickup in bay 2"),
    ("S", 1110.8, 767.0, 2.2, 4.8, 0, 2.4, "panel van in bay 4"),
    ("S", 1092.0, 782.0, 2.7, 6.2, 0, 2.8, "roll-off skip in the yard"),
    ("S", 1092.0, 776.6, 2.0, 2.6, 0, 1.6, "pallet stack"),
    ("S", 1118.0, 786.0, 2.3, 4.4, 0, 1.85, "SUV left in the yard"),
    ("S", 1127.4, 788.2, 2.6, 2.0, 0, 1.6, "pallet stack"),
    ("S", 1152.0, 777.2, 2.4, 4.4, 0, 1.6, "pallet of boxed moving kits for sale"),
    ("S", 1155.0, 781.0, 2.0, 3.2, 0, 1.6, "pallet stack"),
    ("S", 1172.0, 778.6, 3.6, 2.0, 0, 1.6, "two concrete pipes"),
    ("S", 1119.0, 791.0, 3.6, 2.0, 0, 1.6, "two concrete pipes"),
    ("S", 1160.0, 785.0, 4.6, 2.1, 4, 1.6, "sedan in the yard"),
    ("S", 1208.0, 772.0, 10.5, 2.8, 0, 3.2, "the layout's camper (a box truck stands in) in the SE corner"),
    ("S", 1178.0, 768.0, 2.3, 4.4, 70, 1.85, "SUV left by the fence"),
    ("S", 1179.2, 789.0, 4.0, 2.0, 0, 1.6, "two concrete pipes"),
    ("S", 1195.0, 797.2, 2.8, 10.5, 0, 3.2, "box truck backed up to the dock"),
]


def _cover():
    x0s = {a: x0 for a, x0, x1, w in AISLES}
    out, n = [], {}
    for aid, u, y, lx, ly, yaw, h, what in _STATIONS:
        x = u if aid in ("N", "S") else x0s[aid] + u
        n[aid] = n.get(aid, 0) + 1
        out.append((f"{aid}{n[aid]:02d}", x, y, lx, ly, yaw, h, "full" if h >= 1.5 else "crouch", what))
    return out


COVER = _cover()
LADDERS = [  # wall_ladder: (row, face, y) on a pilaster near each row end, alternating faces
    ("R1", "W", 801.2), ("R1", "E", 874.8), ("R2", "E", 801.2), ("R2", "W", 874.8), ("R3", "W", 801.2),
    ("R3", "E", 874.8), ("R4", "E", 801.2), ("R4", "W", 874.8), ("R5", "W", 801.2), ("R5", "E", 874.8),
    ("OF", "W", 768.0),
]

# ------------------------------------------------------------------ loot spots (the plan's; units add theirs)
# (where, (x, y), floor height above the yard, container (catalog id, or NEW), tier, note)
LOOT = [
    ("OF", (1135.0, 767.5), 0.0, "shop_counter", "L1", "reception: the till"),
    ("OF", (1121.4, 772.6), 1.2, "key_cabinet", "L3", "manager's office: the unit keys (they open the L4 units)"),
    ("OF", (1126.0, 771.5), 0.0, "floor_safe", "L3", "manager's office: a floor safe under the desk"),
    ("OF", (1121.6, 769.8), 0.0, "filing_cabinet_4", "L2", "manager's office: filing cabinets"),
    ("OF", (1123.0, 763.6), 0.0, "network_cabinet", "L2", "CCTV room: the recorder cabinet and a PC tower"),
    ("OF", (1128.0, 763.0), 0.0, "locker_bank", "L2", "staff room: lockers"),
    ("LB", (1200.0, 804.5), 1.2, "gang_box", "L2", "loading dock: a contractor's gang box"),
    ("LB", (1195.0, 793.0), 1.2, "duffel_bag", "L2", "the box truck's load bay"),
    ("H", (1203.5, 809.5), 0.0, "garage_cabinet", "L2", "goods-in hall: the maintenance cabinet"),
    ("H", (1198.0, 834.0), 7.2, "ammo_crate", "L2", "roof, by the HVAC units (exposed)"),
    ("R3", (1133.0, 846.0), 3.0, "backpack", "L2", "R3's roof: a lookout's pack (exposed)"),
    ("A1", (1103.5, 863.0), 0.6, "backpack", "L1", "the panel van's open back"),
    ("VC", (1093.8, 765.5), 0.9, "toolbox", "L1", "the pickup's bed"),
    ("A2", (1119.8, 866.0), 0.0, "dumpster", "L1", "dumpster"),
    ("SY", (1199.0, 884.0), 0.0, "dumpster", "L1", "skip-yard dumpster"),
]
LOOT_TABLES = dict(L1="storage_common", L2="storage_household", L3="storage_valuable", L4="storage_locked")
# perches: (name, x, y, eye height above the yard)
PERCHES = [
    ("block roof", 1190.2, 834.0, 7.2 + 1.6), ("walkway", 1188.0, 834.0, 3.6 + 1.6),
    ("loading-bay canopy", 1197.0, 791.0, 5.0 + 1.6), ("R3 roof", 1133.0, 838.0, 3.0 + 1.6),
    ("R5 roof", 1173.0, 838.0, 3.0 + 1.6), ("office roof", 1130.0, 773.0, 3.6 + 1.6),
    ("vehicle canopy", 1098.0, 773.5, 4.2 + 1.6),
    ("south bank (outside)", 1143.0, 746.0, OUTSIDE_SOUTH_Z - YARD_Z + 1.6),
]
CHEST = 1.3


# ------------------------------------------------------------------ geometry helpers
def obox(cx, cy, lx, ly, yaw):
    a = math.radians(yaw)
    d = np.array([math.cos(a), math.sin(a)])
    n = np.array([-d[1], d[0]])
    c = np.array([cx, cy])
    return np.array([c + d * lx / 2 + n * ly / 2, c - d * lx / 2 + n * ly / 2, c - d * lx / 2 - n * ly / 2,
                     c + d * lx / 2 - n * ly / 2])


def blocks():
    """Sight blockers (2.5-D): polygon, z bottom, z top above the yard. Rows, buildings, slabs, cover."""
    out = []
    for rid, x0, breeze in ROWS:
        segs = [(ROW_Y0, ROW_Y1)]
        if breeze is not None:              # the breezeway: open below 2.6, roof above
            yb0 = SIDE_Y0 + PITCH * breeze
            segs = [(ROW_Y0, yb0), (yb0 + PITCH, ROW_Y1)]
            out.append((np.array([[x0, yb0], [x0 + ROW_W, yb0], [x0 + ROW_W, yb0 + PITCH], [x0, yb0 + PITCH]]),
                        2.6, ROW_ROOF + 0.15, rid))
        for ya, yb in segs:
            out.append((np.array([[x0, ya], [x0 + ROW_W, ya], [x0 + ROW_W, yb], [x0, yb]]), 0.0, ROW_ROOF + 0.15, rid))
    for s in STRUCTURES:
        x0, y0, x1, y1 = s["at"]
        poly = np.array([[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
        if s["kind"] == "slab":
            out.append((poly, s["z0"], s["h"], s["id"]))
        elif s["id"] in ("H", "OF"):
            out.append((poly, 0.0, s["h"], s["id"]))
    for c in COVER:
        cid, cx, cy, lx, ly, yaw, h, kind, what = c
        out.append((obox(cx, cy, lx, ly, yaw), 0.0, h, cid))
    return out


def inside(poly, x, y):
    """Point-in-convex-polygon for arrays x, y (polygon counter-clockwise or clockwise)."""
    n = len(poly)
    s_all = []
    for k in range(n):
        a, b = poly[k], poly[(k + 1) % n]
        s_all.append((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]))
    s_all = np.array(s_all)
    return np.all(s_all >= 0, axis=0) | np.all(s_all <= 0, axis=0)


def viewshed(px, py, eye, grid_step=1.0, own=None):
    """Fraction of the site's open ground (cells not inside a building or a row) a standing player's chest (1.3)
    is visible from eye height `eye` at (px, py). Returns the visible mask and the open mask on the grid."""
    xs = np.arange(X0 + 0.5, X1, grid_step)
    ys = np.arange(Y0 + 0.5, Y1, grid_step)
    gx, gy = np.meshgrid(xs, ys)
    B = blocks()
    open_ = np.ones(gx.shape, bool)
    for poly, z0, z1, bid in B:
        if (bid.startswith("R") and z0 < 0.5) or bid in ("H", "OF"):     # rows and buildings are not open ground
            open_ &= ~inside(poly, gx, gy)
    vis = open_.copy()
    T = np.linspace(0.01, 0.99, 160)
    for poly, z0, z1, bid in B:
        if own is not None and bid == own:
            continue
        if inside(poly, np.array([px]), np.array([py]))[0]:
            continue                       # the perch's own building or slab
        bx0, by0 = poly.min(0)
        bx1, by1 = poly.max(0)
        for t in T:
            x = px + (gx - px) * t
            y = py + (gy - py) * t
            z = eye + (CHEST - eye) * t
            cand = vis & (x >= bx0) & (x <= bx1) & (y >= by0) & (y <= by1) & (z >= z0) & (z <= z1)
            if cand.any():
                hit = np.zeros_like(cand)
                hit[cand] = inside(poly, x[cand], y[cand])
                vis &= ~hit
    return gx, gy, vis, open_


def aisle_runs(x0, x1, step=0.25):
    """For lines parallel to the aisle (N-S, fence to fence) at offsets across it: the longest run at chest height
    between full-height blockers (cover >= 1.5 m, rows, buildings). Returns (offsets, max runs)."""
    B = [(poly, z0, z1, bid) for poly, z0, z1, bid in blocks() if z0 <= CHEST <= z1]
    offs = np.arange(x0 + 0.4, x1 - 0.4 + 1e-6, step)
    ys = np.arange(Y0 + 0.5, Y1 - 0.5, 0.25)
    best = []
    for x in offs:
        blocked = np.zeros(len(ys), bool)
        for poly, z0, z1, bid in B:
            if poly[:, 0].min() <= x <= poly[:, 0].max():
                blocked |= inside(poly, np.full(len(ys), x), ys)
        run, mx = 0.0, 0.0
        for b in blocked:
            run = 0.0 if b else run + 0.25
            mx = max(mx, run)
        best.append(mx)
    return offs, band(np.array(best))


def band(best, k=3):
    """The run a band k offsets wide (0.75 m) keeps: the least of k neighbours, so a sliver between two pieces of
    cover (a line only one exact spot sees down) does not count as a lane."""
    return np.array([best[max(0, i - k + 1):i + 1].min() if i >= k - 1 else best[:k].min() for i in range(len(best))])


def ew_runs(y0, y1, step=0.25):
    B = [(poly, z0, z1, bid) for poly, z0, z1, bid in blocks() if z0 <= CHEST <= z1]
    offs = np.arange(y0 + 0.4, y1 - 0.4 + 1e-6, step)
    xs = np.arange(X0 + 0.5, X1 - 0.5, 0.25)
    best = []
    for y in offs:
        blocked = np.zeros(len(xs), bool)
        for poly, z0, z1, bid in B:
            if poly[:, 1].min() <= y <= poly[:, 1].max():
                blocked |= inside(poly, xs, np.full(len(xs), y))
        run, mx = 0.0, 0.0
        for b in blocked:
            run = 0.0 if b else run + 0.25
            mx = max(mx, run)
        best.append(mx)
    return offs, band(np.array(best))


# ------------------------------------------------------------------ the plan
def main():
    units = row_units()
    rep = []
    # travel: spawn zone centres and the nearby POIs to the entries (straight line, sprint)
    entries = {g["id"]: np.array(g["at"]) for g in GATES}
    origins = []
    for s in L["spawns"]:
        if s["side"].startswith("E"):
            r = s["rect"]
            origins.append((f"{s['id']} {s['name']}", np.array([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2])))
    poi = {p["id"]: p for p in L["pois"]}
    origins.append(("Gas Station", np.array(poi["GAS"]["node"])))
    origins.append(("O1 Overpass", np.array(L["crossings"]["O1"]["at"])))
    origins.append(("U1 east mouth", np.array([1140.0, 562.0])))
    travel = []
    for name, c in origins:
        d = {k: float(np.linalg.norm(v - c)) for k, v in entries.items()}
        k = min(d, key=d.get)
        travel.append((name, k, d[k], d[k] / SPRINT, d))
    # aisle runs
    runs = {}
    for aid, ax0, ax1, what in AISLES:
        offs, best = aisle_runs(ax0, ax1)
        runs[aid] = (float(best.max()), float((best > 45.0).mean()), float(np.median(best)))
    for nm, ya, yb in (("north lane", ROW_Y1, Y1), ("south apron", Y0, ROW_Y0)):
        offs, best = ew_runs(ya, yb)
        runs[nm] = (float(best.max()), float((best > 45.0).mean()), float(np.median(best)))
    # viewsheds
    sheds = {}
    for name, x, y, eye in PERCHES:
        own = {"block roof": "H", "walkway": "H", "R3 roof": "R3", "R5 roof": "R5", "office roof": "OF",
               "vehicle canopy": "VC", "loading-bay canopy": "LB"}.get(name)
        gx, gy, vis, open_ = viewshed(x, y, eye, own=own)
        sheds[name] = (gx, gy, vis, open_)
    # ------------------------------------------------------------------ figure 1: the site plan
    fig = plt.figure(figsize=(19, 14.5), dpi=100)
    ax = fig.add_axes([0.03, 0.04, 0.72, 0.92])
    ax.set_facecolor("#e3e8d6")
    VX0, VX1, VY0, VY1 = 1040, 1252, 728, 922
    for f in L["forests"]:
        if f["id"] in ("NE_WOOD", "COPSE_NE", "EAST_WOODS"):
            ax.add_patch(Polygon(f["poly"], closed=True, fc="#b9cba0", ec="#8aa070", lw=0.8, zorder=1))
    hl = np.array(L["highway"]["line"])
    ax.plot(hl[:, 0], hl[:, 1], color="#9a9a9a", lw=30, alpha=0.5, solid_capstyle="butt", zorder=1)
    ax.text(1047, 812, "highway\n(cutting, -6 m)", fontsize=8, color="#555", rotation=62, zorder=2)
    for r in L["roads"]:
        if r["id"] in ("STORAGE_RD", "FOREST_TRACK", "FP_NE", "FD_EAST"):
            P = np.array(r["line"])
            ax.plot(P[:, 0], P[:, 1], color="#bdb7a8" if r["kind"] not in ("cover", "field") else "#a8b48e",
                    lw=max(1.5, r["width"] * 2.0), solid_capstyle="butt", zorder=2)
    ax.text(1151, 744, "storage road (Old Road, U1, gas station)", fontsize=8, color="#555", zorder=3)
    ax.text(1041, 900, "Forest Track\n(O1, C1)", fontsize=8, color="#555", zorder=3)
    ax.text(1101, 912, "NE woods path (S4)", fontsize=8, color="#555", zorder=3)
    ax.text(1224, 733, "field path", fontsize=8, color="#555", zorder=3)
    ax.text(1218, 900, "NE woods", fontsize=8, color="#5f7550", zorder=3)
    ax.text(1056, 864, "NE\ncopse", fontsize=8, color="#5f7550", zorder=3)
    ax.text(1219, 805, "the bank drops\n~2 m to the\neast field", fontsize=7, color="#555", zorder=3)
    ax.text(1150, 896, "the bank drops ~2.5 m to the north", fontsize=7, color="#555", zorder=3)
    ax.text(1180, 753, "the ground rises ~1.8 m\nto the south (a bank that\nsees over the fence)", fontsize=7,
            color="#555", zorder=3)
    ax.add_patch(Rectangle((X0, Y0), X1 - X0, Y1 - Y0, fc="#c9c7c1", ec="none", zorder=2))
    state_col = dict(closed="#2f6b62", ajar="#e08a1e", half="#9bc53d", up="#1fa34a", locked="#c0392b",
                     looted="#8d8d8d")
    for rid, x0, breeze in ROWS:
        ax.add_patch(Rectangle((x0, ROW_Y0), ROW_W, ROW_Y1 - ROW_Y0, fc="#b7ad9c", ec="#4b4339", lw=1.0, zorder=5))
        ax.plot([x0 + ROW_W / 2] * 2, [ROW_Y0 + 0.3, ROW_Y1 - 0.3], color="#8e8576", lw=0.6, zorder=6)
        ax.text(x0 + ROW_W / 2, 838.0 if rid != "R4" else 842.0, rid, ha="center", va="center", fontsize=11,
                weight="bold", color="#2b2620", zorder=9)
        if breeze is not None:
            yb0 = SIDE_Y0 + PITCH * breeze
            ax.add_patch(Rectangle((x0, yb0), ROW_W, PITCH, fc="#e3ddcf", ec="#4b4339", lw=0.8, ls="--", zorder=6))
            ax.text(x0 + ROW_W / 2, yb0 + PITCH / 2, "breezeway", ha="center", va="center", fontsize=6, zorder=9)
    tags = {}
    n_open, n_lock = 0, 0
    for u in units:
        if u["state"] in ("up", "half"):
            n_open += 1
            tags[u["id"]] = f"O{n_open}"
        elif u["state"] == "locked":
            n_lock += 1
            tags[u["id"]] = f"K{n_lock}"
    for u in units:
        dx, dy = u["door"]
        c = state_col[u["state"]]
        big = u["state"] != "closed"
        if u["face"] in ("W", "E"):
            sgn = -1 if u["face"] == "W" else 1
            ax.plot([dx + sgn * 0.15, dx + sgn * (1.0 if big else 0.45)], [dy, dy], color=c,
                    lw=3.6 if big else 1.4, solid_capstyle="butt", zorder=7)
        else:
            sgn = -1 if u["face"] == "S" else 1
            ax.plot([dx - 2.3, dx + 2.3], [dy + sgn * 0.5] * 2, color=c, lw=3.6 if big else 1.6,
                    solid_capstyle="butt", zorder=7)
        if u["id"] in tags:
            ax.plot(*u["centre"], marker="o", ms=6, color={"L4": "#c0392b", "L3": "#1b5e20"}.get(u["tier"], "#e67e22"),
                    mec="#222", mew=0.6, zorder=13)
            ax.text(u["centre"][0], u["centre"][1] + 1.3, tags[u["id"]], ha="center", fontsize=7.5, weight="bold",
                    color="#111", zorder=14)
    for s in STRUCTURES:
        x0, y0, x1, y1 = s["at"]
        if s["kind"] == "slab":
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="none", ec="#5a4f8a", lw=1.2, hatch="////",
                                   zorder=8))
            ax.text(x0 + 0.8, y1 + 0.6, f"{s['id']} canopy +{s['h']:.1f}", fontsize=7.5, color="#3d346a",
                    weight="bold", zorder=10)
        elif s["id"] == "SY":
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="none", ec="#6b6b6b", lw=0.8, ls=":", zorder=4))
            ax.text(x0 + 0.5, y1 - 2.2, "SY skip yard", fontsize=7, color="#444", zorder=10)
        elif s["id"] in ("WK", "ST"):
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#d8b23a" if s["id"] == "WK" else "#c9971f",
                                   ec="#5b4a14", lw=0.6, zorder=8))
        elif s["id"] == "GI":
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#999", ec="#333", lw=0.6, zorder=8))
        else:
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#8f8577", ec="#3b362f", lw=1.2, zorder=6))
            lab = {"H": "H  two-storey block, roof +7.2", "OF": "OF office\nroof +3.6"}[s["id"]]
            ax.text((x0 + x1) / 2, (y0 + y1) / 2, lab, ha="center", va="center", fontsize=9, color="white",
                    weight="bold", zorder=9, rotation=90 if s["id"] == "H" else 0)
    ax.text(1186.9, 866, "stair", fontsize=6.5, color="#5b4a14", ha="right", rotation=90, va="center", zorder=10)
    ax.text(1186.9, 846, "walkway +3.6", fontsize=6.5, color="#5b4a14", ha="right", rotation=90, zorder=10)
    ax.add_patch(Rectangle((1189.0, 802.5), 18.0, 3.5, fc="#a59a87", ec="#3b362f", lw=0.8, zorder=7))
    ax.text(1199.0, 803.4, "dock +1.2", fontsize=6.5, color="#222", zorder=10)
    for c in COVER:
        cid, cx, cy, lx, ly, yaw, h, kind, what = c
        ax.add_patch(Polygon(obox(cx, cy, lx, ly, yaw), closed=True, fc="#c0392b" if kind == "full" else "#e67e22",
                             ec="#2b1d14", lw=0.5, zorder=9))
    rowx = {rid: x0 for rid, x0, _ in ROWS}
    for rid, face, y in LADDERS:
        x = 1121.0 - 0.45 if rid == "OF" else (rowx[rid] - 0.45 if face == "W" else rowx[rid] + ROW_W + 0.45)
        ax.plot(x, y, marker="s", ms=5, color="#111", zorder=12)
    fence = np.array([[X0, Y0], [X1, Y0], [X1, Y1], [X0, Y1], [X0, Y0]])
    ax.plot(fence[:, 0], fence[:, 1], color="#3f6b4a", lw=2.6, zorder=10)
    for g_ in GATES:
        x, y = g_["at"]
        horiz = y in (Y0, Y1)
        dx, dy = (g_["w"] / 2, 0) if horiz else (0, g_["w"] / 2)
        ax.plot([x - dx, x + dx], [y - dy, y + dy], color="#c9c7c1", lw=3.6, zorder=11)
        col = "#1f78b4" if g_["kind"] == "gate" else "#e31a1c"
        ax.plot(x, y, marker="s" if g_["kind"] == "gate" else "X", ms=12, color=col, mec="white", zorder=12)
        off = dict(K8=(2.5, -5.5), GR=(-3.0, 2.8), B1=(1.5, 2.5), B2=(-6.5, 2.5), B3=(1.5, 2.5))[g_["id"]]
        ax.text(x + off[0], y + off[1], g_["id"], fontsize=10, color=col, weight="bold", zorder=12)
    for where, at, dz, cont, tier, note in LOOT:
        ax.plot(*at, marker="o", ms=6, color={"L1": "#f1c40f", "L2": "#e67e22", "L3": "#1b5e20"}[tier],
                mec="#222", mew=0.6, zorder=13)
    for bu in BLOCK_UNITS:
        if bu["tier"]:
            ax.plot(*bu["at"], marker="o", ms=6, color={"L4": "#c0392b", "L3": "#1b5e20"}[bu["tier"]], mec="#222",
                    mew=0.6, zorder=13)
    for u in units:
        if u["state"] in ("ajar", "looted") and u["tier"]:
            ax.plot(*u["door"], marker="o", ms=5.5, color={"L1": "#f1c40f", "L2": "#e67e22"}[u["tier"]],
                    mec="#222", mew=0.6, zorder=13)
    for name, x, y, eye in PERCHES[:-1]:
        ax.plot(x, y, marker="^", ms=9, color="#6a3d9a", mec="white", zorder=14)
    lab_at = {"S4 NE Woods": (1150, 918), "S5 East Field": (1196, 738), "Gas Station": (1152, 731),
              "O1 Overpass": (1041, 912)}
    for name, k, dist, sec, d in travel:
        key = next((kk for kk in lab_at if name.startswith(kk)), None)
        if key is None:
            continue
        t = entries[k]
        src = dict((n, c) for n, c in origins)[name]
        v = (t - src) / np.linalg.norm(t - src)
        a0 = t - v * 26
        ax.annotate("", xy=t - v * 3, xytext=a0, arrowprops=dict(arrowstyle="-|>", color="#333", lw=1.8, ls="--"),
                    zorder=12)
        lx_, ly_ = lab_at[key]
        ax.text(lx_, ly_, f"{key} -> {k}: {dist:.0f} m, {sec:.0f} s", fontsize=8, color="#222", zorder=12,
                bbox=dict(fc="white", ec="none", alpha=0.7, pad=1.0))
    for aid, ax0, ax1, what in AISLES:
        for yy in (800.5, 873.0):
            ax.text((ax0 + ax1) / 2, yy if aid not in ("W", "E") else yy + 25 * (1 if yy < 820 else -1), aid,
                    ha="center", fontsize=9, color="#444", weight="bold", zorder=9)
    ax.text(1100, 795.5, "south apron", fontsize=8, color="#444", zorder=9)
    ax.text(1128, 884.4, "north lane", fontsize=8, color="#444", zorder=9)
    sx, sy = VX0 + 6, VY0 + 6
    ax.plot([sx, sx + 50], [sy, sy], color="black", lw=4, solid_capstyle="butt", zorder=15)
    for k in range(6):
        ax.plot([sx + 10 * k] * 2, [sy - 2, sy + 2], color="black", lw=1, zorder=15)
    ax.text(sx + 25, sy + 3, "50 m", ha="center", fontsize=10, zorder=15)
    ax.annotate("N", xy=(1246, 790), xytext=(1246, 772), ha="center", fontsize=13, weight="bold",
                arrowprops=dict(arrowstyle="-|>", color="black"), zorder=15)
    handles = [
        Line2D([], [], color="#3f6b4a", lw=2.6, label="2.4 m palisade fence (collision stops at its top)"),
        Line2D([], [], marker="s", color="#1f78b4", ls="", ms=9, label="gate"),
        Line2D([], [], marker="X", color="#e31a1c", ls="", ms=9, label="breach"),
        Line2D([], [], color=state_col["closed"], lw=1.4, label="unit door, closed and padlocked (decor)"),
        Line2D([], [], color=state_col["up"], lw=3.6, label="door up: open unit O#, walk in (L3)"),
        Line2D([], [], color=state_col["half"], lw=3.6, label="door half up, 1.35 m: crouch or slide in (L3)"),
        Line2D([], [], color=state_col["ajar"], lw=3.6, label="door ajar 0.5 m (catalog prop):\na bag pulled out under it, or decor"),
        Line2D([], [], color=state_col["locked"], lw=3.6, label="locked unit K#, L4 (key or crowbar later)"),
        Line2D([], [], color=state_col["looted"], lw=3.6, label="looted: up and emptied (cover, a pocket)"),
        Rectangle((0, 0), 1, 1, fc="#c0392b", ec="#2b1d14", label="cover, standing (1.5 m or more)"),
        Rectangle((0, 0), 1, 1, fc="#e67e22", ec="#2b1d14", label="cover, crouch (0.9-1.4 m)"),
        Line2D([], [], marker="s", color="#111", ls="", ms=5, label="roof ladder (catalog wall_ladder)"),
        Rectangle((0, 0), 1, 1, fc="#d8b23a", ec="#5b4a14", label="upper walkway +3.6 and its stair"),
        Rectangle((0, 0), 1, 1, fc="none", ec="#5a4f8a", hatch="////", label="canopy (a walkable roof)"),
        Line2D([], [], marker="^", color="#6a3d9a", ls="", ms=9, label="perch"),
        Line2D([], [], marker="o", color="#1b5e20", ls="", ms=6, label="loot L3"),
        Line2D([], [], marker="o", color="#c0392b", ls="", ms=6, label="loot L4 (locked)"),
        Line2D([], [], marker="o", color="#e67e22", ls="", ms=6, label="loot L2"),
        Line2D([], [], marker="o", color="#f1c40f", ls="", ms=6, label="loot L1"),
    ]
    ax.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=8.5, framealpha=0.95)
    ax.set_xlim(VX0, VX1)
    ax.set_ylim(VY0, VY1)
    ax.set_aspect("equal")
    ax.grid(color="white", lw=0.4, alpha=0.5)
    ax.set_title("Self-storage (L3, locked units L4): phase-A site plan. Design metres, x east, y north; the yard "
                 "is the terrain pad at z 3.5", fontsize=12)
    tx = fig.add_axes([0.765, 0.04, 0.22, 0.36])
    tx.axis("off")
    lines = ["Open units (O) and locked units (K):"]
    for u in units:
        if u["id"] in tags:
            lines.append(f"{tags[u['id']]}  {u['id']}  {u['state']:6s} {u['theme'].split(':')[0][:34]}")
    for bu in BLOCK_UNITS:
        if bu["state"] in ("half", "locked"):
            lines.append(f"H   {bu['id']:8s} {bu['state']:6s} {bu['theme'].split(':')[0][:22]} ({bu['floor']})")
    tx.text(0.0, 1.0, "\n".join(lines), va="top", fontsize=8, family="monospace")
    fig.savefig(os.path.join(HERE, "plan.png"))
    plt.close(fig)
    # ------------------------------------------------------------------ figure 2: the block's floors, viewsheds
    fig = plt.figure(figsize=(19, 12), dpi=100)
    gs = GridSpec(2, 4, width_ratios=[0.62, 0.62, 1, 1], wspace=0.06, hspace=0.12)
    for k, (floor, title) in enumerate((("ground", "H ground floor (0)"), ("upper", "H upper floor (+3.6)"))):
        a2 = fig.add_subplot(gs[:, k])
        block_floor(a2, floor)
        a2.set_title(title, fontsize=11)
    for k, name in enumerate(("block roof", "R3 roof", "south bank (outside)", "loading-bay canopy")):
        a3 = fig.add_subplot(gs[k // 2, 2 + k % 2])
        gx, gy, vis, open_ = sheds[name]
        rgb = np.zeros(gx.shape + (3,))
        rgb[...] = (0.86, 0.88, 0.80)
        rgb[open_ & vis] = (0.85, 0.25, 0.20)
        rgb[~open_] = (0.42, 0.39, 0.35)
        a3.imshow(rgb, origin="lower", extent=(X0, X1, Y0, Y1), interpolation="nearest")
        for c in COVER:
            a3.add_patch(Polygon(obox(*c[1:6]), closed=True, fc="#222", ec="none"))
        p = next(p for p in PERCHES if p[0] == name)
        a3.plot(p[1], p[2], marker="^", ms=11, color="#6a3d9a", mec="white", clip_on=False)
        share = vis[open_].mean() * 100
        a3.set_title(f"{name}, eye {p[3]:.1f} m: sees {share:.0f} % of the open ground (red)", fontsize=10)
        a3.set_xlim(X0 - 2, X1 + 2)
        a3.set_ylim(Y0 - (18 if name.startswith("south") else 2), Y1 + 2)
        a3.set_aspect("equal")
        a3.set_xticks([])
        a3.set_yticks([])
    fig.suptitle("Self-storage: the two-storey block's floors (plan level) and what four perches see of a standing "
                 "player's chest (2.5-D, the site's buildings and standing cover)", fontsize=12)
    fig.savefig(os.path.join(HERE, "plan_details.png"), bbox_inches="tight")
    plt.close(fig)
    # ------------------------------------------------------------------ data out
    spots = []
    for k, (where, at, dz, cont, tier, note) in enumerate(LOOT):
        spots.append(dict(id=f"storage_loot_{k:02d}", where=where, at=at, z=dz, container=cont, tier=tier,
                          table=LOOT_TABLES[tier], locked=False, note=note))
    for u in units:
        if u["tier"]:
            spots.append(dict(id=f"storage_loot_{u['id']}", where=u["row"], at=u["centre"] if u["state"] in (
                "up", "half", "locked", "looted") else u["door"], z=0.0, container=None, tier=u["tier"],
                table=LOOT_TABLES[u["tier"]], locked=u["state"] == "locked", note=f"{u['state']}: {u['theme']}"))
    for bu in BLOCK_UNITS:
        if bu["tier"]:
            spots.append(dict(id=f"storage_loot_{bu['id']}", where="H", at=bu["at"], z=FLOORS_H[bu["floor"]],
                              container=None, tier=bu["tier"], table=LOOT_TABLES[bu["tier"]],
                              locked=bu["state"] == "locked", note=f"{bu['state']}: {bu['theme']}"))
    out = dict(
        about="The self-storage site's phase-A plan (plan.py writes this file). Design metres: x east, y north, z up "
              "from the storage yard (terrain pad z 3.5). Phase B builds the site from it.",
        site=SITE, yard_z=YARD_Z,
        door_raise=dict(closed=0.0, locked=0.0, ajar=0.5, half=1.35, up=2.45, looted=2.45),
        rows=dict(y0=ROW_Y0, y1=ROW_Y1, width=ROW_W, roof=ROW_ROOF, end_depth=END_DEPTH, side_y0=SIDE_Y0,
                  side_y1=SIDE_Y1, pitch=PITCH, per_face=N_SIDE, unit_depth=UNIT_DEPTH,
                  rows=[dict(id=r, x0=x0, breezeway=b) for r, x0, b in ROWS]),
        aisles=[dict(id=a, x0=x0, x1=x1, what=w) for a, x0, x1, w in AISLES],
        units=units, block_units=BLOCK_UNITS, structures=STRUCTURES, gates=GATES,
        cover=[dict(id=c[0], at=(c[1], c[2]), size=(c[3], c[4]), yaw=c[5], h=c[6], kind=c[7], what=c[8]) for c in COVER],
        ladders=[dict(row=r, face=f, y=y) for r, f, y in LADDERS],
        loot=spots, perches=[dict(name=n, at=(x, y), eye=e) for n, x, y, e in PERCHES],
    )
    with open(os.path.join(HERE, "plan.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    # ------------------------------------------------------------------ report
    from collections import Counter
    print("UNITS", len(units), Counter(u["state"] for u in units))
    print("LOOT spots", len(spots), Counter(s["tier"] for s in spots))
    print("TRAVEL (straight line, sprint 7.0 m/s) to the nearest entry")
    for name, k, dist, sec, d in sorted(travel, key=lambda t: t[2]):
        print(f"  {name} -> {k}: {dist:.0f} m, {sec:.0f} s   (" +
              ", ".join(f"{e} {v:.0f}" for e, v in sorted(d.items(), key=lambda t: t[1])) + ")")
    print("AISLE RUNS (chest height, fence to fence; longest, share of the width with a run > 45 m, median)")
    for k, (mx, share, med) in runs.items():
        print(f"  {k}: longest {mx:.0f} m, > 45 m on {share * 100:.0f} % of the width, median {med:.0f} m")
    print("VIEWSHEDS (share of the open ground seen at chest height)")
    for name, (gx, gy, vis, open_) in sheds.items():
        areas = {}
        for aid, ax0, ax1, what in AISLES:
            m = open_ & (gx > ax0) & (gx < ax1) & (gy > ROW_Y0) & (gy < ROW_Y1)
            areas[aid] = vis[m].mean() * 100 if m.any() else 0
        print(f"  {name}: {vis[open_].mean() * 100:.0f} % (" + ", ".join(f"{a} {v:.0f}" for a, v in areas.items())
              + ")")


def block_floor(a, floor):
    """The two-storey block's floor plan (plan level; phase B lays out the cells)."""
    x0, y0, x1, y1 = 1189.0, 806.0, 1207.0, 862.0
    a.set_facecolor("#efeee9")
    a.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#ddd8cc", ec="#3b362f", lw=1.6))
    unit_c = "#b7ad9c"

    def cells(xa, xb, ya, yb, pitch, door_side, col=unit_c):
        y = ya
        while y + pitch <= yb + 1e-6:
            a.add_patch(Rectangle((xa, y), xb - xa, pitch, fc=col, ec="#6b6358", lw=0.5))
            dx = xa if door_side == "W" else xb
            a.plot([dx, dx], [y + 0.4, y + pitch - 0.4], color="#2f6b62", lw=2.0)
            y += pitch

    if floor == "ground":
        a.add_patch(Rectangle((x0, y0), x1 - x0, 10.0, fc="#cfc8b8", ec="#6b6358", lw=0.8))
        a.text(1198, 812.5, "goods-in hall", ha="center", fontsize=7.5)
        a.add_patch(Rectangle((x0 + 0.2, y0 + 0.2), 3.0, 6.0, fc="#d8b23a", ec="#5b4a14", lw=0.6))
        a.text(x0 + 1.7, y0 + 3.2, "stair\nup", ha="center", va="center", fontsize=6.5)
        a.add_patch(Rectangle((x1 - 3.4, y0 + 6.4), 3.2, 3.4, fc="#888", ec="#333", lw=0.6))
        a.text(x1 - 1.8, y0 + 8.1, "lift", ha="center", va="center", fontsize=6.5, color="white")
        for dxm in (1193.0, 1202.0):
            a.plot([dxm - 1.75, dxm + 1.75], [y0, y0], color="#2f6b62", lw=3.5)
        a.text(1197.5, y0 - 1.6, "dock doors (one stuck at 2.4 m)", ha="center", fontsize=6.5)
        cells(x0, x0 + 3.9, 816.0, 836.8, 3.2, "W")
        cells(x0, x0 + 3.9, 840.6, 862.0, 3.2, "W")
        cells(x0 + 3.9, 1196.8, 816.0, 836.8, 2.4, "E", "#c9c0ae")
        cells(x0 + 3.9, 1196.8, 840.6, 862.0, 2.4, "E", "#c9c0ae")
        cells(1199.2, 1203.1, 816.0, 836.8, 2.4, "W", "#c9c0ae")
        cells(1199.2, 1203.1, 840.6, 862.0, 2.4, "W", "#c9c0ae")
        cells(1203.1, x1, 816.0, 836.8, 3.2, "E")
        cells(1203.1, x1, 840.6, 862.0, 3.2, "E")
        a.add_patch(Rectangle((1196.8, 816.0), 2.4, 46.0, fc="#f4f1ea", ec="none"))
        a.add_patch(Rectangle((x0 + 3.9, 836.8), 1203.1 - x0 - 3.9, 3.8, fc="#f4f1ea", ec="none"))
        for xd, yd, nm in ((x0, 838.7, "W door"), (x1, 838.7, "E door"), (1198.0, y1, "N door")):
            a.plot(xd, yd, marker="D", ms=6, color="#1f78b4")
            a.text(xd + (0.6 if xd < 1198 else -0.6), yd + 0.8, nm, fontsize=6.5,
                   ha="left" if xd < 1198 else "right", color="#1f78b4")
        a.text(1198.0, 828, "corridor", rotation=90, ha="center", va="center", fontsize=7)
        a.text(1191.0, 864.5, "drive-up units off A5\n(west) and the east lane", fontsize=6.5)
    else:
        a.add_patch(Rectangle((x0 - 1.8, y0), 1.8, y1 - y0, fc="#d8b23a", ec="#5b4a14", lw=0.6))
        a.add_patch(Rectangle((x0 - 1.8, y1), 1.8, 8.0, fc="#c9971f", ec="#5b4a14", lw=0.6))
        a.text(x0 - 0.9, 866, "ext.\nstair\ndown", ha="center", va="center", fontsize=6)
        a.text(x0 - 0.9, 834, "walkway +3.6", rotation=90, ha="center", va="center", fontsize=7)
        a.add_patch(Rectangle((x0 + 0.2, y0 + 0.2), 3.0, 6.0, fc="#d8b23a", ec="#5b4a14", lw=0.6))
        a.text(x0 + 1.7, y0 + 3.2, "stair\ndown", ha="center", va="center", fontsize=6.5)
        a.add_patch(Rectangle((x1 - 3.4, y0 + 6.4), 3.2, 3.4, fc="#888", ec="#333", lw=0.6))
        cells(x0, x0 + 4.0, 812.4, 836.8, 3.2, "W")
        cells(x0, x0 + 4.0, 840.6, 859.8, 3.2, "W")
        cells(x0 + 4.0, 1196.8, 812.4, 836.8, 2.4, "E", "#c9c0ae")
        cells(x0 + 4.0, 1196.8, 840.6, 859.8, 2.4, "E", "#c9c0ae")
        cells(1199.2, x1, 812.4, 836.8, 3.2, "W")
        cells(1199.2, x1, 840.6, 862.0, 3.2, "W")
        a.add_patch(Rectangle((1196.8, 806.4), 2.4, 55.6, fc="#f4f1ea", ec="none"))
        a.add_patch(Rectangle((x0, 836.8), 1196.8 - x0, 3.8, fc="#f4f1ea", ec="none"))
        a.add_patch(Rectangle((x0, 859.8), 1196.8 - x0, 2.2, fc="#f4f1ea", ec="none"))
        for xd, yd, nm in ((x0, 838.7, "fire door"), (x0, 860.9, "fire door")):
            a.plot(xd, yd, marker="D", ms=6, color="#1f78b4")
            a.text(xd + 0.6, yd + 0.6, nm, fontsize=6.5, color="#1f78b4")
        a.plot(1198.0, 857.5, marker="s", ms=6, color="#111")
        a.text(1198.6, 856.0, "roof\nhatch", fontsize=6.5)
        a.text(1198.0, 826, "corridor", rotation=90, ha="center", va="center", fontsize=7)
        a.text(x1 - 4, 864.5, "deep units\n(east)", fontsize=6.5)
    for bu in BLOCK_UNITS:
        if bu["floor"] == floor:
            col = dict(half="#9bc53d", locked="#c0392b", looted="#8d8d8d", up="#1fa34a")[bu["state"]]
            a.plot(*bu["at"], marker="o", ms=7, color=col, mec="#222")
            a.text(bu["at"][0] + 0.6, bu["at"][1] + 0.5, bu["id"], fontsize=6)
    a.set_xlim(1185.0, 1210.0)
    a.set_ylim(803.0, 871.0)
    a.set_aspect("equal")
    a.set_xticks([])
    a.set_yticks([])


if __name__ == "__main__":
    main()
