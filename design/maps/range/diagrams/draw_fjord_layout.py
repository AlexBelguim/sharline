"""Top-down layout of the FJORD RANGE (ice moon, polar night), to scale, from fjord_layout.py.

Run:  python draw_fjord_layout.py      -> fjord_layout.png (next to this script)
Panel A: the whole site with the tunnel, the shore, sight lines and the sky directions.
Panel B: the core (HQ, deck, side ranges, grenade yard, arena, Recoil Lab, course) on a 2 m grid.
"""
import math
import os

import matplotlib.pyplot as plt
from matplotlib.gridspec import GridSpec
from matplotlib.lines import Line2D
from matplotlib.patches import Polygon, Wedge, Arc

import fjord_layout as F
import layout_data as Y
from draw_common import C, TIER_COLORS, rect, circle, metric_grid, scale_bar, save

HERE = os.path.dirname(os.path.abspath(__file__))

K = dict(C)
K.update({
    "rock": "#7D8794", "water": "#4F7FA8", "ice": "#CDEBF7", "snow": "#F1F5FA", "berm_snow": "#C9D4E0",
    "hq": "#E8DFC9", "side": "#DCE6F2", "arena": "#FBE6D2", "grenade": "#EFE2EE", "course": "#D3EEE8",
    "amber": "#F2A53A", "target": "#FF5A2E", "holo": "#22C7B8", "tunnel": "#B8C2CF", "nest": "#B7D9F0",
    "flood": "#F5B700",
})


def poly(ax, pts, fc, ec="none", lw=0.6, z=1, alpha=1.0, hatch=None):
    p = Polygon(pts, closed=True, facecolor=fc, edgecolor=ec, lw=lw, zorder=z, alpha=alpha, hatch=hatch)
    ax.add_patch(p)
    return p


def label(ax, x, y, s, fs=7, weight="bold", color=None, rot=0, ha="center", va="center", box=False, z=30):
    kw = {}
    if box:
        kw["bbox"] = dict(boxstyle="square,pad=0.2", fc="white", ec="none", alpha=0.85)
    ax.text(x, y, s, fontsize=fs, weight=weight, color=color or K["ink"], rotation=rot, ha=ha, va=va,
            zorder=z, clip_on=True, **kw)


def draw_terrain(ax, detail):
    poly(ax, F.ROCK, K["rock"], ec=K["ink"], lw=0.8, z=1, hatch=None if detail else "..")
    poly(ax, F.WATER, K["water"], ec=K["ice"], lw=F.SHORE_ICE_W * (0.9 if detail else 0.35), z=1)
    if not detail:
        label(ax, -64, 230, "MOUNTAINSIDE\n(cliff 60-140 m)", fs=7, color="white", rot=90)
        label(ax, 110, 200, "THE FJORD\n(open water,\nshore ice)", fs=8, color="white")
        label(ax, 0, 330, "NORTH CLIFF", fs=6.5, color="white")


def draw_main_range(ax, detail):
    # field, berms, tunnel
    rect(ax, F.FIELD, fc=K["snow"], lw=0.8, z=2)
    rect(ax, F.BERM_W, fc=K["berm_snow"], lw=0.6, z=2, hatch="////" if detail else None)
    rect(ax, F.BERM_E, fc=K["berm_snow"], lw=0.6, z=2, hatch="////" if detail else None)
    rect(ax, F.TUNNEL, fc=K["tunnel"], ec=K["ink"], lw=0.9, z=2, ls=(0, (4, 2)))
    if not detail:
        label(ax, 0, 455, "TUNNEL\n18 x 8 m\nlit, in the\ncliff", fs=6.5)
        label(ax, -19, 160, "SNOW BERM 4 m", fs=5.5, rot=90, weight="normal")
        label(ax, 19, 160, "SNOW BERM 4 m", fs=5.5, rot=90, weight="normal")
        label(ax, 0, 150, "MAIN FIELD\n32 m wide\npacked snow", fs=7)
    # distance lines (+ the tunnel's 400 / 500)
    for d in list(F.DISTANCE_LINES) + F.TUNNEL_LINES:
        if detail and d > 80:
            continue
        x0, x1 = (-9, 9) if d > 305 else (-16, 16)
        ax.plot([x0, x1], [d, d], color=K["ink"], lw=0.5, ls="--", zorder=3)
        ax.text(x0 - 0.8, d, f"{d} m", fontsize=6, ha="right", va="center", zorder=6)
    # lane lines to 100 m
    for lx in F.LANE_LINE_X:
        ax.plot([lx, lx], [0, min(F.LANE_LINES_TO, 80 if detail else 999)], color=K["holo"], lw=0.5,
                alpha=0.8, zorder=3)
    # targets
    for kind, x, y, lab in F.LONG_TARGETS:
        if detail and y > 80:
            continue
        if kind == "dummy":
            t = Y.tier_of(lab)
            ax.plot(x, y, "o", ms=2.8, color=TIER_COLORS[t - 1] if t else "white", mec=K["ink"], mew=0.3, zorder=7)
        else:
            ax.plot(x, y, "s", ms=2.3, color=K["steel"], zorder=7)
    # floodlight masts
    for mx, my in F.FLOOD_MASTS:
        if detail and my > 80:
            continue
        ax.plot(mx, my, "*", ms=7 if detail else 5, color=K["flood"], mec=K["ink"], mew=0.4, zorder=8)
        if detail:
            t0, t1 = (130, 230) if mx > 0 else (-50, 50)
            ax.add_patch(Wedge((mx, my), 22, t0, t1, facecolor=K["flood"], alpha=0.10, zorder=3))
    # deck, nest, recoil lab, range control
    rect(ax, F.DECK, fc=K["deck"], lw=1.0, z=4)
    rect(ax, F.DECK_ROOF, fc="none", lw=0.6, ls=(0, (4, 3)), z=4)
    rect(ax, F.SNIPER_NEST, fc=K["nest"], alpha=0.55, ec=K["ink"], lw=0.8, z=5)
    rect(ax, F.RANGE_CONTROL, fc="#C9CCD3", lw=0.6, z=5)
    rect(ax, F.RECOIL_LAB, fc=K["recoil"], lw=0.6, z=4)
    for w in Y.RECOIL_WALLS:
        rect(ax, w, fc=K["ink"], lw=0.3, z=5)
    if not detail:
        label(ax, 26, 34, "RECOIL\nLAB", fs=5.5, weight="normal", va="bottom")


def draw_side_ranges(ax, detail):
    rect(ax, F.WEST_CONCOURSE, fc="#E7EDF4", lw=1.0, z=4)
    rect(ax, F.DECK_LINK_W, fc="#E7EDF4", lw=0.6, z=4)
    for s in F.SIDE_RANGES:
        x0, x1 = s["x0"], s["x1"]
        rect(ax, (x0, F.SIDE_YARD_Y[0], x1, F.SIDE_YARD_Y[1]), fc=K["side"], lw=0.6, z=3)
        rect(ax, (x0, F.SIDE_BACKDROP[0], x1, F.SIDE_BACKDROP[1]), fc=K["graphite"], lw=0.3, z=4)
        for xw in (x0, x1):
            rect(ax, (xw - 0.2, F.SIDE_YARD_Y[0], xw + 0.2, F.SIDE_BACKDROP[1]), fc=K["ink"], lw=0.2, z=5)
        if not detail:
            continue
        ax.plot([x0 + 6, x0 + 6], [-12, 24], color=K["glass"], lw=1.4, zorder=5)
        label(ax, x0 + 6, 20.6, s["id"] + "\n" + s["drill"], fs=5.5, box=True)
        for bid, xb in s["booths"].items():
            h = Y.AIM_PAD_SIZE / 2
            rect(ax, (xb - h, F.SIDE_PAD_Y - h, xb + h, F.SIDE_PAD_Y + h), fc=K["teal"], alpha=0.45, ec=K["teal"], z=6)
            ax.text(xb, F.SIDE_PAD_Y - 1.6, bid, fontsize=5.5, ha="center", va="center", zorder=7)
            d = s["drill"]
            if d == "GRIDSHOT":
                g = F.GRID
                rect(ax, (xb + g["backing"][0], g["backing"][1], xb + g["backing"][2], g["backing"][3]),
                     fc=K["graphite"], lw=0.2, z=6)
                for dx in g["cols_dx"]:
                    ax.plot(xb + dx, g["plane_y"], "o", ms=2.0, color=K["target"], zorder=8)
            elif d == "TRACKING":
                t = F.TRACK
                ax.plot([xb - t["half_range"], xb + t["half_range"]], [t["band_y"]] * 2, color=K["target"], lw=2.0,
                        zorder=6)
                ax.plot([xb - 2.6, xb + 2.6], [12.0, 12.0], color=K["target"], lw=1.0, ls=":", zorder=6)
            elif d == "REACTION":
                r_ = F.REACT
                rect(ax, (xb - r_["half_w"], r_["panel_y"] - 0.15, xb + r_["half_w"], r_["panel_y"] + 0.15),
                     fc=K["target"], lw=0.3, z=6)
                rect(ax, (xb - 2.2, 9.0, xb - 1.2, 9.6), fc=K["graphite"], lw=0.2, z=6)
                rect(ax, (xb + 1.2, 9.0, xb + 2.2, 9.6), fc=K["graphite"], lw=0.2, z=6)
            elif d == "FLICK":
                p = F.PRECISION
                for ry in p["rails_y"]:
                    rect(ax, (xb - p["rail_half_w"], ry - 0.15, xb + p["rail_half_w"], ry + 0.15), fc=K["graphite"],
                         lw=0.2, z=6)
                for (fx, fy) in [(-2.0, 7.0), (1.6, 12.0), (-1.0, 17.0), (2.2, 3.0)]:
                    ax.plot(xb + fx, fy, "o", ms=1.6, color=K["target"], zorder=8)
    if detail:
        label(ax, -50, -14.5, "WEST CONCOURSE (covered, lit windows): booth pads A/B under the roof", fs=6.5)
        label(ax, -48, 28.5, "SIDE RANGES S1-S4: 12 x 30 m open-air yards, 5 m walls, dark holo backdrop at 24-26 m",
              fs=6.5, box=True)
    else:
        label(ax, -48, 9, "SIDE\nRANGES\nS1-S4", fs=6.5)


def draw_arena(ax, detail):
    rect(ax, F.ARENA, fc=K["arena"], lw=1.0, z=3)
    rect(ax, F.ARENA_BACKSTOP, fc=K["berm_snow"], lw=0.6, z=3, hatch="////" if detail else None)
    rect(ax, F.ARENA_STAND, fc="#E8D2BC", lw=0.9, z=4)
    rect(ax, F.DECK_LINK_E, fc=K["deck"], lw=0.6, z=4)
    rect(ax, F.HOLO_SCOREBOARD, fc=K["holo"], ec=K["holo"], lw=1.5, z=6)
    if not detail:
        label(ax, 53, 30, "ARENA\n46 x 60 m", fs=6.5)
        return
    sx, sy = F.ARENA_SPOTS["main"]
    for (a, b, c, d) in F.ARENA_COVER:
        rect(ax, (a, b, c, d), fc=K["graphite"], lw=0.2, z=5)
    x0, y0, x1, y1, z = F.ARENA_PLATFORM
    rect(ax, (x0, y0, x1, y1), fc="#D9B48F", lw=0.6, z=5)
    label(ax, (x0 + x1) / 2, y1 + 1.0, f"platform {z} m", fs=5, weight="normal")
    x0, y0, x1, y1, z = F.ARENA_TOWER
    rect(ax, (x0, y0, x1, y1), fc="#C4936A", lw=0.6, z=5)
    label(ax, (x0 + x1) / 2, y1 + 1.0, f"tower {z} m", fs=5, weight="normal")
    band_col = {"close": "#2F7BFF", "mid": "#8C3CFF", "far": "#E39A1E", "high": K["target"]}
    for band, pads in F.ARENA_PADS.items():
        for (px, py, pz) in pads:
            circle(ax, px, py, 0.9, fc=band_col[band], ec=K["ink"], lw=0.3, z=7, alpha=0.85)
    for r_, txt in [(16, "16 m"), (32, "32 m"), (56, "56 m")]:
        ax.add_patch(Arc((sx, sy), 2 * r_, 2 * r_, theta1=10, theta2=170, color=K["ink"], lw=0.5, ls=(0, (3, 3)),
                         zorder=6))
        ax.text(sx + r_ * math.cos(math.radians(14)), sy + r_ * math.sin(math.radians(14)), txt, fontsize=5,
                zorder=7)
    for name, (ax_, ay) in F.ARENA_SPOTS.items():
        ax.plot(ax_, ay, marker="^", ms=5 if name == "main" else 3.5, color=K["teal"], zorder=9)
    label(ax, 53, -6.5, "ARENA STAND (+1.5 m, roofed)", fs=6)
    label(ax, 53, 66.8, "HOLO SCOREBOARD 24 m wide, z 7-15", fs=6, color=K["holo"], box=True)
    label(ax, 37, 56, "ARENA\n46 x 60 m", fs=7)


def draw_grenade_yard(ax, detail):
    rect(ax, F.GRENADE_YARD, fc=K["grenade"], lw=1.0, z=3)
    rect(ax, F.THROW_DECK, fc="#D8C6D6", lw=0.6, z=4)
    rect(ax, F.GRENADE_PATH, fc=K["path"], lw=0.4, z=4)
    if not detail:
        label(ax, -54, -44, "GRENADE\nYARD", fs=6.5)
        return
    x0, y0, x1, y1, z = F.BALCONY
    rect(ax, (x0, y0, x1, y1), fc="#BFA6BC", lw=0.6, z=5)
    rect(ax, F.LAUNCHER_LANE, fc="#E6D6E4", lw=0.4, z=4, ls=(0, (3, 2)))
    for px, py in F.LAUNCHER_PLATES:
        ax.plot(px, py, "s", ms=3.0, color=K["steel"], zorder=8)
    tx, ty, _ = F.THROW_SPOTS["T2 pitch"]
    for r_ in F.THROW_RINGS:
        ax.add_patch(Arc((tx, ty), 2 * r_, 2 * r_, theta1=162, theta2=198, color=K["holo"], lw=0.7, zorder=5))
        ax.text(tx - r_ - 0.4, ty + 0.3, f"{r_}", fontsize=4.8, color=K["holo"], ha="right", zorder=6)
    bx, by = F.BLAST_PIT
    for name, r_ in F.BLAST_RINGS.items():
        circle(ax, bx, by, r_, ec=K["target"] if "smoke" not in name else K["steel"], lw=0.6, z=6,
               ls="-" if "smoke" not in name else (0, (2, 2)))
    for dx, dy in F.BLAST_DUMMIES:
        ax.plot(dx, dy, "o", ms=2.4, color=K["T2"], mec=K["ink"], mew=0.3, zorder=8)
    label(ax, bx, by - 9.0, "BLAST PIT  rings 0.9 / 3.0 / 4.5 / 7.5 m", fs=5.2, weight="normal", box=True)
    rect(ax, F.KILL_HOUSE, fc="#CFC6BA", lw=1.0, z=5)
    xs = F.KILL_HOUSE_SPLIT_X
    rect(ax, (xs - 0.15, F.KILL_HOUSE[1], xs + 0.15, F.KILL_HOUSE[3]), fc=K["ink"], lw=0.2, z=6)
    rect(ax, (F.KILL_HOUSE[0], F.KILL_HOUSE[1], xs, F.KILL_HOUSE[3]), fc="none", lw=0, hatch="xx", z=6)
    for kind, (a, b, c, d) in F.KILL_HOUSE_OPENINGS:
        ax.plot([a, c], [b, d], color="white" if kind == "door" else K["glass"], lw=3.0, zorder=7,
                solid_capstyle="butt")
    for dx, dy in F.KILL_HOUSE_DUMMIES:
        ax.plot(dx, dy, "o", ms=2.4, color=K["T3"], mec=K["ink"], mew=0.3, zorder=8)
    label(ax, -58, -30.6, "KILL HOUSE 16 x 10 m (W room roofed, E open-top)", fs=5.2, weight="normal", box=True)
    x0, y0, x1, y1, h = F.LOB_WALL
    rect(ax, (x0, y0, x1, y1), fc=K["ink"], lw=0.2, z=6)
    for dx, dy in F.LOB_DUMMIES:
        ax.plot(dx, dy, "o", ms=2.4, color=K["T1"], mec=K["ink"], mew=0.3, zorder=8)
    label(ax, -45.7, -21.0, "LOB WALL 3 m", fs=5, weight="normal")
    for name, (sx_, sy_, sz) in F.THROW_SPOTS.items():
        ax.plot(sx_, sy_, marker="<", ms=4.5, color=K["teal"], zorder=9)
        ax.text(sx_ + 0.9, sy_ + 1.2, name.split()[0], fontsize=5, va="center", weight="bold", zorder=9)
    label(ax, -58, -67.6, "LAUNCHER LANE plates 15 / 30 / 45 m", fs=5.2, weight="normal")
    label(ax, -77, -24.5, "GRENADE YARD 52 x 44 m", fs=6.5, ha="left")


def draw_hq_and_course(ax, detail):
    rect(ax, F.HQ_BLOCK, fc=K["hq"], lw=1.2, z=3)
    rect(ax, F.READY_ROOM, fc=K["ready"], lw=1.0, z=4)
    rect(ax, F.WEST_HALL, fc=K["ready"], lw=0.5, z=4)
    rect(ax, F.EAST_HALL, fc=K["ready"], lw=0.5, z=4)
    lx, ly, lr = F.LANDING_PAD
    circle(ax, lx, ly, lr, fc="#D5D8DE", lw=0.8, z=3)
    rect(ax, F.COURSE_AREA, fc="#EEF7F5", ec=K["teal"], lw=0.8, ls=(0, (6, 3)), z=2)
    for p in F.COURSE_PATH:
        rect(ax, p, fc=K["path"], lw=0.5, z=3)
    for name, r_, z0, z1, note in F.COURSE:
        fc = K["course"]
        if "WALL" in name or "TOWER" in name:
            fc = "#9FD8CC"
        if "inlet" in note or "pit" in name:
            fc = K["water"]
        rect(ax, r_, fc=fc, lw=0.6, z=4)
    (x0, y0, z0), (x1, y1, z1) = F.ZIPLINE
    ax.plot([x0, x1], [y0, y1], color=K["coral"], lw=1.2, zorder=8)
    if not detail:
        label(ax, 0, -35, "HQ /\nREADY\nROOM", fs=6)
        label(ax, 114, -16, "MOVEMENT\nCOURSE", fs=6.5)
        return
    for x, y in F.SPAWNS:
        ax.plot(x, y, marker="^", ms=4, color=K["teal"], zorder=8)
    x, y, r = F.OPS_TABLE
    circle(ax, x, y, r, fc=K["holo"], alpha=0.35, lw=0.8, z=5)
    label(ax, 0, -27, "HOLO\nOPS TABLE", fs=5)
    label(ax, 0, -33.5, "READY ROOM 36 x 30 m (The Yard's, unchanged)", fs=6.5)
    label(ax, 0, -39.0, "SPAWN SP1-SP10", fs=5, weight="normal")
    label(ax, 3, -51, "HQ SHELL 54 x 50 m\n(cream panels, graphite\nframes, teal strips)", fs=6)
    label(ax, 0, -82, "DROP-POD PAD (visual)", fs=6)
    for name, r_, h in F.MANTLE_WALLS + [F.SLIDE_GATE, F.FINAL_BOX]:
        rect(ax, r_, fc=K["teal"], lw=0.3, z=5)
    rect(ax, F.START_GRID, fc=K["teal"], alpha=0.35, ec=K["teal"], lw=0.8, z=5)
    for sx_, sy_ in F.START_SPOTS:
        ax.plot(sx_, sy_, marker="^", ms=3.2, color=K["teal"], zorder=8)
    for name, (a, b, c, d) in F.CHECKPOINTS.items():
        ax.plot([a, c], [b, d], color=K["coral"], lw=1.4, zorder=9)
        ax.text(c + 0.5, d + 0.5, name, fontsize=5, color=K["coral"], weight="bold", zorder=9)
    for name, r_, z0, z1, note in F.COURSE:
        if name in ("CORNER", "S2 PLATFORM", "START GATE"):
            continue
        cx, cy = (r_[0] + r_[2]) / 2, (r_[1] + r_[3]) / 2
        rot = 90 if (r_[3] - r_[1]) > (r_[2] - r_[0]) * 1.4 else 0
        ax.text(cx, cy, name, fontsize=4.6, ha="center", va="center", rotation=rot, zorder=9,
                color="white" if "inlet" in note else K["ink"])
    label(ax, x0 + 2.2, (y0 + y1) / 2, f"ZIPLINE {F.zipline_length():.0f} m", fs=5, color=K["coral"], rot=90)
    (a, b, _), (c, d, _) = F.WATER_OPTION["zip_to_floe"]
    ax.plot([a, c], [b, d], color=K["coral"], lw=1.0, ls=(0, (3, 2)), zorder=8)
    fx0, fy0, fx1, fy1 = F.WATER_OPTION["floe"]
    rect(ax, (fx0, fy0, fx1, fy1), fc=K["ice"], ec=K["ink"], lw=0.5, z=6, ls=(0, (3, 2)))
    label(ax, 163, 57, "option: zip to\nan ice floe", fs=5, weight="normal", color="white")
    label(ax, 114.5, 25.5, "MOVEMENT COURSE (The Yard's, whole, +50 m E; jet gap = water inlet)", fs=6, box=True)


def draw_sight_lines(ax):
    """Bays and nest into the tunnel; the arena stand's fan."""
    for b in (F.BAYS[0], F.BAYS[-1]):
        for tx in (-4.5, 4.5):
            ax.plot([b["xc"], tx], [0, 500], color=K["amber"], lw=0.5, ls=(0, (6, 3)), zorder=6)
    nx, ny = F.NEST_SPOTS[0]
    ax.plot([nx, 0], [ny, 500], color=K["nest"], lw=0.9, zorder=6)
    sx, sy = F.ARENA_SPOTS["main"]
    for tx, ty in [(30, 60), (76, 60)]:
        ax.plot([sx, tx], [sy, ty], color=K["amber"], lw=0.5, ls=(0, (2, 2)), zorder=6)


def sky_inset(fig, rect_):
    ax = fig.add_axes(rect_, projection="polar")
    ax.set_theta_zero_location("N")
    ax.set_theta_direction(-1)
    ax.set_rlim(90, -10)
    ax.set_yticks([60, 30, 0])
    ax.set_yticklabels(["60", "30", "0 (horizon)"], fontsize=5)
    ax.set_xticks([math.radians(a) for a in range(0, 360, 45)])
    ax.set_xticklabels(["N\n(downrange)", "NE", "E\n(fjord)", "SE", "S\n(HQ)", "SW", "W\n(cliff)", "NW"], fontsize=6)
    ax.set_facecolor("#0F1B33")
    # aurora band
    a0, a1 = F.AURORA_ARC
    th = [math.radians(a) for a in range(int(a0), 360 + int(a1) + 1, 2)]
    ax.fill_between(th, 20, 60, color="#2EE6A6", alpha=0.35, lw=0)
    ax.text(math.radians(340), 66, "aurora", color="#2EE6A6", fontsize=6, ha="center")
    p = F.PLANET
    ax.plot(math.radians(p["azimuth_deg"]), p["elevation_deg"], "o", ms=26, color="#3C8FD8", mec="#9FD6FF", mew=1.2)
    ax.text(math.radians(p["azimuth_deg"]) + 0.38, p["elevation_deg"] + 4, "PLANET\n32 deg wide", color="white",
            fontsize=6, ha="center")
    s = F.SUNS
    ax.plot(math.radians(s["azimuth_deg"]), s["elevation_deg"], "o", ms=8, color="#FFB547")
    ax.text(math.radians(s["azimuth_deg"]), s["elevation_deg"] - 1, "twin suns\n7 deg below", color="#FFB547",
            fontsize=5.5, ha="center", va="top")
    mc = {"range_moon": "#B6BAAE", "ocean_moon": "#5CC4C0", "desert_moon": "#E0A660"}
    for name, (az, el, dia) in F.MOONS.items():
        ax.plot(math.radians(az), el, "o", ms=dia * 2.2, color=mc[name])
        ax.text(math.radians(az), el + 7, name.replace("_", " "), color=mc[name], fontsize=5.5, ha="center")
    ax.tick_params(colors="#AFC3DC", labelsize=5.5)
    ax.grid(color="#AFC3DC", alpha=0.25)
    ax.set_title("Sky from the deck (azimuth, elevation deg)", fontsize=8, pad=14)


def main():
    fig = plt.figure(figsize=(27, 17))
    gs = GridSpec(2, 2, width_ratios=[0.78, 2.25], height_ratios=[1.0, 0.34], wspace=0.05, hspace=0.10, figure=fig)
    # ---- A: whole site
    axA = fig.add_subplot(gs[:, 0])
    draw_terrain(axA, False)
    draw_main_range(axA, False)
    draw_side_ranges(axA, False)
    draw_arena(axA, False)
    draw_grenade_yard(axA, False)
    draw_hq_and_course(axA, False)
    draw_sight_lines(axA)
    x0, y0, x1, y1 = F.SITE_BOUNDS
    axA.set_xlim(x0, x1)
    axA.set_ylim(y0, y1)
    axA.set_aspect("equal")
    metric_grid(axA, 10, 50, fs=7)
    axA.set_title("A. Whole site to scale (grid 10 m, labels 50 m)", fontsize=10, loc="left")
    rect(axA, (-100, -105, 170, 80), fc="none", ec=K["coral"], lw=1.0, ls=(0, (5, 3)), z=20)
    axA.text(-98, 82, "panel B", fontsize=7, color=K["coral"], va="bottom")
    scale_bar(axA, 100, -96, 50, fs=7, h=4)
    axA.text(-96, 505, "sight lines (amber): bays B1 / B8\nand nest N1 into the tunnel's\n500 m line", fontsize=6,
             color="white", ha="left", va="top", zorder=30)
    axA.annotate("", xy=(60, 140), xytext=(20, 100),
                 arrowprops=dict(arrowstyle="-|>", color="#9FD6FF", lw=1.6))
    axA.text(62, 143, "planet-shine\nfrom NE (az 45)", fontsize=6, color="white", ha="left")
    # ---- B: core
    axB = fig.add_subplot(gs[0, 1])
    draw_terrain(axB, True)
    draw_main_range(axB, True)
    draw_side_ranges(axB, True)
    draw_arena(axB, True)
    draw_grenade_yard(axB, True)
    draw_hq_and_course(axB, True)
    for i, b in enumerate(F.BAYS):
        axB.text(b["xc"], -2.5, b["id"], fontsize=5.2, ha="center", va="center", weight="bold", zorder=20)
    for i, (nx, ny) in enumerate(F.NEST_SPOTS):
        axB.plot(nx, ny, marker="^", ms=3.5, color="#1F6FB2", zorder=21)
    label(axB, -13, 5.0, "SNIPER NEST N1-N4\n(deck roof, z 4.6)", fs=5.2, z=22, box=True)
    label(axB, 8, -7.0, "MAIN DECK: bays B1-B8 (3.5 m), Range Control", fs=5.6, z=22)
    label(axB, 0, 70, "MAIN FIELD (to 300 m + tunnel to 500 m)\nholo lane lines to 100 m, flood masts every 50 m",
          fs=6.2, box=True)
    label(axB, -20, 50, "W berm", fs=5, rot=90, weight="normal")
    label(axB, 19.4, 50, "E berm", fs=5, rot=90, weight="normal")
    label(axB, 26, 14, "RECOIL\nLAB", fs=5.5)
    label(axB, -94, -40, "CLIFF\n(mountainside)", fs=7, color="white", rot=90)
    label(axB, 166, -40, "FJORD", fs=8, color="white", rot=90)
    axB.set_xlim(-100, 170)
    axB.set_ylim(-105, 80)
    axB.set_aspect("equal")
    metric_grid(axB, 2, 10, fs=7)
    axB.set_title("B. Core: HQ and Ready Room, main deck and near field, side ranges, grenade yard, arena, Recoil Lab, "
                  "movement course (grid 2 m, labels 10 m)", fontsize=10, loc="left")
    scale_bar(axB, -96, 62, 20, fs=6, h=1.0)
    # ---- C: key numbers
    axC = fig.add_subplot(gs[1, 1])
    axC.axis("off")
    rows = [
        ("Frame", "as The Yard: origin = centre of the main firing line, X east, Y north (downrange), Z up. "
                  "Bevy (x, y, z) = (X, Z, -Y). Data: fjord_layout.py (imports layout_data.py)."),
        ("MAIN RANGE", "deck x -20..30 (8 bays x 3.5 m, Range Control, Recoil R1/R2), field 32 x 305 m between 4 m snow "
                       "berms, lanes to 50 m (tracks), holo lane lines to 100 m, gallery 100 m, core line 200 m, "
                       "300 m line on the flanks, TUNNEL 18 x 8 m with 400 / 500 m lines. Sniper nest N1-N4 on the roof."),
        ("SIDE RANGES", "4 x (12 x 30 m) open-air yards off the west concourse, 2 booths each (8 drill spots): "
                        "S1 GRIDSHOT, S2 FLICK, S3 TRACKING, S4 REACTION (any drill in any range)."),
        ("ARENA", "46 x 60 m, raised stand (3 spots), 24 pop-up pads: close 8-16 m, mid 16-32 m, far 32-56 m, "
                  "+3 high (2.5 / 5 m); 9 cover pieces; holo scoreboard 24 m wide over the backstop."),
        ("GRENADE YARD", "52 x 44 m against the cliff: throw deck + balcony (3.5 m), distance arcs 5-40 m, kill house "
                         "16 x 10 m (doors, windows), lob wall 3 m, blast pit rings 0.9 / 3 / 4.5 / 7.5 m, launcher "
                         "plates. Throw spots: T1 launcher, T2 pitch, T3 kill house, T4 lob wall, T5 balcony (+3.5 m)."),
        ("COURSE", f"The Yard's 213 m loop, whole, moved +50 m E to the shore; the jet gap is a water inlet. Zipline "
                   f"{F.zipline_length():.0f} m. Option: a zip out to an ice floe."),
        ("Walks (sprint 7 m/s)", "spawn -> bay ~35 m (5 s), -> nest ~60 m, -> side pads 40-80 m, -> throw deck 55-85 m, "
                                 "-> arena stand ~65 m, -> course start ~130 m (19 s)."),
    ]
    yy = 0.99
    for k_, v in rows:
        axC.text(0.0, yy, k_, fontsize=8.3, weight="bold", va="top", transform=axC.transAxes)
        axC.text(0.105, yy, v, fontsize=8.3, va="top", transform=axC.transAxes)
        yy -= 0.125
    handles = [
        Line2D([0], [0], marker="^", color="w", markerfacecolor=K["teal"], ms=8, label="spawn / shooter spot"),
        Line2D([0], [0], marker="o", color="w", markerfacecolor=K["T2"], ms=7, label="halo dummy (tier colour)"),
        Line2D([0], [0], marker="s", color="w", markerfacecolor=K["steel"], ms=7, label="steel plate"),
        Line2D([0], [0], marker="*", color="w", markerfacecolor=K["flood"], ms=11, label="floodlight mast"),
        Line2D([0], [0], marker="o", color="w", markerfacecolor="#8C3CFF", ms=7, label="arena pop-up pad"),
        Line2D([0], [0], color=K["holo"], lw=2, label="holo line / board"),
        Line2D([0], [0], color=K["amber"], lw=1.5, ls="--", label="sight line"),
        Line2D([0], [0], color=K["coral"], lw=2, label="zipline / checkpoint"),
    ]
    axC.legend(handles=handles, loc="lower left", bbox_to_anchor=(0.0, -0.06), fontsize=7.5, frameon=True, ncol=8)
    fig.canvas.draw()
    pa = axA.get_position()
    sky_inset(fig, [pa.x1 - 0.10, pa.y1 - 0.25, 0.105, 0.16])
    top = max(axA.get_position().y1, axB.get_position().y1)
    fig.text(pa.x0, top + 0.025, "FJORD RANGE (ice moon, polar night): top-down layout, metres, to scale "
             "(phase 1 plan)", fontsize=16, weight="bold", ha="left", va="bottom")
    save(fig, os.path.join(HERE, "fjord_layout.png"), dpi=130)


if __name__ == "__main__":
    main()
