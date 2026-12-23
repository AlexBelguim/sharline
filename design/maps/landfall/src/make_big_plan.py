"""Draws big_plan.png, big_heat.png and big_section.png from big_layout.py and prints what the plan measures.

    cd design/maps/landfall/src && python make_big_plan.py
"""
import math
import os

import matplotlib
matplotlib.use("Agg")
import matplotlib.patheffects as pe
import matplotlib.pyplot as plt
import numpy as np
from matplotlib.colors import LightSource
from matplotlib.patches import Circle, Polygon, Rectangle
from matplotlib.path import Path

import big_layout as B
import story_layout as S

OUT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INK = "#23303a"
N = 800
g = np.linspace(0, B.SIZE, N)
X, Y = np.meshgrid(g, g)
Z = B.height(X, Y)
halo = [pe.withStroke(linewidth=2.6, foreground="white")]
CROP = dict(maize="#d9bd55", wheat="#e6d58a", hay="#cfd887", pasture="#9cc873", ploughed="#b98d64")
ROAD = dict(high=("#4d5057", "#8d9096"), street=("#5b5e65", "#a9abb0"), lane=("#8b7d64", "#d9ccb0"), track=("#8d7450", "#c0a57b"), path=("#8d8d8d", "#dddddd"))


def inside(poly):
    return Path(poly).contains_points(np.c_[X.ravel(), Y.ravel()]).reshape(X.shape)


def ground():
    rgb = np.empty(X.shape + (3,))
    rgb[:] = matplotlib.colors.to_rgb("#a5cd7f")
    for (x0, y0, x1, y1), crop in B.FIELDS:
        rgb[(X > x0) & (X < x1) & (Y > y0) & (Y < y1)] = matplotlib.colors.to_rgb(CROP[crop])
    r = np.random.default_rng(3)
    for w in B.WOODS:
        m = inside(w)
        rgb[m] = matplotlib.colors.to_rgb("#5f9a58")
    d = np.hypot(X - 180, Y - 341)
    rgb[d < 66] = matplotlib.colors.to_rgb("#cdc6b4")
    shade = LightSource(315, 42).shade_rgb(rgb, Z, vert_exag=2.2, dx=1, dy=1, blend_mode="soft")
    rd = B.line_dist((X, Y), B.RIVER)
    shade[rd < 16] = matplotlib.colors.to_rgb("#d8cda6")
    shade[rd < 12] = matplotlib.colors.to_rgb("#58b3cc")
    return shade


def road(ax, kind, w, pts, z=6):
    e, f = ROAD[kind]
    k = 0.72
    ax.plot(*zip(*pts), color=e, lw=(w + 3) * k, zorder=z, solid_capstyle="round", solid_joinstyle="round")
    ax.plot(*zip(*pts), color=f, lw=w * k, zorder=z + .1, solid_capstyle="round", solid_joinstyle="round")


def base(ax):
    ax.imshow(ground(), origin="lower", extent=(0, B.SIZE, 0, B.SIZE), interpolation="bilinear")
    r = np.random.default_rng(9)
    for w in B.WOODS:
        p = Path(w)
        a = np.array(w)
        q = r.uniform(a.min(0), a.max(0), (int(np.prod(np.ptp(a, axis=0)) / 210), 2))
        q = q[p.contains_points(q)]
        q = q[B.line_dist((q[:, 0], q[:, 1]), B.RIVER) > 18]
        ax.scatter(q[:, 0], q[:, 1], s=r.uniform(9, 26, len(q)), c="#3f7d45", edgecolors="#2c5c38", linewidths=.4, zorder=4)
    for _, k, w, pts in B.ROADS + B.STREETS:
        road(ax, k, w, pts)
    ax.plot(*zip(*B.HIGHWAY), color="#3f434b", lw=18, zorder=7)
    ax.plot(*zip(*B.HIGHWAY), color="#d6b34a", lw=.9, ls=(0, (6, 5)), zorder=7.1)
    t0, t1 = B.RAIL_TUNNEL
    for pts, ls in (([B.RAIL[0], t0], "-"), ([t0, t1], ":"), ([t1] + B.RAIL[2:], "-")):
        ax.plot(*zip(*pts), color="#5b4a3c", lw=5, zorder=7.2, ls=ls, alpha=1 if ls == "-" else .55)
        if ls == "-":
            ax.plot(*zip(*pts), color="#e9e3d5", lw=2.4, ls=(0, (1.2, 1.2)), zorder=7.3)
    for _, _, _, a, b in S.BRIDGES:
        a, b = B.o(a), B.o(b)
        ax.plot([a[0], b[0]], [a[1], b[1]], color=INK, lw=8, zorder=7.4, solid_capstyle="butt")
        ax.plot([a[0], b[0]], [a[1], b[1]], color="#e3d6b8", lw=5.5, zorder=7.5, solid_capstyle="butt")
    off = np.array([B.OFF, B.OFF])
    for c, yaw, w, d, st, kind, n, _ in S.lots() + S.CLOSE_LOTS:
        ax.add_patch(Polygon(np.array(S.lot_rect(c, yaw, w, d)) + off, fc="#c9604d", ec=INK, lw=.45, zorder=8))
    for c, yaw, w, d in S.row_modules():
        ax.add_patch(Polygon(np.array(S.lot_rect(c, yaw, w, d)) + off, fc="#efeade", ec=INK, lw=.45, zorder=8))
    for _, c, yaw, w, d, *_ in S.SQUARE_FRONTS:
        ax.add_patch(Polygon(np.array(S.lot_rect(c, yaw, w, d)) + off, fc="#c9604d", ec=INK, lw=.45, zorder=8))
    ax.add_patch(Polygon(np.array(S.SQUARE_POLY) + off, fc="#ecdcba", ec=INK, lw=.8, zorder=7.8))
    for pid, _, dist, poly, *_ in S.PLACES:
        if pid not in ("P2", "P3", "P7", "P13", "P15", "P16", "P19", "P21", "P23"):
            ax.add_patch(Polygon(np.array(poly) + off, fc=S.DISTRICTS[dist], ec=INK, lw=.6, alpha=.8, zorder=7.9))
    # the Keel: a spine and its ribs, 170 m; the station: train and platforms; the site; glasshouses; services
    a, b = np.array((178., 868.)), np.array((302., 756.))
    u = (b - a) / np.linalg.norm(b - a)
    v = np.array((-u[1], u[0]))
    ax.plot(*zip(a, b), color="#e9e6dc", lw=4, zorder=8.2)
    for k in range(13):
        p = a + (b - a) * k / 12
        h = 21 * math.sin(math.pi * (k + 1.6) / 15) + 5
        ax.plot(*zip(p - v * h, p + v * h), color=INK, lw=3.4, zorder=8.2)
        ax.plot(*zip(p - v * h, p + v * h), color="#e9e6dc", lw=2.0, zorder=8.3)
    for x in range(515, 655, 20):
        ax.add_patch(Rectangle((x, 212), 18, 5, fc="#3f7f86", ec=INK, lw=.5, zorder=8.4))
    for r_ in ((540, 224, 90, 5), (565, 230, 42, 12), (668, 224, 52, 16)):
        ax.add_patch(Rectangle(r_[:2], *r_[2:], fc="#c9604d" if r_[3] > 6 else "#d8d0bf", ec=INK, lw=.5, zorder=8.4))
    x0, y0, x1, y1 = S.CLOSE_SITE
    ax.add_patch(Rectangle((x0 + 200, y0 + 200), x1 - x0, y1 - y0, fc="#dfa545", ec=INK, lw=.6, zorder=7.9, hatch=".."))
    for k in range(3):
        ax.add_patch(Rectangle((425 + k * 26, 728), 20, 62, fc="#cfe8ea", ec=INK, lw=.6, zorder=8))
    for r_ in ((900, 690, 42, 26), (1010, 690, 36, 22), (1050, 640, 46, 14)):
        ax.add_patch(Rectangle(r_[:2], *r_[2:], fc="#7c8893", ec=INK, lw=.6, zorder=8))
    ax.set_xlim(0, B.SIZE)
    ax.set_ylim(0, B.SIZE)
    ax.set_xticks([])
    ax.set_yticks([])


def plan():
    fig, ax = plt.subplots(figsize=(17, 17), dpi=120)
    base(ax)
    for name, pts, _ in B.UNDER:
        ax.plot(*zip(*pts), color="#6a3fb0", lw=2.6, ls=(0, (3, 1.6)), zorder=11)
    ax.text(752, 581, "The Main (underground)", fontsize=8, color="#4d2a8c", rotation=-15, path_effects=halo, zorder=14, ha="center")
    for c in B.wayside():
        ax.add_patch(Circle(c, 3, fc="#f4f1e6", ec=INK, lw=.7, zorder=11.5))
    for key, name, c, r, _ in B.HOT:
        ax.add_patch(Circle(c, r, fc="#e5483d", ec="#b3261e", lw=2.2, alpha=.17, zorder=10))
        ax.add_patch(Circle(c, r, fc="none", ec="#b3261e", lw=2.4, zorder=10.1))
        ax.text(c[0], c[1] + (r + 9 if key != 'C' else -r - 20), f"{key}  {name.upper()}", ha="center", fontsize=14, fontweight="bold", color="#8f1a14", path_effects=halo, zorder=16)
    for name, c, r in B.MID:
        ax.add_patch(Circle(c, r, fc="#f0a73a", ec="#b46d0d", lw=1.6, alpha=.16, zorder=9.8))
        ax.add_patch(Circle(c, r, fc="none", ec="#b46d0d", lw=1.6, zorder=9.9))
        ax.text(c[0], c[1] - 3, name, ha="center", fontsize=9.5, fontweight="bold", color="#6d3f00", path_effects=halo, zorder=15)
    for name, c in B.KEPT:
        ax.add_patch(Circle(c, 5, fc="white", ec=INK, lw=1, zorder=12))
        ax.text(c[0], c[1] + 8, name, ha="center", fontsize=7, color=INK, path_effects=halo, zorder=13)
    for c, _ in B.KEPT_SMALL:
        ax.add_patch(Circle(c, 3.6, fc="#ffd24a", ec=INK, lw=.7, zorder=12))
    for name, c, _ in B.NEW:
        ax.add_patch(Circle(c, 5, fc="#4fc0b0", ec=INK, lw=1, zorder=12))
        ax.text(c[0], c[1] + 8, name, ha="center", fontsize=7.2, color="#0d4a42", path_effects=halo, zorder=13)
    for c in B.SPAWNS:
        ax.add_patch(Circle(c, 9, fc="#3f78d0", ec="white", lw=1.4, zorder=14))
        ax.text(*c, "S", color="white", fontsize=8, fontweight="bold", ha="center", va="center", zorder=15)
    for x, name, c, free, _ in B.EXTRACTS:
        ax.add_patch(Rectangle((c[0] - 11, c[1] - 9), 22, 18, fc="#2ea765" if free else "#1f6b63", ec="white", lw=1.4, zorder=14.5))
        ax.text(*c, x, color="white", fontsize=8, fontweight="bold", ha="center", va="center", zorder=15)
    for name, c in B.NESTS:
        ax.scatter(*c, marker="^", s=80, c="#e5483d", edgecolors="white", linewidths=1.1, zorder=14.6)
    ax.plot([30, 130], [22, 22], color=INK, lw=4, zorder=20)
    ax.text(80, 28, "100 m", ha="center", fontsize=9, path_effects=halo, zorder=20)
    from matplotlib.lines import Line2D
    m = lambda c, k, t, e=INK, s=9: Line2D([], [], marker=k, ls="", mfc=c, mec=e, ms=s, label=t)
    ax.legend(handles=[m("#f3b3ae", "o", "hot place: best loot, most fights", "#b3261e", 13), m("#f9dcb0", "o", "middle place", "#b46d0d", 12),
                       m("white", "o", "village place, already designed"), m("#ffd24a", "o", "small story, already designed", s=7),
                       m("#4fc0b0", "o", "new small place"), m("#f4f1e6", "o", "wayside find (cart, crate, stand)", s=6), m("#3f78d0", "o", "start"), m("#2ea765", "s", "way out, always open"),
                       m("#1f6b63", "s", "way out with a condition"), m("#e5483d", "^", "sniper spot"),
                       Line2D([], [], color="#6a3fb0", ls="--", lw=2.4, label="underground route")],
              loc="upper center", bbox_to_anchor=(.5, -.005), ncol=5, fontsize=10, frameon=False)
    ax.set_title("LANDFALL, the big plan: 1200 x 1200 m, north up", fontsize=18, fontweight="bold", color=INK)
    fig.savefig(os.path.join(OUT, "big_plan.png"), bbox_inches="tight")
    plt.close(fig)


def section():
    fig, axs = plt.subplots(2, 1, figsize=(16, 6.2), dpi=110)
    for ax, (a, b), title, marks in (
            (axs[0], ((40, 318), (1160, 625)), "West to east: the quarry, Silo Farm, the village, the river, the Works, the highway, the moor",
             [(.125, "Quarry"), (.42, "New Close"), (.76, "Water Works"), (.842, "Highway"), (.97, "Moor")]),
            (axs[1], ((640, 1190), (585, 10)), "North to south: the reservoir, the river, the Square, the Halt in its cutting, South Down",
             [(.045, "Reservoir"), (.32, "River"), (.47, "Square"), (.825, "The Halt"), (.95, "South Down")])):
        t = np.linspace(0, 1, 900)
        x, y = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        z = B.height(x, y)
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        ax.fill_between(t * L, -12, z, color="#8fbf6b")
        ax.plot(t * L, z, color=INK, lw=1.6)
        ax.fill_between(t * L, z, 0, where=z < 0, color="#58b3cc")
        for k, n in marks:
            ax.annotate(n, (k * L, float(np.interp(k, t, z)) + 1), (k * L, 58), ha="center", fontsize=10, arrowprops=dict(arrowstyle="-", color=INK, lw=.8))
        ax.set_ylim(-12, 66)
        ax.set_xlim(0, L)
        ax.set_aspect(2)
        ax.set_title(title + " (heights doubled)", fontsize=11, loc="left")
        ax.set_ylabel("m")
    fig.tight_layout()
    fig.savefig(os.path.join(OUT, "big_section.png"))
    plt.close(fig)


def measure():
    P = B.spots()
    c = np.array([p for _, p in P])
    d = np.hypot(*(c[:, None] - c[None]).transpose(2, 0, 1))
    np.fill_diagonal(d, 1e9)
    print("named places", len(P), "nearest: median %.0f m, largest %.0f m (%s)" % (np.median(d.min(1)), d.min(1).max(), P[int(d.min(1).argmax())][0]))
    h = [x[2] for x in B.HOT]
    print("hot to hot", [f"{B.HOT[i][0]}{B.HOT[j][0]} {math.dist(h[i], h[j]):.0f}" for i in range(4) for j in range(i)])
    cx, cy = np.meshgrid(np.arange(25, 1200, 50), np.arange(25, 1200, 50))
    q = np.c_[cx.ravel(), cy.ravel()]
    lots = np.array([B.o(l[0]) for l in S.lots() + S.CLOSE_LOTS])
    near = np.hypot(*(q[:, None] - np.r_[c, lots, np.array(B.wayside())][None]).transpose(2, 0, 1)).min(1)
    for _, m, r in [(0, x[2], x[3]) for x in B.HOT] + B.MID:
        near = np.minimum(near, np.maximum(0, np.hypot(*(q - m).T) - r))
    print("wayside finds", len(B.wayside()))
    print("50 m squares over 50 m from any place: %d of %d; farthest %.0f m at %s" % ((near > 50).sum(), len(q), near.max(), q[near.argmax()]))
    for i in np.argsort(-near)[:14]:
        print("   gap", q[i], round(near[i]))
    print("ground %.0f..%.0f m" % (Z.min(), Z.max()))
    gy, gx = np.gradient(Z, g[1] - g[0])
    print("steeper than 35 deg: %.1f%% of the land" % (100 * (np.hypot(gx, gy) > math.tan(math.radians(35))).mean()))
    s = np.array(B.SPAWNS, float)
    ds = np.hypot(*(s[:, None] - s[None]).transpose(2, 0, 1))
    np.fill_diagonal(ds, 1e9)
    print("starts", len(s), "closest pair %.0f m" % ds.min(), "to nearest hot: %s" % sorted(int(min(math.dist(p, k) for k in h)) for p in B.SPAWNS))
    ex = [e[2] for e in B.EXTRACTS]
    print("start to nearest / median way out", sorted(int(min(math.dist(p, e) for e in ex)) for p in B.SPAWNS), int(np.median([math.dist(p, e) for p in B.SPAWNS for e in ex])))
    for n, p in P + [("start", s_) for s_ in B.SPAWNS]:
        if B.line_dist(p, B.RIVER) < 14 and "ridge" not in n and "Sluice" not in n:
            print("   in the river:", n[:40], p)


if __name__ == "__main__":
    measure()
    plan()
    section()
