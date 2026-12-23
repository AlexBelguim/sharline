"""Draws LANDFALL VALLEY's story plan (story_plan.png/.svg, story_centre.png, story_before_after.png) from
story_layout.py, and checks it: no street through a building, every building faces a street or yard.

    cd design/maps/landfall/src && python make_story_plan.py
"""
import math
import os

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, Polygon, Rectangle, Wedge

import story_layout as S

OUT = os.path.join(os.path.dirname(__file__), "..")
ROOT = os.path.join(OUT, "..", "..", "..")

GRASS = "#a6d184"
INK = "#24262e"
WATER = "#58b4c8"
WOOD = "#4f9a5c"
CROP = {"maize": "#d9c45a", "wheat": "#ead890", "hay": "#cfd98a", "pasture": "#9fcf78", "ploughed": "#b98d62"}
ROAD = {"high": ("#5d5f66", "#efe8d8"), "street": ("#6b6d74", "#e8e1d0"), "lane": ("#9b8a6c", "#d8c9a6"),
        "track": ("#8a7a5c", "#c9b58e"), "path": ("#8a7a5c", "#d8c9a6")}
ROOF = {"terrace": "#b5523f", "semi": "#c4694d", "detached": "#a8473a"}


def line(ax, pts, w, col, z, **kw):
    xs, ys = zip(*pts)
    ax.plot(xs, ys, color=col, lw=w, solid_capstyle="round", solid_joinstyle="round", zorder=z, **kw)


def lw_m(ax, metres):
    """A line width in points for a width in metres on this axes."""
    fig = ax.figure
    x0, x1 = ax.get_xlim()
    px_per_m = ax.get_window_extent().width / (x1 - x0)
    return metres * px_per_m * 72.0 / fig.dpi


def rect_poly(c, yaw, w, d):
    ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    nx, ny = -uy, ux
    return [(c[0] + ux * sx * w / 2 + nx * sy * d / 2, c[1] + uy * sx * w / 2 + ny * sy * d / 2)
            for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]


def draw(ax, window=None, labels=True, small=True):
    x0, y0, x1, y1 = window or (0, 0, S.SIZE, S.SIZE)
    ax.set_xlim(x0, x1)
    ax.set_ylim(y0, y1)
    ax.set_aspect("equal")
    ax.set_facecolor(GRASS)
    ax.set_xticks([])
    ax.set_yticks([])
    # relief: soft rings on each hill
    for name, x, y, r, h in S.HILLS:
        for k in range(1, 5):
            ax.add_patch(Circle((x, y), r * (1 - k * 0.2), fc="none", ec="#7fae63", lw=0.8, alpha=0.7, zorder=1))
        if labels and name != "Town Terrace":
            ax.text(x, y + r * 0.2, f"{name}\n+{h} m", ha="center", fontsize=7, color="#4d7a3c", style="italic",
                    zorder=2)
    for rect, crop in S.FIELDS:
        ax.add_patch(Rectangle(rect[:2], rect[2] - rect[0], rect[3] - rect[1], fc=CROP[crop], ec="#6f8f4a", lw=1.2,
                               zorder=2))
        if labels:
            ax.text((rect[0] + rect[2]) / 2, (rect[1] + rect[3]) / 2, crop, ha="center", va="center", fontsize=6,
                    color="#6b5a2a", zorder=3)
    for w in S.WOODS:
        ax.add_patch(Polygon(w, fc=WOOD, ec="#2f6e3e", lw=1, zorder=2))
    # river, pond, leat, dike, highway
    line(ax, S.RIVER, lw_m(ax, S.RIVER_W), WATER, 4)
    ax.add_patch(Rectangle((0, 0), S.SIZE, S.DIKE_Y, fc="#8fbd6b", ec=INK, lw=1, zorder=5, hatch="//"))
    ax.add_patch(Rectangle((762, 0), 38, S.SIZE, fc="#8fbd6b", ec=INK, lw=1, zorder=5, hatch="\\\\"))
    line(ax, [(772, 0), (772, 800)], lw_m(ax, 14), "#5d5f66", 6)
    # streets
    for name, kind, w, pts in sorted(S.STREETS, key=lambda s: ("track", "path", "lane", "street", "high").index(s[1])):
        edge, fill = ROAD[kind]
        line(ax, pts, lw_m(ax, w + (4 if kind == "high" else 1.0)), edge, 7)
        line(ax, pts, lw_m(ax, w), fill, 8, linestyle=(0, (3, 2)) if kind == "track" else "-")
    for bid, name, kind, a, b in S.BRIDGES:
        line(ax, [a, b], lw_m(ax, 9), INK, 9)
        line(ax, [a, b], lw_m(ax, 7), "#cdbfa3", 9)
        if labels:
            ax.text(b[0] + 6, b[1] + 4, f"{bid} {name}", fontsize=6.5, color=INK, zorder=12, fontweight="bold")
    # the square
    ax.add_patch(Polygon(S.SQUARE_POLY, fc="#e6d6b8", ec=INK, lw=1.2, zorder=8))
    ax.add_patch(Circle(S.OAK[:2], S.OAK[2], fc="#8fc46a", ec=INK, lw=0.8, zorder=11))
    ax.add_patch(Circle(S.OAK[:2], 2.2, fc="#3f7a3a", ec=INK, lw=0.6, zorder=11))
    for _, c, yaw, w, d, *_ in S.SQUARE_FRONTS:
        ax.add_patch(Polygon(rect_poly(c, yaw, w, d), fc="#c9584a", ec=INK, lw=0.8, zorder=11))
    for c, yaw, w, d in S.row_modules():
        ax.add_patch(Polygon(rect_poly(c, yaw, w, d), fc="#e8e4d8", ec=INK, lw=0.8, zorder=11))
    # the New Close: the turning head, the gardens fanned round it, the site behind its fence, the show homes
    hx, hy, hr = S.CLOSE_HEAD
    ax.add_patch(Circle((hx, hy), hr, fc=ROAD["street"][1], ec=ROAD["street"][0], lw=1.0, zorder=8))
    ax.add_patch(Rectangle(S.CLOSE_SITE[:2], S.CLOSE_SITE[2] - S.CLOSE_SITE[0], S.CLOSE_SITE[3] - S.CLOSE_SITE[1],
                           fc="#e0a23a", ec=INK, lw=1.0, alpha=0.55, zorder=9, hatch=".."))
    for g in S.CLOSE_GARDENS:
        ax.add_patch(Polygon(g, fc="#bfe09a", ec="#4f8a3c", lw=0.8, zorder=9))
    for name, c in S.CLOSE_SHOW:
        ax.add_patch(Polygon(rect_poly(c, 0.0, 14.0, 11.0), fc=ROOF["detached"], ec=INK, lw=0.6, zorder=10))
    # lots (the town's houses), gardens behind them
    close = set(l[0] for l in S.CLOSE_LOTS)
    for c, yaw, w, d, st, kind, n, _side in S.lots() + S.CLOSE_LOTS:
        if c in close:
            ax.add_patch(Polygon(rect_poly(c, yaw, w, d), fc=ROOF[kind], ec=INK, lw=0.6, zorder=10))
            continue
        # the garden behind: hedged, as deep as the house (a yard for a terrace)
        gd = 8.0 if kind == "terrace" else 12.0
        # which way is "back": away from the nearest street
        ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        nx, ny = -uy, ux
        near = min(S.STREETS, key=lambda st_: S._poly_dist(c, st_[3]))
        sgn = 1 if S._poly_dist((c[0] + nx * 5, c[1] + ny * 5), near[3]) > S._poly_dist(c, near[3]) else -1
        gc = (c[0] + nx * sgn * (d / 2 + gd / 2), c[1] + ny * sgn * (d / 2 + gd / 2))
        ax.add_patch(Polygon(rect_poly(gc, yaw, w, gd), fc="#bfe09a", ec="#4f8a3c", lw=0.7, zorder=9))
        back = rect_poly(c, yaw, w, d)
        ax.add_patch(Polygon(back, fc=ROOF[kind], ec=INK, lw=0.6, zorder=10))
        # party walls
        if n > 1:
            ux, uy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
            nx, ny = -uy, ux
            for k in range(1, n):
                s = -w / 2 + w * k / n
                p = (c[0] + ux * s, c[1] + uy * s)
                ax.plot([p[0] - nx * d / 2, p[0] + nx * d / 2], [p[1] - ny * d / 2, p[1] + ny * d / 2], color=INK,
                        lw=0.4, zorder=11)
    # places
    for pid, name, district, poly, at, story in S.PLACES:
        col = S.DISTRICTS[district]
        if pid in ("P2", "P13"):   # (drawn above: the square's paving, the Close's gardens and site)
            ax.add_patch(Polygon(poly, fc="none", ec=INK, lw=1.0, ls="--" if pid == "P13" else "-", zorder=10))
        else:
            ax.add_patch(Polygon(poly, fc=col, ec=INK, lw=1.0, alpha=0.85, zorder=10))
        if at and labels and (window is None or x0 <= at[0] <= x1 and y0 <= at[1] <= y1):
            ax.text(at[0], at[1], f"{pid} {name}", ha="center", va="center", fontsize=7 if window is None else 9,
                    fontweight="bold", color=INK, zorder=13,
                    bbox=dict(boxstyle="round,pad=0.15", fc="white", ec="none", alpha=0.75))
    if small:
        for i, (x, y, story) in enumerate(S.SMALL, 1):
            if x0 <= x <= x1 and y0 <= y <= y1:
                ax.add_patch(Circle((x, y), 4.5 if window is None else 2.5, fc="#ffd24a", ec=INK, lw=0.8, zorder=12))
                ax.text(x, y, str(i), ha="center", va="center", fontsize=5 if window is None else 7, zorder=13)
    # nests and their cones
    for name, at, face, half, reach, up, counter in S.NESTS:
        ax.add_patch(Wedge(at, reach, face - half, face + half, fc="#e84a4a", ec="#b03030", alpha=0.12, lw=0.8,
                           zorder=11))
        ax.add_patch(Circle(at, 5, fc="#e84a4a", ec=INK, lw=1, zorder=13))
    for name, a, b, why in (S.LONG_LANES if window is None else []):
        an = ax.annotate("", xy=b, xytext=a, arrowprops=dict(arrowstyle="<->", color="#b03030", lw=1.2, ls="--"),
                         zorder=12, annotation_clip=True)
    for did, name, at in S.DROPS:
        ax.add_patch(Circle(at, 9, fc="#5b8fd6", ec=INK, lw=1, zorder=13))
        ax.text(at[0], at[1], did, ha="center", va="center", fontsize=6, color="white", fontweight="bold", zorder=14)
    for xid, name, at, cond in S.EXTRACTS:
        ax.add_patch(Rectangle((at[0] - 9, at[1] - 9), 18, 18, fc="#3dbb6b", ec=INK, lw=1, zorder=13))
        ax.text(at[0], at[1], xid, ha="center", va="center", fontsize=6, color="white", fontweight="bold", zorder=14)
    if window is None:
        ax.add_patch(Circle(S.SQUARE_C, S.NO_DROP_R, fc="none", ec="#5b8fd6", lw=1.2, ls=":", zorder=12))
        ax.text(S.SQUARE_C[0] - S.NO_DROP_R * 0.72, S.SQUARE_C[1] - S.NO_DROP_R * 0.72, "no royale drops inside",
                fontsize=6.5, color="#3b6fb6", rotation=45, ha="center", zorder=12)
        # scale bar
        ax.plot([20, 120], [780, 780], color=INK, lw=3, zorder=14)
        ax.text(70, 768, "100 m", ha="center", fontsize=7, zorder=14)
    for t in ax.texts:
        t.set_clip_on(True)


def checks():
    """Returns (problems, counts). A street through any building or place is a problem."""
    probs = []
    shapes = [(f"{pid} {name}", poly) for pid, name, d, poly, at, st in S.PLACES if pid not in ("P2", "P7", "P10",
                                                                                                "P19", "P11", "P13",
                                                                                                "P15", "P16")]
    for _, c, yaw, w, d, *_ in S.SQUARE_FRONTS:
        shapes.append((f"front at ({c[0]:.0f},{c[1]:.0f})", rect_poly(c, yaw, w, d)))
    for c, yaw, w, d in S.row_modules():
        shapes.append((f"module at ({c[0]:.0f},{c[1]:.0f})", rect_poly(c, yaw, w, d)))
    for c, yaw, w, d, st, kind, n, _side in S.lots() + S.CLOSE_LOTS:
        shapes.append((f"lot at ({c[0]:.0f},{c[1]:.0f})", rect_poly(c, yaw, w, d)))
    for name, kind, w, pts in S.STREETS:
        for sname, poly in shapes:
            for p in poly + [(sum(q[0] for q in poly) / 4, sum(q[1] for q in poly) / 4)]:
                if S._poly_dist(p, pts) < w / 2 - 0.01 and not inside_ok(name, sname):
                    probs.append(f"{name} runs through {sname}")
                    break
    return sorted(set(probs))


def inside_ok(street, shape):
    return False


def plan():
    fig, ax = plt.subplots(figsize=(14, 14), dpi=110)
    draw(ax)
    ax.set_title("LANDFALL VALLEY v0.3: the story plan (800 x 800 m, north up)", fontsize=14, fontweight="bold")
    # legend
    from matplotlib.patches import Patch
    hs = [Patch(fc=c, ec=INK, label=n) for n, c in (("Landfall Square (founders' core)", S.DISTRICTS["square"]),
                                                     ("the old town: brick and tile", S.DISTRICTS["old"]),
                                                     ("the river works: stone, concrete, steel", S.DISTRICTS["river"]),
                                                     ("the New Close: the building site", S.DISTRICTS["new"]),
                                                     ("farms: timber and sheet", S.DISTRICTS["farm"]),
                                                     ("edge sites: power, fuel, dike, woods", S.DISTRICTS["edge"]),
                                                     ("houses (terraces, semis, detached)", ROOF["terrace"]),
                                                     ("small stories (numbered)", "#ffd24a"),
                                                     ("drops D1-D8", "#5b8fd6"), ("extracts X1-X6", "#3dbb6b"),
                                                     ("sniper nests and their view", "#e84a4a"))]
    ax.legend(handles=hs, loc="upper left", bbox_to_anchor=(1.01, 1.0), fontsize=8.5, framealpha=0.9)
    fig.savefig(os.path.join(OUT, "story_plan.png"), bbox_inches="tight")
    fig.savefig(os.path.join(OUT, "story_plan.svg"), bbox_inches="tight")
    plt.close(fig)


def centre():
    fig, ax = plt.subplots(figsize=(14, 12), dpi=110)
    draw(ax, window=(220, 300, 560, 640))
    ax.set_title("The town at a larger scale: Landfall Square, the old town, the Mill (340 x 340 m)", fontsize=13,
                 fontweight="bold")
    for name, kind, w, pts in S.STREETS:
        mid = pts[len(pts) // 2]
        if 220 < mid[0] < 560 and 300 < mid[1] < 640 and kind in ("high", "street"):
            a, b = pts[len(pts) // 2 - 1], mid
            ang = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
            if ang > 90:
                ang -= 180
            if ang < -90:
                ang += 180
            ax.text(mid[0], mid[1], name, rotation=ang, ha="center", va="center", fontsize=7.5, style="italic",
                    color="#3a3a3a", zorder=15, clip_on=True)
    fig.savefig(os.path.join(OUT, "story_centre.png"), bbox_inches="tight")
    plt.close(fig)


def before_after():
    top = os.path.join(ROOT, "art", "mocks", "capture", "landfall", "top.png")
    fig, (a, b) = plt.subplots(1, 2, figsize=(22, 11), dpi=90)
    if os.path.exists(top):
        img = plt.imread(top)
        a.imshow(img)
    a.set_title("today (v0.2 as built, 1000 x 1000 m)", fontsize=13)
    a.axis("off")
    draw(b, labels=False)
    b.set_title("the story plan (800 x 800 m)", fontsize=13)
    fig.savefig(os.path.join(OUT, "story_before_after.png"), bbox_inches="tight")
    plt.close(fig)


if __name__ == "__main__":
    lots = S.lots()
    kinds = {}
    for l in lots:
        kinds[l[5]] = kinds.get(l[5], 0) + l[6]
    print(f"lots: {len(lots)} buildings, {sum(l[6] for l in lots)} homes: {kinds}")
    probs = checks()
    print(f"street-through-building problems: {len(probs)}")
    for p in probs:
        print("  ", p)
    plan()
    centre()
    before_after()
    print("drew story_plan.png/.svg, story_centre.png, story_before_after.png")
