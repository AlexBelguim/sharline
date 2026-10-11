"""The container park (recycling park, L2 with an L3 e-waste shed) on the extraction map: the phase-A site plan.

    python plan.py

Writes plan.json (the site's structures, skips, entries, loot spots, perches and sight lines; design metres: x east,
y north, z up from the park's pad, which sits at +1.2) and plan.png (the top-down plan with a scale bar and a
north-south section through the ring), and prints the travel times and sight-line checks used in PLAN.md. Reads the
built layout (../../data/layout_build.json) for the fence, the roads, the river, the Road Bridge, the spawns and the
layout's own sight lines. Phase B builds from plan.json.
"""
import json
import os

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.patches import FancyArrowPatch, Polygon, Rectangle  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
L = json.load(open(os.path.join(HERE, "..", "..", "data", "layout_build.json"), encoding="utf-8"))
SPRINT = L["speeds"]["sprint"]
PAD = 1.2                       # the park's pad above the map datum (terrain.py flattens it)
DECK = 2.5                      # the ring deck's top above the pad
CLEAR = 2.15                    # clear height under the deck (0.35 m slab)

SITE = (797.0, 586.0, 920.0, 680.0)
RING_OUT = (814.0, 607.0, 900.0, 662.0)
RING_IN = (829.0, 622.0, 885.0, 647.0)

# ------------------------------------------------------------------ the site (design metres)
# kind: rect (x0, y0, x1, y1) or point (x, y, yaw degrees). h = height above the pad (m). enter = players go in/under.
STRUCTURES = [
    dict(id="RING", name="Drive-through ring deck", kind="ring", at=(RING_OUT, RING_IN), h=DECK, enter=True,
         use="A 15 m wide concrete deck at +2.5 round an open courtyard, one way: up the south-west ramp, round, down "
             "the south-east ramp. Its outer 9 m stand on earth fill behind a retaining wall, against which the skips "
             "stand at ground level, rims level with the deck edge: from the deck you look down into them. Its inner "
             "6 m stand on columns over a covered bay ring facing the courtyard (2.15 m clear). Railings on both edges "
             "(waist high: hop them), kerbs, painted arrows, two abandoned cars and concrete barriers as cover."),
    dict(id="RAMP_W", name="Up-ramp (south-west)", kind="rect", at=(814.0, 592.0, 829.0, 607.0), h=DECK, enter=True,
         use="15 m long, 9.5 degrees, from the south yard up to the deck. Railed, retaining walls."),
    dict(id="RAMP_E", name="Down-ramp (south-east)", kind="rect", at=(885.0, 592.0, 900.0, 607.0), h=DECK,
         enter=True, use="As the up-ramp, coming down to the south yard by the site office."),
    dict(id="TUN", name="Drive-through under the south deck", kind="rect", at=(852.0, 607.0, 862.0, 622.0),
         h=CLEAR, enter=True,
         use="A 10 m wide, 15 m long underpass from the south yard into the courtyard (the skip lorries' and staff's "
             "way in), lit, a low ceiling: the ground route into the pit."),
    dict(id="BAYS", name="Covered bays under the deck", kind="bays", at=RING_IN, h=CLEAR, enter=True,
         use="The inner 6 m of the deck on columns (6 m apart) all round the courtyard: a low covered ring (2.15 m "
             "clear) of bays with pallets, cages, bins, drums and the staff's stores. Close quarters, dark, facing "
             "the open pit."),
    dict(id="EW", name="E-waste shed (L3)", kind="rect", at=(843.0, 630.0, 871.0, 640.0), h=4.5, enter=True,
         use="The electronics pocket in the middle of the courtyard: a steel-framed shed with a mono-pitch sheet roof "
             "(4.0 to 4.5 m), three clad walls, open to the south. Racks and stacks of old PCs and TVs, pallets of "
             "cables, two locked-looking e-waste cages (the L3 loot), a forklift. Its roof is a jetpack perch in the "
             "pit, seen from the whole ring."),
    dict(id="GHUT", name="Guard hut", kind="point", at=(866.0, 591.5, -90.0), h=2.8, enter=True,
         use="Catalog guard_hut inside the gate, east of the entry lane, its window on the barrier; a first-aid "
             "cabinet and a bag (L1-L2). Roof 2.8: a jet hop."),
    dict(id="BOOM", name="Boom barrier", kind="point", at=(861.4, 592.2, 180.0), h=1.1, enter=False,
         use="Catalog boom_barrier across the inbound lane, its arm snapped up; the sliding gate stands open."),
    dict(id="HZ", name="Hazardous-waste cage", kind="point", at=(874.0, 590.4, 0.0), h=2.0, enter=True,
         use="Catalog hazmat_cage by the gate: paint tins, gas bottles, batteries, oil drums; a metal crate (L2) "
             "inside. Its top (2.0) is mantle height: a low perch over the gate."),
    dict(id="BANKS", name="Bottle and textile banks", kind="rect", at=(831.0, 594.5, 849.0, 598.5), h=2.0,
         enter=False,
         use="Three bottle banks and two textile banks in a row along the south yard, between the up-ramp and the "
             "underpass: low cover in the yard, broken glass round them."),
    dict(id="CMP", name="Compactor", kind="rect", at=(900.3, 608.5, 908.0, 620.0), h=3.2, enter=False,
         use="A static compactor for household waste below the east deck edge: its hopper opens at deck level, the "
             "ram housing and the closed container stand on the ground; a hydraulic pack and a control cabinet (L2). "
             "Hard cover from the ground, a lip on the deck; its top is non-walkable."),
    dict(id="OFF", name="Site office", kind="point", at=(910.0, 600.0, 180.0), h=2.8, enter=True,
         use="Catalog site_office cabin in the south-east corner: the staff room, a filing cabinet and a toolbox (L2). "
             "Roof 2.8."),
    dict(id="STAIR", name="Courtyard stair", kind="rect", at=(882.4, 627.0, 884.8, 643.0), h=DECK, enter=True,
         use="A steel stair in the courtyard's north-east corner up to the east deck: the way out of the pit without "
             "a jetpack (the other is the underpass)."),
]
SKIP_KINDS = ["rolloff_skip_rubble", "rolloff_skip_wood", "rolloff_skip_green", "rolloff_skip_metal", "rolloff_skip"]
SKIPS = []
for k in range(10):                          # the north row, long sides against the deck's retaining wall
    SKIPS.append(dict(id=f"N{k + 1}", at=(818.4 + 8.24 * k + 3.09, 662.0 + 0.15 + 1.32), yaw=0.0,
                      kind=SKIP_KINDS[(k * 3 + 1) % 5]))
for k in range(3):                           # the west and east rows
    y = 626.6 + 8.2 * k
    SKIPS.append(dict(id=f"W{k + 1}", at=(814.0 - 0.15 - 1.32, y), yaw=90.0, kind=SKIP_KINDS[(k + 2) % 5]))
    SKIPS.append(dict(id=f"E{k + 1}", at=(900.0 + 0.15 + 1.32, y), yaw=90.0, kind=SKIP_KINDS[(k + 4) % 5]))
GATES = [
    dict(id="K9", name="Main gate", at=(857.0, 586.0), w=10.0, kind="gate",
         note="the access road from the Old Road crossroads (K9): the sliding gate open, the boom barrier, the guard hut"),
    dict(id="GW", name="West pedestrian gate", at=(797.0, 668.0), w=2.5, kind="gate",
         note="to the riverside footpath and the Road Bridge side"),
    dict(id="GE", name="East service gate", at=(920.0, 642.0), w=6.0, kind="gate",
         note="the skip lorries' way out to the embankment field track; chained, a leaf pushed in"),
    dict(id="B1", name="North breach", at=(842.0, 680.0), w=5.0, kind="breach",
         note="two fence panels flattened by a skip lorry backing into the service lane, from the meadow and the "
              "riverside woods"),
]
# loot spots: (where, at, what (catalog container or none), tier)
LOOT = [
    ("EW", (847.5, 637.5), "e-waste cage A (ewaste_cage)", "L3"),
    ("EW", (866.5, 637.5), "e-waste cage B (ewaste_cage)", "L3"),
    ("EW", (856.0, 638.6), "PC tower in the stacks (pc_tower)", "L2"),
    ("GHUT", (866.6, 591.2), "guard hut: first-aid cabinet (first_aid_cabinet)", "L1"),
    ("GHUT", (865.4, 592.0), "guard hut: duffel_bag under the desk", "L2"),
    ("HZ", (874.0, 590.0), "hazardous-waste cage: metal_crate", "L2"),
    ("OFF", (910.6, 600.2), "site office: filing cabinet (filing_cabinet_2)", "L2"),
    ("BAYS", (840.0, 650.0), "north bay: gang_box", "L2"),
    ("BAYS", (826.0, 634.0), "west bay: toolbox", "L1"),
    ("BAYS", (888.0, 632.0), "east bay: garage_cabinet", "L2"),
    ("BAYS", (871.0, 619.0), "south bay (by the underpass): metal_crate", "L2"),
    ("SKIP", "N4", "inside the rubble skip: backpack", "L2"),
    ("SKIP", "N8", "inside the green-waste skip: toolbox", "L1"),
    ("SKIP", "W2", "inside the metal skip: ammo_box", "L2"),
    ("RING", (872.0, 614.0), "the estate car on the south deck: duffel_bag in the boot", "L2"),
    ("CMP", (904.0, 621.0), "compactor control cabinet (control_cabinet)", "L2"),
    ("BANKS", (850.4, 596.4), "by the textile banks: backpack", "L1"),
]
# perches: (name, x, y, eye height above the pad)
PERCHES = [("deck NW corner", 816.5, 660.0, DECK + 1.6), ("deck NE corner", 897.5, 660.0, DECK + 1.6),
           ("deck south edge", 857.0, 608.0, DECK + 1.6), ("e-waste shed roof", 857.0, 634.0, 4.3 + 1.6),
           ("guard hut roof", 866.0, 591.5, 2.8 + 1.6), ("site office roof", 910.0, 600.0, 2.8 + 1.6)]
# obstacles for the 2.5-D sight checks (x0, y0, x1, y1, top above the pad)
BLOCKS = [((843.0, 630.0, 871.0, 640.0), 4.5, "EW"), ((904.0, 598.5, 916.0, 601.5), 2.8, "OFF")]


def ring_poly():
    x0, y0, x1, y1 = RING_OUT
    a0, b0, a1, b1 = RING_IN
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]


def sight_clear(p, q, z0, z1):
    """Whether the straight line from p (eye z0 above the pad) to q (z1) clears the blocks and the deck."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    for t in np.linspace(0.02, 0.98, 400):
        x, y = p + (q - p) * t
        z = z0 + (z1 - z0) * t
        for (x0, y0, x1, y1), h, i in BLOCKS:
            if x0 <= x <= x1 and y0 <= y <= y1 and z < h:
                return i
        ox0, oy0, ox1, oy1 = RING_OUT
        ix0, iy0, ix1, iy1 = RING_IN
        on_deck = ox0 <= x <= ox1 and oy0 <= y <= oy1 and not (ix0 < x < ix1 and iy0 < y < iy1)
        if on_deck and z < DECK and not (ox0 + 0.5 < p[0] < ox1 - 0.5 and oy0 + 0.5 < p[1] < oy1 - 0.5):
            return "deck"
    return None


def main():
    gate = np.array(GATES[0]["at"])
    # travel from the spawn zones and the neighbouring sites (straight lines, sprint)
    times = []
    for s in L["spawns"]:
        r = s["rect"]
        c = np.array([(r[0] + r[2]) / 2, (r[1] + r[3]) / 2])
        d = float(np.linalg.norm(c - gate))
        times.append((s["id"], s["name"], d, d / SPRINT))
    others = dict(plant_K7=(857.0, 396.0), road_bridge=(663.0, 565.0), storage_gate=(1145.0, 762.0),
                  gas_station=(1236.0, 614.0), showhome=(450.0, 640.0))
    for name, at in others.items():
        d = float(np.linalg.norm(np.array(at) - gate))
        times.append((name, "", d, d / SPRINT))
    # sight lines
    checks = []
    targets = [("Road Bridge", (663.0, 565.0), 1.6 + 0.5), ("plant gate K7", (857.0, 396.0), 1.6 - 0.5),
               ("plant control roof", (849.0, 366.0), 10.5 + 1.6 - 1.9), ("courtyard centre", (857.0, 626.0), 1.0),
               ("north service lane", (857.0, 672.0), 1.0)]
    for name, x, y, eye in PERCHES:
        for tname, t, tz in targets:
            dist = float(np.linalg.norm(np.array([x, y]) - np.array(t)))
            checks.append((name, tname, dist, sight_clear((x, y), t, eye, tz)))
    # ------------------------------------------------------------------ the plan image
    fig = plt.figure(figsize=(19, 11.0), dpi=105)
    ax = fig.add_axes([0.03, 0.31, 0.74, 0.64])
    ax.set_facecolor("#e3ead7")
    X0, X1, Y0, Y1 = 640, 960, 548, 712
    # river and the Road Bridge
    line = np.array(L["river"]["line"])
    hw = L["river"]["half_width"]
    dl = np.gradient(line, axis=0)
    nl = np.column_stack([-dl[:, 1], dl[:, 0]]) / np.linalg.norm(dl, axis=1)[:, None]
    water = np.vstack([line + nl * hw, (line - nl * hw)[::-1]])
    ax.add_patch(Polygon(water, closed=True, fc="#9cc3dc", ec="#6d9fbf", lw=0.8, zorder=1))
    c2 = L["crossings"]["C2"]
    ax.plot([c2["a"][0], c2["b"][0]], [c2["a"][1], c2["b"][1]], color="#8c8576", lw=12, solid_capstyle="butt",
            zorder=3)
    ax.text(c2["at"][0], c2["at"][1] + 9, "C2 Road Bridge", ha="center", fontsize=8, color="#333", zorder=9)
    # roads and tracks round the park
    for r in L["roads"]:
        P = np.array(r["line"])
        if not ((P[:, 0] > X0 - 20) & (P[:, 0] < X1 + 20) & (P[:, 1] > Y0 - 20) & (P[:, 1] < Y1 + 20)).any():
            continue
        col = {"main": "#a29d92", "street": "#b0aa9d"}.get(r["kind"], "#c4b896")
        ax.plot(P[:, 0], P[:, 1], color=col, lw=max(1.0, r["width"] * 1.6), solid_capstyle="butt", zorder=2)
    # the pad and fence
    sx0, sy0, sx1, sy1 = SITE
    ax.add_patch(Rectangle((sx0, sy0), sx1 - sx0, sy1 - sy0, fc="#d4d2c8", ec="none", zorder=2))
    fence = [(sx0, sy0), (sx1, sy0), (sx1, sy1), (sx0, sy1), (sx0, sy0)]
    F = np.array(fence)
    ax.plot(F[:, 0], F[:, 1], color="#3f6b4a", lw=2.0, zorder=6)
    # service lanes (ground, lorries)
    for (x0, y0, x1, y1) in ((805.0, 666.0, 912.0, 675.0), (800.0, 600.0, 808.0, 670.0), (906.0, 607.0, 916.0, 670.0)):
        ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#c3beb2", ec="none", zorder=3))
    # the ring deck, its bays and ramps, the underpass
    outer, inner = ring_poly()
    ax.add_patch(Polygon(np.array(outer), closed=True, fc="#b7b2a6", ec="#3b362f", lw=1.4, zorder=5))
    ax.add_patch(Polygon(np.array(inner), closed=True, fc="#d9d3c4", ec="#3b362f", lw=1.0, zorder=6))
    ix0, iy0, ix1, iy1 = RING_IN
    for (x0, y0, x1, y1) in ((ix0, iy1, ix1, iy1 + 6), (ix0, iy0 - 6, ix1, iy0), (ix0 - 6, iy0 - 6, ix0, iy1 + 6),
                             (ix1, iy0 - 6, ix1 + 6, iy1 + 6)):
        ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="none", ec="#5a5246", lw=0.6, hatch="////",
                               zorder=6))
    for s in STRUCTURES:
        if s["id"] in ("RAMP_W", "RAMP_E"):
            x0, y0, x1, y1 = s["at"]
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#c6c0b2", ec="#3b362f", lw=1.0, zorder=5))
            up = s["id"] == "RAMP_W"
            ax.add_patch(FancyArrowPatch(((x0 + x1) / 2, y0 + 2 if up else y1 - 2), ((x0 + x1) / 2, y1 - 2 if up else y0 + 2),
                                         arrowstyle="-|>", mutation_scale=14, color="#2b5d8a", lw=1.8, zorder=8))
            ax.text((x0 + x1) / 2 + 3.2, (y0 + y1) / 2, "up" if up else "down", fontsize=7, color="#2b5d8a",
                    rotation=90, va="center", zorder=8)
    x0, y0, x1, y1 = next(s for s in STRUCTURES if s["id"] == "TUN")["at"]
    ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc="#8a8376", ec="#3b362f", lw=1.0, ls="--", zorder=7))
    ax.text((x0 + x1) / 2, (y0 + y1) / 2, "TUN", ha="center", va="center", fontsize=7, color="white", weight="bold",
            zorder=9)
    # one-way traffic arrows on the deck
    for p0, p1 in (((821.5, 612.0), (821.5, 652.0)), ((830.0, 655.0), (884.0, 655.0)), ((892.5, 652.0), (892.5, 612.0))):
        ax.add_patch(FancyArrowPatch(p0, p1, arrowstyle="-|>", mutation_scale=12, color="#2b5d8a", lw=1.2, ls=":",
                                     zorder=7))
    # skips
    fills = dict(rolloff_skip_rubble="#9a9286", rolloff_skip_wood="#9b6b42", rolloff_skip_green="#6f8f45",
                 rolloff_skip_metal="#6d7884", rolloff_skip="#4d7c86")
    for sk in SKIPS:
        cx, cy = sk["at"]
        lx, ly = (6.18, 2.64) if sk["yaw"] == 0 else (2.64, 6.18)
        ax.add_patch(Rectangle((cx - lx / 2, cy - ly / 2), lx, ly, fc=fills[sk["kind"]], ec="#2b2b2b", lw=0.8,
                               zorder=7))
        ax.text(cx, cy, sk["id"], ha="center", va="center", fontsize=6, color="white", zorder=9)
    # the courtyard: e-waste shed, stair
    for s in STRUCTURES:
        if s["id"] in ("EW", "BANKS", "CMP", "STAIR"):
            x0, y0, x1, y1 = s["at"]
            fc = {"EW": "#7f6f5f", "BANKS": "#5f8a5f", "CMP": "#556a7f", "STAIR": "#c8b07a"}[s["id"]]
            ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, fc=fc, ec="#2b2b2b", lw=1.0, zorder=8))
            ax.text((x0 + x1) / 2, (y0 + y1) / 2, s["id"], ha="center", va="center", fontsize=7, color="white",
                    weight="bold", zorder=9)
    ax.plot([843.0, 843.0, 871.0, 871.0], [630.0, 640.0, 640.0, 630.0], color="#2b2b2b", lw=2.4, zorder=9)
    for s in STRUCTURES:
        if s["kind"] == "point":
            x, y, _ = s["at"]
            ax.plot(x, y, marker="s", ms=8, color="#7b5ea7", mec="white", zorder=10)
            ax.text(x + 1.5, y + 1.5, s["id"], fontsize=7, color="#4b3577", weight="bold", zorder=10)
    # gates
    for gt in GATES:
        x, y = gt["at"]
        col = "#1f78b4" if gt["kind"] == "gate" else "#e31a1c"
        ax.plot(x, y, marker="s" if gt["kind"] == "gate" else "X", ms=10, color=col, mec="white", zorder=11)
        ax.text(x + 2.5, y + 2.5, gt["id"], fontsize=8, color=col, weight="bold", zorder=11)
    # loot
    skip_at = {sk["id"]: sk["at"] for sk in SKIPS}
    for where, at, what, tier in LOOT:
        p = skip_at[at] if isinstance(at, str) else at
        ax.plot(p[0], p[1], marker="o", ms=6, color={"L1": "#f1c40f", "L2": "#e67e22"}.get(tier, "#c0392b"),
                mec="#222", mew=0.6, zorder=13)
    # perches and sight lines
    for name, x, y, eye in PERCHES:
        ax.plot(x, y, marker="^", ms=8, color="#6a3d9a", mec="white", zorder=12)
    for name, tname, dist, ok in checks:
        if (name, tname) in (("deck NW corner", "Road Bridge"), ("deck south edge", "plant gate K7")):
            p = next((x, y) for n, x, y, e in PERCHES if n == name)
            t = next(t for n, t, z in targets if n == tname)
            ax.plot([p[0], t[0]], [p[1], max(t[1], Y0)], color="#c0392b" if ok is None else "#999", lw=1.0, ls="--",
                    zorder=8)
            m = (np.array(p) + np.array([t[0], max(t[1], Y0)])) / 2
            ax.text(m[0], m[1] + 2, f"{dist:.0f} m", fontsize=7, color="#c0392b", zorder=9)
    for s in L["sightlines"]:
        if s["id"] == "L2":
            P = np.array([s["a"], s["b"]])
            ax.plot(P[:, 0], P[:, 1], color="#8e44ad", lw=1.2, ls=":", zorder=8)
            ax.text(P[1, 0] + 4, P[1, 1] + 4, "L2", fontsize=8, color="#8e44ad", zorder=9)
    # approaches
    for path, col, lab in (([(857, 557), (857, 584)], "#1f78b4", "A1 Old Road crossroads"),
                           ([(780, 706), (796, 684), (797, 670)], "#33a02c", "A2 riverside path"),
                           ([(842, 712), (842, 682)], "#ff7f00", "A3 meadow (B1)"),
                           ([(946, 656), (922, 643)], "#6a3d9a", "A4 embankment track")):
        P = np.array(path, float)
        for k in range(len(P) - 1):
            ax.add_patch(FancyArrowPatch(P[k], P[k + 1], arrowstyle="-|>", mutation_scale=12, color=col, lw=2.0,
                                         zorder=12))
        ax.text(P[0, 0] + 2, P[0, 1] + (2 if P[0, 1] < 700 else -6), lab, fontsize=7.5, color=col, zorder=12)
    # scale bar and north
    ax.plot([X1 - 80, X1 - 30], [Y0 + 8, Y0 + 8], color="black", lw=4, solid_capstyle="butt")
    for k in range(6):
        ax.plot([X1 - 80 + k * 10, X1 - 80 + k * 10], [Y0 + 6, Y0 + 10], color="black", lw=1)
    ax.text(X1 - 55, Y0 + 11.5, "50 m", ha="center", fontsize=9)
    ax.annotate("N", xy=(X1 - 12, Y0 + 30), xytext=(X1 - 12, Y0 + 12), ha="center", fontsize=11, weight="bold",
                arrowprops=dict(arrowstyle="-|>", color="black"))
    from matplotlib.lines import Line2D
    handles = [
        Line2D([], [], color="#3f6b4a", lw=2.0, label="perimeter fence (see question 2)"),
        Line2D([], [], marker="s", color="#1f78b4", ls="", ms=8, label="gate"),
        Line2D([], [], marker="X", color="#e31a1c", ls="", ms=8, label="breach"),
        Rectangle((0, 0), 1, 1, fc="#b7b2a6", ec="#3b362f", label="ring deck +2.5 (one way)"),
        Rectangle((0, 0), 1, 1, fc="none", ec="#5a5246", hatch="////", label="covered bays under the deck (2.15 m)"),
        Rectangle((0, 0), 1, 1, fc="#8a8376", label="underpass TUN (2.15 m)"),
        Rectangle((0, 0), 1, 1, fc="#9b6b42", ec="#2b2b2b", label="roll-off skips (rims at deck level)"),
        Rectangle((0, 0), 1, 1, fc="#c3beb2", label="service lanes (ground)"),
        Line2D([], [], marker="s", color="#7b5ea7", ls="", ms=8, label="catalog building or kit (GHUT, BOOM, HZ, OFF)"),
        Line2D([], [], marker="^", color="#6a3d9a", ls="", ms=8, label="perch"),
        Line2D([], [], marker="o", color="#c0392b", ls="", ms=6, label="loot L3 (orange L2, yellow L1)"),
        Line2D([], [], color="#c0392b", lw=1, ls="--", label="sight line: clear"),
        Line2D([], [], color="#8e44ad", lw=1.2, ls=":", label="layout sight line L2"),
    ]
    ax.legend(handles=handles, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=8, framealpha=0.95)
    ax.set_xlim(X0, X1)
    ax.set_ylim(Y0, Y1)
    ax.set_aspect("equal")
    ax.grid(color="white", lw=0.4, alpha=0.6)
    ax.set_title("Container park (recycling park, L2; e-waste shed L3): phase-A site plan "
                 "(design metres; x east, y north; pad at +1.2)", fontsize=12)
    # ------------------------------------------------------------------ the section (north-south through x = 857)
    sec = fig.add_axes([0.03, 0.04, 0.74, 0.22])
    sec.set_facecolor("#f2f0ea")
    g = "#8d8678"
    sec.fill_between([583, 683], [-1.0, -1.0], [0.0, 0.0], color="#b9b29f", zorder=1)
    # south deck with the underpass, the courtyard and the shed, the north deck with its bays, a skip, the lane
    sec.add_patch(Rectangle((607, CLEAR), 15, DECK - CLEAR, fc=g, ec="#333", zorder=3))
    sec.add_patch(Rectangle((647, CLEAR), 6, DECK - CLEAR, fc=g, ec="#333", zorder=3))
    sec.add_patch(Rectangle((653, 0), 9, DECK, fc="#a79f8f", ec="#333", zorder=3))
    for x in (647.2, 652.6):
        sec.add_patch(Rectangle((x, 0), 0.4, CLEAR, fc="#6b6457", ec="none", zorder=3))
    sec.add_patch(Rectangle((630, 0), 10, 4.0, fc="none", ec="#4b3f33", lw=1.4, zorder=3))
    sec.plot([630, 640], [4.0, 4.5], color="#4b3f33", lw=2.4, zorder=4)
    sec.add_patch(Rectangle((662.2, 0.0), 2.64, 2.4, fc="#9b6b42", ec="#333", zorder=3))
    sec.add_patch(Rectangle((592, 0), 15, 0.01, fc=g, zorder=3))
    sec.plot([680, 680], [0, 2.0], color="#3f6b4a", lw=2.0, zorder=4)
    sec.plot([586, 586], [0, 2.0], color="#3f6b4a", lw=2.0, zorder=4)
    for x, z, lab in ((614.5, DECK + 0.3, "south deck +2.5 over the underpass (2.15 clear)"),
                      (635.0, 4.8, "e-waste shed 4.0-4.5"), (654.0, DECK + 0.3, "north deck: bays (2.15) + fill"),
                      (667.5, 1.2, "skip, rim 2.4"), (673.0, 0.3, "service lane"), (596.0, 0.3, "south yard")):
        sec.text(x, z, lab, fontsize=7.5, ha="center", zorder=5)
    for z, lab in ((DECK + 1.1, "railings 1.1"), (2.2, "mantle 2.2"), (5.65, "jet 5.65 (Light)")):
        sec.axhline(z, color="#c0392b" if "jet" in lab else "#999", lw=0.8, ls=":", zorder=2)
        sec.text(683.5, z, lab, fontsize=7, va="center", color="#555")
    sec.set_xlim(583, 694)
    sec.set_ylim(-1.0, 7.0)
    sec.set_aspect(3.0)
    sec.set_xlabel("y (north)  -  section at x = 857, heights above the pad (m), heights x3", fontsize=8)
    sec.tick_params(labelsize=7)
    fig.savefig(os.path.join(HERE, "plan.png"))
    # ------------------------------------------------------------------ data out
    out = dict(
        about="The container park's phase-A plan (plan.py writes this file). Design metres: x east, y north, z up "
              "from the pad (+1.2 on the map). Phase B builds the site from it.",
        site=SITE, pad=PAD, deck=DECK, clear=CLEAR, ring_out=RING_OUT, ring_in=RING_IN,
        structures=STRUCTURES, skips=SKIPS, gates=GATES,
        loot=[dict(where=w, at=at, what=what, tier=t) for w, at, what, t in LOOT],
        perches=[dict(name=n, at=(x, y), eye=e) for n, x, y, e in PERCHES],
    )
    with open(os.path.join(HERE, "plan.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print("TRAVEL to K9 (straight line, sprint %.1f m/s)" % SPRINT)
    for sid, name, dist, sec_ in sorted(times, key=lambda t: t[2]):
        print(f"  {sid} {name}: {dist:.0f} m, {sec_:.0f} s")
    print("SIGHT")
    for name, tname, dist, ok in checks:
        print(f"  {name} -> {tname}: {dist:.0f} m, {'clear' if ok is None else 'blocked by ' + ok}")
    print("SKIPS", len(SKIPS), "LOOT", len(LOOT), "L3", sum(1 for x in LOOT if x[3] == "L3"))


if __name__ == "__main__":
    main()
