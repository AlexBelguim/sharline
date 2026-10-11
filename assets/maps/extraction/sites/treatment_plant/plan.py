"""The water treatment plant (L3) on the extraction map: the phase-A site plan.

    python plan.py

Writes plan.json (the site's structures, cover, approaches, loot spots and sight lines, design metres: x east,
y north, z up, as the rest of the map) and plan.png (the top-down plan with a scale bar), and prints the travel
times and sight-line checks used in PLAN.md. Reads the built layout (../../data/layout_build.json) for the fence,
the river, the weir, the roads, the spawns and the layout's own sight lines. Phase B builds from plan.json.
"""
import json
import math
import os

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.patches import Circle, FancyArrowPatch, Polygon, Rectangle  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
L = json.load(open(os.path.join(HERE, "..", "..", "data", "layout_build.json"), encoding="utf-8"))
SPRINT = L["speeds"]["sprint"]

# ------------------------------------------------------------------ the site (design metres)
# kind: rect (x0, y0, x1, y1) or circle (cx, cy, r). h = height above the yard (m). enter = players can go in.
STRUCTURES = [
    dict(id="CB", name="Control building", kind="rect", at=(828, 351, 870, 381), h=10.5, enter=True,
         floors=[0.0, 3.5, 7.0], roof=10.5,
         use="The plant's stronghold and loot hotspot. 42 x 30 m, three floors and a roof with a 1.1 m parapet. "
             "Ground: lobby, lab, lockers and a mess room. First: three offices, a meeting room, the server room. "
             "Second: the control room (ribbon windows west and south over the tanks) and the supervisor's office. "
             "Two ways up: the inner stair core and the outside stair tower (SW corner) that runs on to the roof.",
         note="moved 6 m south of the layout's rect, so the ring road passes north of it"),
    dict(id="CB_T", name="Stair tower", kind="rect", at=(820, 351, 828, 359), h=13.5, enter=True,
         use="Open steel stair tower, every floor and the roof (10.5); its top landing (13.5) is the plant's highest "
             "standing point outside the digesters."),
    dict(id="PH", name="Inlet pump house", kind="rect", at=(654, 331, 684, 359), h=7.0, enter=True,
         floors=[-3.0, 0.0, 3.5], roof=7.0,
         use="Brick and concrete hall at the weir: four big pumps on plinths, a mezzanine (+3.5) along the north "
             "wall, the wet-well basement (-3) under a floor hatch and stairs, a roof (7) with a parapet reached by a "
             "ladder in the hall and a cage ladder outside (east wall). Doors: west roller door (weir side), east "
             "door (yard), north door (screen annex). Overlooks the weir: L3, 83 m."),
    dict(id="SA", name="Screen annex", kind="rect", at=(660, 359, 676, 367), h=4.0, enter=True,
         use="Inlet works: bar screens over the inlet channel, half-open sides, a screenings skip."),
    dict(id="GH", name="Weir gate house", kind="rect", at=(641, 321, 650, 330), h=3.6, enter=True,
         use="The sluice controls at the weir's east landing; one room, a window onto the deck."),
    dict(id="P1", name="Primary clarifier N", kind="circle", at=(718, 361, 15), h=1.5, enter=False,
         use="Round tank, Ø 30 m. Rim +1.5 (0.6 m wide, walkable), a full-width bridge (+1.5, railed) over the "
             "water to the drive housing in the middle; steps up at both bridge ends. The water is no-entry (clips)."),
    dict(id="P2", name="Primary clarifier S", kind="circle", at=(718, 293, 15), h=1.5, enter=False,
         use="As P1. Its bridge looks down the weir, about 80 m."),
    dict(id="S1", name="Secondary clarifier W", kind="circle", at=(776, 279, 14), h=1.5, enter=False,
         use="Round tank, Ø 28 m, as the primaries; algae-green water."),
    dict(id="S2", name="Secondary clarifier E", kind="circle", at=(822, 279, 14), h=1.5, enter=False,
         use="As S1; its bridge railing is broken and bent out (the abandoned state)."),
    dict(id="AB", name="Aeration basin", kind="rect", at=(752, 319, 818, 375), h=1.0, enter=False,
         use="66 x 56 m, four lanes of water at -3 behind a +1.0 perimeter wall (walkable top). Catwalks (+1.5, "
             "railed) on the three dividing walls and a cross gantry at the north end. Lane 3's catwalk has "
             "collapsed into the water half-way (a gap to go around). Water no-entry (clips).",
         lanes=4),
    dict(id="BL", name="Blower house", kind="rect", at=(822, 320, 840, 334), h=5.0, enter=True,
         use="Air blowers for the basin: three blower units, a switch board; doors west and east."),
    dict(id="DG1", name="Digester N", kind="circle", at=(877, 325, 8), h=20.0, enter=False,
         use="Egg-shaped steel digester, 20 m tall, on a concrete ring: the plant's landmark."),
    dict(id="DG2", name="Digester S", kind="circle", at=(877, 297, 8), h=20.0, enter=False,
         use="The second egg."),
    dict(id="DG_T", name="Digester stair tower", kind="rect", at=(873, 307, 881, 315), h=12.0, enter=True,
         use="Steel stairs between the eggs to the gas-pipe bridge and gallery rings at +12. The flight above "
             "(to the tops at 20) has collapsed: +12 is as high as it goes."),
    dict(id="BH", name="Boiler house", kind="rect", at=(846, 296, 860, 310), h=6.0, enter=True,
         use="Heats the digesters: two boilers, a 14 m chimney, pipework to the eggs."),
    dict(id="GHD", name="Gas holder", kind="circle", at=(852, 325, 5), h=6.0, enter=False,
         use="A low dome gas holder: hard cover, not climbable."),
    dict(id="BEDS", name="Sludge drying beds", kind="beds", at=[(698 + 25 * i, 195, 720 + 25 * i, 241)
                                                               for i in range(6)], h=0.8, enter=True,
         use="Six beds 22 x 46 m with 0.8 m walls: crouch cover in rows; the dry sludge floor is walkable."),
    dict(id="PS", name="Sludge press shed", kind="rect", at=(854, 197, 871, 229), h=7.0, enter=True,
         use="Two belt presses on a platform (+2.5), a conveyor out to a skip, a hopper."),
    dict(id="WS", name="Workshop and garage", kind="rect", at=(871, 197, 888, 229), h=6.0, enter=True,
         use="A roller door onto the east lane, a pickup, workbenches and tool cabinets, an office mezzanine (+3)."),
    dict(id="CS", name="Chemical store", kind="rect", at=(736, 256, 748, 266), h=4.5, enter=True,
         use="A bunded store: IBC tanks, drums, a dosing pump skid."),
    dict(id="OF", name="Outfall channel", kind="line", at=[(762, 272), (693, 272), (651, 272), (642, 272)], h=-1.3,
         enter=True,
         use="The treated-water channel from S1 to the river: 1.6 m wide, 1.3 m deep, dry with a trickle. A sunken "
             "lane: crouched in it you are hidden. It runs under the west lane (a plate bridge) and under the fence "
             "(a broken grate, B2) to the outfall headwall below the weir."),
]
# the ring road: north lane, east lane, south lane, west lane (centre lines, 6 m wide), and the gate apron
ROADS = [
    dict(id="ring", width=6.0, pts=[(693, 384), (700, 385), (828, 387), (857, 388), (891, 388), (891, 250), (693, 250),
                                     (693, 384)]),
    dict(id="apron", width=8.0, pts=[(857, 388), (857, 398)]),
    dict(id="weir_yard", width=6.0, pts=[(642, 317), (652, 322), (668, 322), (693, 322)]),
]
GATES = [
    dict(id="K7", name="North gate", at=(857, 396), w=8.0, kind="gate",
         note="the main vehicle gate (layout K7): open; the plant road from the Old Road crossroads"),
    dict(id="GW", name="Weir gate", at=(641, 317), w=6.0, kind="gate", note="the weir's landing: a pedestrian gate"),
    dict(id="GE", name="East service gate", at=(902, 250), w=6.0, kind="gate",
         note="jammed half open (1.6 m gap) toward the substation track and the east spawns"),
    dict(id="B1", name="North breach", at=(712, 391), w=7.5, kind="breach",
         note="three palisade panels down, from the riverbank path and the plant woods"),
    dict(id="B2", name="Outfall culvert", at=(649, 272), w=1.6, kind="breach",
         note="the outfall channel under the fence: a broken grate, crouch through"),
    dict(id="B3", name="West breach", at=(643.5, 362), w=5.0, kind="breach",
         note="a panel bent in by a fallen poplar, from the bank path north of the weir"),
    dict(id="B4", name="South breach", at=(760, 181), w=6.0, kind="breach",
         note="panels flattened by a runaway skip, from the dike and the sluice house"),
    dict(id="B5", name="East breach", at=(902, 312), w=5.0, kind="breach",
         note="two panels cut and folded back, from the east fields"),
]
# the weir crossing: deck widened to 3.2 m, cover every ~7 m, alternating sides (s from the west end, side +1 =
# upstream / north, -1 = downstream / south); full = stands behind it, crouch = crouch behind it
C3 = L["crossings"]["C3"]
WEIR_DECK_W = 3.2
WEIR_COVER = [
    dict(s=5.0, side=1, what="sluice-gate gearbox housing", size=(1.4, 1.0, 1.9), cover="full"),
    dict(s=12.0, side=-1, what="sandbag stack", size=(1.8, 0.8, 1.0), cover="crouch"),
    dict(s=19.0, side=1, what="cable drum with a toppled railing panel", size=(1.4, 1.3, 1.3), cover="crouch"),
    dict(s=26.5, side=-1, what="control kiosk (mid-span)", size=(1.5, 1.3, 2.3), cover="full"),
    dict(s=34.0, side=1, what="stalled maintenance cart", size=(2.2, 1.3, 1.6), cover="full"),
    dict(s=41.0, side=-1, what="debris pile (broken grating, a beam)", size=(1.6, 1.2, 0.9), cover="crouch"),
    dict(s=48.0, side=1, what="sluice-gate gearbox housing", size=(1.4, 1.0, 1.9), cover="full"),
]
# loot spots: (where, container from the catalog or NEW, tier)
LOOT = [
    ("CB", (836, 356), "lab: medical cabinet (NEW)", "L3"),
    ("CB", (848, 355), "locker room: steel lockers x8 (NEW), one L3", "L2"),
    ("CB", (860, 366), "lobby: reception desk drawers (NEW)", "L1"),
    ("CB", (832, 372), "1F offices: filing cabinets x3 (NEW), desks", "L2"),
    ("CB", (864, 376), "1F server room: server racks x2 (NEW), weapon_case", "L3 (L4?)"),
    ("CB", (836, 378), "2F control room: console drawers (NEW)", "L2"),
    ("CB", (864, 360), "2F supervisor: floor safe (NEW), weapon_case", "L3"),
    ("CB", (850, 366), "roof: ammo_crate", "L2"),
    ("PH", (672, 352), "hall: garage_cabinet, toolbox x2", "L2"),
    ("PH", (662, 355), "mezzanine: gang_box", "L2"),
    ("PH", (676, 336), "basement wet well: metal_crate", "L3"),
    ("GH", (644, 314), "gate house: ammo_box", "L2"),
    ("WEIR", None, "weir kiosk: ammo_box (in the open)", "L1"),
    ("WS", (880, 220), "workshop: workbench + toolbox, gang_box, garage_cabinet", "L2"),
    ("WS", (884, 206), "garage: pickup bed duffel_bag", "L2"),
    ("PS", (862, 214), "press platform: metal_crate", "L2"),
    ("CS", (742, 261), "chemical store: metal_crate, first-aid cabinet (NEW)", "L2"),
    ("BL", (831, 327), "blower house: toolbox, gang_box", "L1"),
    ("BH", (853, 303), "boiler house: metal_crate", "L2"),
    ("DG_T", (877, 311), "digester gallery (+12): weapon_case", "L3"),
    ("P2", (718, 293), "P2 drive housing (bridge centre): backpack", "L2"),
    ("AB", (785, 374.2), "basin north gantry: ammo_box", "L1"),
]
PERCHES = [  # (where, x, y, eye height above the yard): at the edge that faces the weir
    ("control roof", 829.5, 366, 12.1), ("stair tower top", 821, 355, 15.1), ("digester gallery", 870, 311, 13.6),
    ("pump-house roof", 655.5, 345, 8.6), ("P1 bridge", 704, 361, 3.1), ("P2 bridge", 704, 293, 3.1),
    ("basin catwalks", 753.5, 347, 3.1), ("press platform", 856, 214, 4.1),
]
# obstacles for the 2.5-D sight checks: (x0, y0, x1, y1, top above the yard)
BLOCKS = [(s["at"], s["h"], s["id"]) for s in STRUCTURES if s["kind"] == "rect" and s["h"] > 2.0]


def weir_frame():
    a, b = np.array(C3["a"]), np.array(C3["b"])
    d = (b - a) / np.linalg.norm(b - a)
    nn = np.array([-d[1], d[0]])                       # north (upstream)
    centre_off = -3.3                                  # the catwalk's line: 3.3 m downstream of the pier line
    return a, b, d, nn, centre_off


def weir_cover_boxes():
    a, b, d, nn, off = weir_frame()
    out = []
    for c in WEIR_COVER:
        lx, ly, h = c["size"]
        across = WEIR_DECK_W * 0.5 - ly * 0.5            # against the deck's edge on its side
        p = a + d * c["s"] + nn * (off + c["side"] * across)
        out.append((p, d, nn, lx, ly, h, c))
    return out


def sight_clear(p, q, z0, z1):
    """Whether the straight line from p (eye z0) to q (z1) clears the rect blocks (2.5-D)."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    blocks = [((x0, y0, x1, y1), h, i) for (x0, y0, x1, y1), h, i in BLOCKS
              if not (x0 - 2 <= p[0] <= x1 + 2 and y0 - 2 <= p[1] <= y1 + 2)]   # not the perch's own building
    for t in np.linspace(0.02, 0.98, 400):
        x, y = p + (q - p) * t
        z = z0 + (z1 - z0) * t
        for (x0, y0, x1, y1), h, i in blocks:
            if x0 <= x <= x1 and y0 <= y <= y1 and z < h:
                return i
    return None


def main():
    a, b, d, nn, off = weir_frame()
    weir_mid = a + (b - a) * 0.5 + nn * off
    weir_east = b + nn * off
    report = []
    # travel times from the spawn zones (straight lines, sprint)
    targets = {"weir (west end)": a, "weir (east end)": b, "north gate K7": np.array([857.0, 396.0]),
               "east gate": np.array([902.0, 250.0])}
    times = []
    for s in L["spawns"]:
        r = s["rect"]
        c = np.array([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2])
        best = min(((np.linalg.norm(t - c), n) for n, t in targets.items()), key=lambda x: x[0])
        times.append((s["id"], s["name"], s["side"], best[1], best[0], best[0] / SPRINT))
    # sight lines: perches to the weir
    checks = []
    for name, x, y, eye in PERCHES:
        for tname, t in (("weir mid-span", weir_mid), ("weir east landing", weir_east)):
            dist = float(np.linalg.norm(np.array([x, y]) - t))
            checks.append((name, tname, dist, sight_clear((x, y), t, eye, 1.0)))
    # ------------------------------------------------------------------ the plan image
    fig, ax = plt.subplots(figsize=(19, 11.5), dpi=110)
    ax.set_facecolor("#e9eedf")
    X0, X1, Y0, Y1 = 560, 960, 150, 430
    # river
    line = np.array(L["river"]["line"])
    hw = L["river"]["half_width"]
    dl = np.gradient(line, axis=0)
    nl = np.column_stack([-dl[:, 1], dl[:, 0]]) / np.linalg.norm(dl, axis=1)[:, None]
    water = np.vstack([line + nl * hw, (line - nl * hw)[::-1]])
    ax.add_patch(Polygon(water, closed=True, fc="#9cc3dc", ec="#6d9fbf", lw=0.8, zorder=1))
    # roads outside (plant road, substation track)
    for r in L["roads"]:
        if r["id"] in ("PLANT_RD", "SUB_TRACK", "OLD_ROAD", "FP_PLANTWOOD"):
            P = np.array(r["line"])
            ax.plot(P[:, 0], P[:, 1], color="#bdb7a8" if r["kind"] != "cover" else "#a8b48e",
                    lw=r["width"] * 1.1, solid_capstyle="butt", zorder=2)
    # plant fence
    poly = np.array(next(p for p in L["pois"] if p["id"] == "PLANT")["poly"])
    ax.add_patch(Polygon(poly, closed=True, fc="#d9dbd2", ec="none", zorder=2))
    ax.add_patch(Polygon(poly, closed=True, fc="none", ec="#3f6b4a", lw=2.2, zorder=6))
    # ring road
    for r in ROADS:
        P = np.array(r["pts"])
        ax.plot(P[:, 0], P[:, 1], color="#a7a39a", lw=r["width"] * 1.1, solid_capstyle="butt", zorder=3)
    # structures
    colours = {True: "#8f8577", False: "#b9b2a6"}
    for s in STRUCTURES:
        if s["kind"] == "rect":
            x0, y0, x1, y1 = s["at"]
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc=colours[s["enter"]], ec="#3b362f", lw=1.0,
                                   zorder=5))
            ax.text((x0 + x1) / 2, (y0 + y1) / 2, s["id"].replace("CB_T", "T").replace("DG_T", "T"),
                    ha="center", va="center", fontsize=7.5,
                    color="white", weight="bold", zorder=9)
        elif s["kind"] == "circle":
            cx, cy, rr = s["at"]
            tank = s["id"].startswith(("P", "S"))
            ax.add_patch(Circle((cx, cy), rr, fc="#7aa79a" if tank else "#c9c9cc", ec="#3b362f",
                                lw=2.6 if tank else 1.0, zorder=5))
            if tank:     # the bridge across
                ax.plot([cx - rr, cx + rr], [cy, cy], color="#d8b23a", lw=2.4, zorder=6)
                ax.add_patch(Circle((cx, cy), 1.6, fc="#6b6b6b", ec="#333", zorder=7))
            ax.text(cx, cy + (rr * 0.45 if tank else 0), s["id"], ha="center", va="center", fontsize=7.5,
                    color="#1e2b28" if tank else "#333", weight="bold", zorder=9)
        elif s["kind"] == "beds":
            for (x0, y0, x1, y1) in s["at"]:
                ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#c2b59b", ec="#6b5b45", lw=1.6, zorder=5))
            ax.text(771, 218, "BEDS (0.8 m walls)", ha="center", va="center", fontsize=8, color="#4a3d2c", zorder=9)
        elif s["kind"] == "line":
            P = np.array(s["at"])
            ax.plot(P[:, 0], P[:, 1], color="#5d7f8f", lw=2.0, ls=(0, (4, 2)), zorder=6)
    # aeration basin lanes and catwalks
    x0, y0, x1, y1 = next(s for s in STRUCTURES if s["id"] == "AB")["at"]
    ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#7aa79a", ec="#3b362f", lw=2.6, zorder=5))
    for k in range(1, 4):
        x = x0 + (x1 - x0) * k / 4
        ax.plot([x, x], [y0, y1], color="#d8b23a", lw=2.0, zorder=6)
    ax.plot([x0, x1], [y1 - 1.5, y1 - 1.5], color="#d8b23a", lw=2.0, zorder=6)
    xc = x0 + (x1 - x0) * 3 / 4
    ax.plot([xc, xc], [y0 + 20, y0 + 28], color="#c0392b", lw=3.0, zorder=7)
    ax.text(xc + 1.5, y0 + 24, "collapsed", fontsize=6.5, color="#c0392b", zorder=9)
    ax.text((x0 + x1) / 2, (y0 + y1) / 2, "AB  aeration basin", ha="center", fontsize=8, color="#1e2b28",
            weight="bold", zorder=9)
    # the weir deck and its cover
    da = a + nn * off
    db = b + nn * off
    deck = np.array([da + nn * WEIR_DECK_W / 2, db + nn * WEIR_DECK_W / 2, db - nn * WEIR_DECK_W / 2,
                     da - nn * WEIR_DECK_W / 2])
    ax.add_patch(Polygon(deck, closed=True, fc="#c9c3b5", ec="#4c463d", lw=1.0, zorder=7))
    for k in range(8):                                   # the piers
        p = a + d * (k * (np.linalg.norm(b - a) - 2) / 7 + 1)
        ax.add_patch(Polygon([p + nn * 2.25 - d * 0.5, p + nn * 2.25 + d * 0.5, p - nn * 2.25 + d * 0.5,
                              p - nn * 2.25 - d * 0.5], closed=True, fc="#8a857c", ec="none", zorder=6))
    for p, dd, n2, lx, ly, h, c in weir_cover_boxes():
        corners = [p + dd * lx / 2 + n2 * ly / 2, p - dd * lx / 2 + n2 * ly / 2, p - dd * lx / 2 - n2 * ly / 2,
                   p + dd * lx / 2 - n2 * ly / 2]
        ax.add_patch(Polygon(corners, closed=True, fc="#c0392b" if c["cover"] == "full" else "#e67e22",
                             ec="#2b1d14", lw=0.6, zorder=8))
    ax.annotate("C3 weir: 3.2 m deck, cover every ~7 m,\nalternating sides (red full, orange crouch)",
                xy=(weir_mid[0], weir_mid[1] - 2), xytext=(566, 270), fontsize=8, color="#2b1d14",
                arrowprops=dict(arrowstyle="->", color="#2b1d14", lw=0.8), zorder=10)
    # gates and breaches
    for g in GATES:
        x, y = g["at"]
        col = "#1f78b4" if g["kind"] == "gate" else "#e31a1c"
        ax.plot(x, y, marker="s" if g["kind"] == "gate" else "X", ms=10, color=col, mec="white", zorder=11)
        ax.text(x + 3, y + 3, g["id"], fontsize=8, color=col, weight="bold", zorder=11)
    # approaches from the weir (arrows)
    for path, col in (([(641, 317), (652, 322), (668, 322)], "#1f78b4"),
                      ([(637, 322), (633, 360), (650, 392), (705, 394)], "#33a02c"),
                      ([(638, 310), (645, 285), (650, 272), (680, 272)], "#ff7f00")):
        P = np.array(path)
        for k in range(len(P) - 1):
            ax.add_patch(FancyArrowPatch(P[k], P[k + 1], arrowstyle="-|>", mutation_scale=12, color=col, lw=2.0,
                                         zorder=12))
    ax.text(600, 398, "approaches from the weir:\nA1 weir gate (blue), A2 bank path north to B1 (green),\n"
                      "A3 bank path south into the outfall channel (orange)", fontsize=7.5, color="#222", zorder=12)
    # sight lines
    for name, x, y, eye in PERCHES[:4]:
        for t in (weir_mid,):
            ok = sight_clear((x, y), t, eye, 1.0) is None
            ax.plot([x, t[0]], [y, t[1]], color="#c0392b" if ok else "#999999", lw=1.0, ls="--", zorder=8)
    for s in L["sightlines"]:
        if s["id"] in ("L1", "L3", "L11"):
            P = np.array([s["a"], s["b"]])
            ax.plot(P[:, 0], P[:, 1], color="#8e44ad", lw=1.2, ls=":", zorder=8)
            m = P.mean(0)
            if X0 < m[0] < X1 and Y0 < m[1] < Y1:
                ax.text(m[0] + 2, m[1], s["id"], fontsize=7.5, color="#8e44ad", zorder=9)
    # perches
    for name, x, y, eye in PERCHES:
        ax.plot(x, y, marker="^", ms=8, color="#6a3d9a", mec="white", zorder=12)
        ax.text(x + 2.5, y - 4.5, f"{eye - 1.6:.1f} m", fontsize=6.5, color="#6a3d9a", zorder=12)
    # loot
    for where, at, what, tier in LOOT:
        if at is None:
            p = weir_mid + nn * 0.0
            at = (p[0], p[1] - 2.0)
        ax.plot(at[0], at[1], marker="o", ms=5.5, color={"L1": "#f1c40f", "L2": "#e67e22"}.get(tier[:2], "#c0392b"),
                mec="#222", mew=0.6, zorder=13)
    # spawns direction hints
    for sid, name, side, target, dist, sec in times:
        if sid in ("S2", "S6"):
            r = next(s for s in L["spawns"] if s["id"] == sid)["rect"]
            c = np.array([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2])
            t = targets[target]
            dvec = (t - c) / np.linalg.norm(t - c)
            start = t - dvec * 40
            ax.add_patch(FancyArrowPatch(start, t - dvec * 4, arrowstyle="-|>", mutation_scale=14, color="#555",
                                         lw=1.6, ls="--", zorder=12))
            ax.text(start[0] + (6 if sid == "S6" else -2), start[1] - (8 if sid == "S6" else -6),
                    f"{sid} {name}: {dist:.0f} m, {sec:.0f} s sprint", fontsize=7.5, color="#333", zorder=12)
    # scale bar and north
    ax.plot([X1 - 120, X1 - 70], [Y0 + 10, Y0 + 10], color="black", lw=4, solid_capstyle="butt")
    for k in range(6):
        ax.plot([X1 - 120 + k * 10, X1 - 120 + k * 10], [Y0 + 8, Y0 + 12], color="black", lw=1)
    ax.text(X1 - 95, Y0 + 14, "50 m", ha="center", fontsize=9)
    ax.annotate("N", xy=(X1 - 20, Y0 + 30), xytext=(X1 - 20, Y0 + 10), ha="center", fontsize=11, weight="bold",
                arrowprops=dict(arrowstyle="-|>", color="black"))
    # legend
    from matplotlib.lines import Line2D
    handles = [
        Line2D([], [], color="#3f6b4a", lw=2.2, label="2.4 m palisade fence"),
        Line2D([], [], marker="s", color="#1f78b4", ls="", ms=8, label="gate"),
        Line2D([], [], marker="X", color="#e31a1c", ls="", ms=8, label="breach"),
        Line2D([], [], color="#d8b23a", lw=2.4, label="walkways / bridges (+1.5)"),
        Line2D([], [], marker="^", color="#6a3d9a", ls="", ms=8, label="perch (height above yard)"),
        Line2D([], [], marker="o", color="#c0392b", ls="", ms=6, label="loot L3 (orange L2, yellow L1)"),
        Line2D([], [], color="#c0392b", lw=1, ls="--", label="perch to weir: clear (grey: blocked)"),
        Line2D([], [], color="#8e44ad", lw=1.2, ls=":", label="layout sight lines L1, L3, L11"),
        Line2D([], [], color="#5d7f8f", lw=2, ls=(0, (4, 2)), label="outfall channel (sunken, 1.3 m)"),
        Rectangle((0, 0), 1, 1, fc="#8f8577", label="enterable building"),
    ]
    ax.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=8, framealpha=0.95)
    # inset: the weir crossing, close up
    ins = ax.inset_axes([0.005, 0.005, 0.33, 0.27])
    ins.set_facecolor("#e9eedf")
    ins.add_patch(Polygon(water, closed=True, fc="#9cc3dc", ec="#6d9fbf", lw=0.8))
    ins.add_patch(Polygon(poly, closed=True, fc="#d9dbd2", ec="#3f6b4a", lw=2.0))
    ins.add_patch(Polygon(deck, closed=True, fc="#c9c3b5", ec="#4c463d", lw=1.0, zorder=3))
    for k in range(8):
        pp = a + d * (k * (np.linalg.norm(b - a) - 2) / 7 + 1)
        ins.add_patch(Polygon([pp + nn * 2.25 - d * 0.5, pp + nn * 2.25 + d * 0.5, pp - nn * 2.25 + d * 0.5,
                               pp - nn * 2.25 - d * 0.5], closed=True, fc="#8a857c", ec="none", zorder=2))
        if k < 7:          # the gate hoist frames over the gates (upstream)
            gp = a + d * (k * (np.linalg.norm(b - a) - 2) / 7 + 1 + (np.linalg.norm(b - a) - 2) / 14) + nn * 0.6
            ins.plot(gp[0], gp[1], marker="s", ms=3, color="#555", zorder=4)
    for k, (pp, dd, n2, lx, ly, h, c) in enumerate(weir_cover_boxes()):
        corners = [pp + dd * lx / 2 + n2 * ly / 2, pp - dd * lx / 2 + n2 * ly / 2, pp - dd * lx / 2 - n2 * ly / 2,
                   pp + dd * lx / 2 - n2 * ly / 2]
        ins.add_patch(Polygon(corners, closed=True, fc="#c0392b" if c["cover"] == "full" else "#e67e22",
                              ec="#2b1d14", lw=0.6, zorder=5))
        lab = pp + n2 * c["side"] * 4.2
        ins.text(lab[0], lab[1], f"W{k + 1}\n{h:.1f} m", fontsize=6.5, ha="center", va="center", zorder=6)
    for g in GATES:
        if g["id"] in ("GW", "B2"):
            ins.plot(*g["at"], marker="s" if g["kind"] == "gate" else "X", ms=8,
                     color="#1f78b4" if g["kind"] == "gate" else "#e31a1c", mec="white", zorder=7)
    for st in STRUCTURES:
        if st["id"] in ("GH", "PH"):
            x0_, y0_, x1_, y1_ = st["at"]
            ins.add_patch(Rectangle((x0_, y0_), x1_ - x0_, y1_ - y0_, fc="#8f8577", ec="#3b362f", zorder=3))
            ins.text((x0_ + x1_) / 2, (y0_ + min(y1_, 334)) / 2, st["id"], ha="center", va="center", fontsize=7,
                     color="white", weight="bold", zorder=6, clip_on=True)
    ins.annotate("", xy=(606, 302), xytext=(604, 328), arrowprops=dict(arrowstyle="-|>", color="#2e6f95", lw=1.4))
    ins.text(600, 330, "flow", fontsize=6.5, color="#2e6f95")
    ins.text(584, 333, "upstream (N): W1 W3 W5 W7 + gate hoist frames", fontsize=6.5)
    ins.text(584, 297.5, "downstream (S): W2 W4 W6, foaming water", fontsize=6.5)
    ins.set_xlim(582, 656)
    ins.set_ylim(296, 336)
    ins.set_aspect("equal")
    ins.set_xticks([])
    ins.set_yticks([])
    ins.set_title("C3 weir crossing: 3.2 m deck, 1.8 m clear lane, cover <= 7.5 m apart", fontsize=8)
    for sp in ins.spines.values():
        sp.set_edgecolor("#333")
    ax.set_xlim(X0, X1)
    ax.set_ylim(Y0, Y1)
    ax.set_aspect("equal")
    ax.set_title("Water treatment plant (L3): phase-A site plan (design metres; x east, y north)", fontsize=12)
    ax.grid(color="white", lw=0.4, alpha=0.6)
    fig.tight_layout()
    fig.savefig(os.path.join(HERE, "plan.png"))
    # ------------------------------------------------------------------ data out
    out = dict(
        about="The water treatment plant's phase-A plan (plan.py writes this file). Design metres: x east, y north, "
              "z up from the yard. Phase B builds the site from it.",
        structures=STRUCTURES, roads=ROADS, gates=GATES,
        weir=dict(deck_w=WEIR_DECK_W, catwalk_offset=-3.3, cover=WEIR_COVER),
        loot=[dict(where=w, at=at, what=what, tier=t) for w, at, what, t in LOOT],
        perches=[dict(name=n, at=(x, y), eye=e) for n, x, y, e in PERCHES],
    )
    with open(os.path.join(HERE, "plan.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print("TRAVEL (straight line, sprint 7.0 m/s)")
    for sid, name, side, target, dist, sec in sorted(times, key=lambda t: t[4]):
        print(f"  {sid} {name} ({side}) -> {target}: {dist:.0f} m, {sec:.0f} s")
    print("SIGHT (perch -> weir)")
    for name, tname, dist, ok in checks:
        print(f"  {name} -> {tname}: {dist:.0f} m, {'clear' if ok is None else 'blocked by ' + ok}")
    gaps = [WEIR_COVER[0]["s"]] + [WEIR_COVER[k + 1]["s"] - WEIR_COVER[k]["s"] for k in range(len(WEIR_COVER) - 1)]
    gaps.append(float(np.linalg.norm(b - a)) - WEIR_COVER[-1]["s"])
    print("WEIR cover gaps (m):", [round(g, 1) for g in gaps], "deck", round(float(np.linalg.norm(b - a)), 1))


if __name__ == "__main__":
    main()
