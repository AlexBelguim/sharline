"""Draws the fill plan's marked-up top-down images over the Blender renders (render_topdown.py).

    python markup.py            (after render_topdown.py --view whole and --view showhome, and analyse.py)

Writes into ../:
    fill_zones_map.jpg        the whole map: zones numbered and coloured, the recommended pieces, existing POIs,
                              the sites other agents own, spawns, extracts and the exposed stretches of likely routes
    culdesac_now.jpg          the Showhome surroundings today: the loop, the pad, the stubs
    estate_V1.jpg             the two ways to continue the estate round the Showhome (proposals.VARIANTS)
    estate_V2.jpg
"""
import json
import math
import os
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.patheffects as pe  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.patches import Circle, Polygon, Rectangle  # noqa: E402
from PIL import Image, ImageEnhance  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import proposals as P  # noqa: E402

BRIEF = os.path.normpath(os.path.join(HERE, ".."))
RENDERS = os.path.join(BRIEF, "renders")
ROOT = P.ROOT
L = json.load(open(os.path.join(ROOT, "assets", "maps", "extraction", "data", "layout_build.json"), encoding="utf-8"))
DPI = 100
OUT = dict(white="#ffffff", ink="#1b1b1b", panel="#f4f1ea", red="#d62828", green="#2b9348", blue="#1d4e89")
STATE = dict(enterable=("#f4a261", "enterable (interior, L2 loot)"), closed=("#7b8794", "closed: facade, garden, car; no interior"),
             shell=("#e9c46a", "under construction (walkable shell)"), slab=("#cfcfcf", "foundation slab"))
HALO = [pe.withStroke(linewidth=3.2, foreground="white")]
HALO_DARK = [pe.withStroke(linewidth=3.0, foreground="#111111")]


def base(view, desat=0.75, dark=0.92):
    meta = json.load(open(os.path.join(RENDERS, f"topdown_{view}.json")))
    im = Image.open(os.path.join(RENDERS, f"topdown_{view}.jpg")).convert("RGB")
    im = ImageEnhance.Color(im).enhance(desat)
    im = ImageEnhance.Brightness(im).enhance(dark)
    return np.asarray(im), meta


def figure(view, panel_px, desat=0.75, dark=0.92):
    img, meta = base(view, desat, dark)
    x0, y0, x1, y1 = meta["rect"]
    h, w = img.shape[:2]
    fig = plt.figure(figsize=((w + panel_px) / DPI, h / DPI), dpi=DPI, facecolor=OUT["panel"])
    ax = fig.add_axes([0, 0, w / (w + panel_px), 1])
    ax.imshow(img, extent=[x0, x1, y0, y1], origin="upper", interpolation="lanczos")
    ax.set_xlim(x0, x1)
    ax.set_ylim(y0, y1)
    ax.set_axis_off()
    side = fig.add_axes([w / (w + panel_px), 0, panel_px / (w + panel_px), 1])
    side.set_axis_off()
    side.set_xlim(0, 1)
    side.set_ylim(0, 1)
    return fig, ax, side, meta


def lw_m(meta, metres):
    """A line width in points that is `metres` wide on the image."""
    return metres * meta["ppm"] * 72.0 / DPI


def label(ax, x, y, s, size=11, color="#111111", halo=HALO, **kw):
    ax.text(x, y, s, fontsize=size, color=color, path_effects=halo, zorder=kw.pop("zorder", 30), **kw)


def poly(ax, pts, **kw):
    ax.add_patch(Polygon(np.asarray(pts, float), closed=True, **kw))


def line(ax, pts, **kw):
    pts = np.asarray(pts, float)
    ax.plot(pts[:, 0], pts[:, 1], solid_capstyle=kw.pop("cap", "round"), **kw)


def centroid(pts):
    pts = np.asarray(pts, float)
    return pts[:, 0].mean(), pts[:, 1].mean()


def draw_piece(ax, meta, typ, geom, colour, z=12):
    if typ == "bldg":
        poly(ax, geom, facecolor=colour, edgecolor="white", lw=1.0, zorder=z)
    elif typ == "low":
        g = np.asarray(geom, float)
        if len(g) > 2 and np.allclose(g[0], g[-1]) is False and len(g) >= 4:
            poly(ax, g, facecolor="none", edgecolor=colour, lw=2.0, zorder=z)
        else:
            line(ax, g, color=colour, lw=max(2.0, lw_m(meta, 0.8)), zorder=z)
    elif typ == "vehicle":
        poly(ax, geom, facecolor="#222222", edgecolor=colour, lw=1.2, zorder=z + 1)
    elif typ == "tree":
        ax.add_patch(Circle(geom, 2.6, facecolor="#4f772d", edgecolor="white", lw=0.6, zorder=z))
    elif typ == "hedge":
        line(ax, geom, color="#2d6a4f", lw=max(2.5, lw_m(meta, 2.0)), zorder=z)
    elif typ == "ditch":
        line(ax, geom, color="#4cc9f0", lw=max(2.0, lw_m(meta, 1.6)), ls=(0, (3, 2)), zorder=z)
    elif typ == "sandbags":
        line(ax, geom, color="#c9a66b", lw=max(2.5, lw_m(meta, 1.0)), zorder=z)
    elif typ == "soft":
        poly(ax, geom, facecolor=colour, alpha=0.35, edgecolor=colour, lw=1.4, hatch="////", zorder=z)
    elif typ == "fence":
        poly(ax, geom, facecolor="none", edgecolor="#333333", lw=1.3, ls="--", zorder=z)


# ------------------------------------------------------------------ whole map
def whole_map():
    A = np.load(os.path.join(BRIEF, "_work", "analysis.npz"))
    J = json.load(open(os.path.join(BRIEF, "data", "analysis.json")))
    fig, ax, side, meta = figure("whole", 1150, desat=0.55, dark=0.85)
    # sites other agents own
    plant = next(p for p in L["pois"] if p["id"] == "PLANT")["poly"]
    for o in P.OWNED:
        g = o["poly"] or plant
        if "Showhome" in o["name"]:
            continue
        poly(ax, g, facecolor="none", edgecolor="white", lw=1.6, hatch="xx", alpha=0.75, zorder=8)
    poly(ax, P.rect(310, 685, 483, 908), facecolor="none", edgecolor="white", lw=1.6, hatch="xx", alpha=0.75, zorder=8)
    poly(ax, P.rect(330, 620, 410, 671), facecolor="none", edgecolor="white", lw=1.6, hatch="xx", alpha=0.75, zorder=8)
    # exposed stretches of the likely routes (before)
    xs, ys = A["xs"], A["ys"]
    cover_d, op = A["cover_d"], A["open"]
    for r in J["routes"]:
        pts = np.asarray(r["path"], float)
        for a, b in zip(pts[:-1], pts[1:]):
            m = (a + b) / 2
            i = int(np.clip((m[0] - xs[0]) / 2.0, 0, len(xs) - 1))
            j = int(np.clip((m[1] - ys[0]) / 2.0, 0, len(ys) - 1))
            exposed = cover_d[j, i] > 20.0 and op[j, i]
            ax.plot([a[0], b[0]], [a[1], b[1]], color=OUT["red"] if exposed else "#ffffff",
                    lw=3.2 if exposed else 1.0, alpha=0.95 if exposed else 0.35, zorder=9, solid_capstyle="round")
    # zones
    for z in P.ZONES:
        for key in ("poly", "poly2"):
            if key not in z:
                continue
            g = z[key]
            poly(ax, g, facecolor=z["colour"], alpha=0.22 if z["kind"] != "coord" else 0.12, edgecolor="none", zorder=10)
            poly(ax, g, facecolor="none", edgecolor=z["colour"], lw=3.0, ls="-" if z["kind"] != "coord" else "--",
                 zorder=11)
        for typ, geom, lab in z["pieces"]:
            draw_piece(ax, meta, typ, geom, z["colour"])
        cx, cy = centroid(z["poly"])
        anchor = dict(bridgehead=(745, 528), linefarm=(950, 588), dikefarm=(300, 178), camp=(950, 718),
                      market=(96, 652), junction=(842, 152), logging=(700, 1000), chapel=(170, 560),
                      flanks=(276, 835)).get(z["key"], (cx, cy))
        ax.add_patch(Circle(anchor, 15, facecolor=z["colour"], edgecolor="white", lw=2.5, zorder=20))
        ax.text(*anchor, str(z["n"]), ha="center", va="center", fontsize=17, fontweight="bold", color="white",
                path_effects=HALO_DARK, zorder=21)
        label(ax, anchor[0] + 19, anchor[1] - 4, z["name"], size=13, fontweight="bold", zorder=21)
    # the mid-field cover pass
    for mid, typ, geom, lab, why in P.MIDFIELD:
        draw_piece(ax, meta, typ, geom, "#ffffff", z=18)
        if typ in ("hedge", "ditch"):
            line(ax, geom, color="#ffffff", lw=1.0, zorder=18.5)
        cx, cy = centroid(geom)
        ax.text(cx + 6, cy + 6, mid, fontsize=11, fontweight="bold", color="#111111", zorder=24,
                bbox=dict(boxstyle="round,pad=0.15", fc="#ffffff", ec="#111111", lw=0.8))
    # the cul-de-sac area
    poly(ax, P.rect(242, 576, 532, 690), facecolor="none", edgecolor="white", lw=3.0, ls=(0, (6, 3)), zorder=19)
    ax.add_patch(Circle((560, 650), 15, facecolor="#111111", edgecolor="white", lw=2.5, zorder=20))
    ax.text(560, 650, "A", ha="center", va="center", fontsize=17, fontweight="bold", color="white", zorder=21)
    label(ax, 579, 646, "Showhome estate\n(variants V1/V2)", size=13, fontweight="bold", va="center", zorder=21)
    # existing POIs, crossings, spawns, extracts
    names = dict(SHOWHOME="Showhome", WORKSITE="Worksite", FARM="Farm", HUT="Forester's Hut", CONTAINER="Container Park",
                 PLANT="Water Treatment Plant", SUBSTATION="Substation", STORAGE="Self-Storage", GAS="Gas Station",
                 SLUICE="Sluice House")
    off = dict(SHOWHOME=(-60, -40), WORKSITE=(-40, 70), CONTAINER=(-50, 52), PLANT=(-60, 0), STORAGE=(-45, 75),
               GAS=(-30, 45), SUBSTATION=(-40, -56), SLUICE=(18, 10), FARM=(-40, 52), HUT=(-30, 30))
    for p in L["pois"]:
        dx, dy = off.get(p["id"], (0, 0))
        x, y = p["node"][0] + dx, p["node"][1] + dy
        ax.text(x, y, names[p["id"]], fontsize=12.5, fontweight="bold", color="#111111", zorder=25,
                bbox=dict(boxstyle="round,pad=0.25", fc="white", ec="#111111", lw=1.0, alpha=0.92))
    for k, c in L["crossings"].items():
        ax.add_patch(Circle(c["at"], 9, facecolor="none", edgecolor="#ffd166", lw=2.2, zorder=22))
        label(ax, c["at"][0] + 11, c["at"][1] + 8, f"{k} {c['name']}", size=10.5, color="#3d2c00", zorder=22)
    label(ax, 279, 531, "chapel", size=10, zorder=22)
    for s in L["spawns"]:
        x0, y0, x1, y1 = s["rect"]
        poly(ax, P.rect(x0, y0, x1, y1), facecolor="#3a86ff", edgecolor="white", lw=1.2, alpha=0.9, zorder=22)
        tx, ty = (x0 + x1) / 2, (y0 + y1) / 2
        tx = min(max(tx, 25), 1270)
        ty = min(max(ty, 25), 1085)
        label(ax, tx + (8 if x0 < 20 else -18 if x1 > 1280 else -8), ty + (10 if y0 < 20 else -18 if y1 > 1080 else 0),
              s["id"], size=12, color="#0b3d91", fontweight="bold", zorder=23)
    for x in L["extracts"]:
        ax.add_patch(Circle(x["at"], 10, facecolor=OUT["green"], edgecolor="white", lw=2, zorder=22))
        ax.text(*x["at"], x["id"], ha="center", va="center", fontsize=9, color="white", fontweight="bold", zorder=23)
    # title
    ax.text(-10, 1112, "SHARD/LINE extraction map: empty areas and the fill plan (phase A, nothing built)",
            fontsize=20, fontweight="bold", color="white", path_effects=HALO_DARK, va="top", zorder=30)
    ax.text(-10, 1094, "top-down render of the current build; north up; grid-free; 1 px = 0.5 m", fontsize=12,
            color="white", path_effects=HALO_DARK, va="top", zorder=30)
    # scale bar
    ax.add_patch(Rectangle((1080, -10), 200, 4, color="white", zorder=30))
    ax.add_patch(Rectangle((1080, -10), 100, 4, color="#111111", zorder=31))
    label(ax, 1080, -2, "0", size=10)
    label(ax, 1170, -2, "100", size=10)
    label(ax, 1260, -2, "200 m", size=10)

    # side panel
    s = side
    y = 0.975
    s.text(0.04, y, "Fill zones (recommended pick)", fontsize=17, fontweight="bold", va="top")
    y -= 0.03
    def badge(yy, colour, txt):
        s.plot([0.07], [yy], "o", ms=26, mfc=colour, mec="#333333", mew=1.2)
        s.text(0.07, yy, txt, ha="center", va="center", fontsize=13, fontweight="bold", color="white",
               path_effects=HALO_DARK)

    for z in P.ZONES:
        badge(y - 0.012, z["colour"], str(z["n"]))
        s.text(0.12, y, f"{z['name']}  ({z['loot']})", fontsize=13, fontweight="bold", va="top")
        s.text(0.12, y - 0.018, z["pick"] + ("  [note for the worksite owner]" if z["kind"] == "coord" else ""),
               fontsize=11.5, va="top")
        y -= 0.045
    badge(y - 0.012, "#111111", "A")
    s.text(0.12, y, "Showhome estate", fontsize=13, fontweight="bold", va="top")
    s.text(0.12, y - 0.018, "continues the estate, drops the loop and the pad: estate_V1/V2.jpg", fontsize=11.5,
           va="top")
    y -= 0.05
    s.plot([0.07], [y - 0.012], "s", ms=20, mfc="white", mec="#111111", mew=1.2)
    s.text(0.07, y - 0.012, "M", ha="center", va="center", fontsize=11, fontweight="bold")
    s.text(0.12, y, "Mid-field cover pass (M1-M13)", fontsize=13, fontweight="bold", va="top")
    s.text(0.12, y - 0.018, "hedges, ditches, bales, wrecks aimed at the exposed runs left over", fontsize=11.5,
           va="top")
    y -= 0.05
    s.text(0.04, y, "Symbols", fontsize=15, fontweight="bold", va="top")
    y -= 0.035
    items = [
        ("line", OUT["red"], 3.2, "exposed stretch of a likely route (> 20 m from any cover)"),
        ("line", "#ffffff", 1.2, "likely route (shortest sprint path, 46 rotations)"),
        ("hatch", "white", 0, "site owned by another agent: untouched"),
        ("box", "#3a86ff", 0, "spawn zone S1-S8"), ("dot", OUT["green"], 0, "extract X1-X6"),
        ("ring", "#ffd166", 0, "crossing"), ("box", "#555555", 0, "new building / vehicle (zone colour)"),
        ("line", "#2d6a4f", 3, "new hedge-bank"), ("dash", "#4cc9f0", 2.5, "new ditch (crouch cover)"),
        ("line", "#c9a66b", 3, "sandbag line"), ("dot", "#4f772d", 0, "new tree (orchard)"),
    ]
    for kind, col, lw, text in items:
        if kind in ("line", "dash"):
            s.plot([0.05, 0.11], [y - 0.008, y - 0.008], color=col if col != "#ffffff" else "#888888", lw=lw,
                   ls="--" if kind == "dash" else "-", transform=s.transAxes)
        elif kind == "hatch":
            s.add_patch(Rectangle((0.05, y - 0.016), 0.06, 0.016, facecolor="#999999", edgecolor="white",
                                  hatch="xx", transform=s.transAxes))
        elif kind == "box":
            s.add_patch(Rectangle((0.05, y - 0.016), 0.06, 0.016, facecolor=col, transform=s.transAxes))
        elif kind == "dot":
            s.plot([0.08], [y - 0.008], "o", ms=12, mfc=col, mec="white")
        elif kind == "ring":
            s.plot([0.08], [y - 0.008], "o", ms=12, mfc="none", mec=col, mew=2.5)
        s.text(0.13, y, text, fontsize=11.5, va="top")
        y -= 0.022
    st, sa, sm = J["stats"], J["stats_after"], J["summary"]
    f0, f1 = J["spawn_first_loot_s"], J["spawn_first_loot_after_s"]
    y -= 0.005
    s.text(0.04, y, "Today -> with the plan (analyse.py)", fontsize=15, fontweight="bold", va="top")
    y -= 0.03
    for t in (f"open ground within 20 m of cover: {round(100 * st['within_20m'])} % -> {round(100 * sa['within_20m'])} %",
              f"exposed metres on likely routes (weighted): {sm['weighted_exposed_m_before']} -> "
              f"{sm['weighted_exposed_m_after']}",
              f"longest exposed run on a route: {sm['longest_run_before']} m -> {sm['longest_run_after']} m",
              f"open ground > 150 m from any POI: {st['over_150m_from_content_ha']} ha -> "
              f"{sa['over_150m_from_content_ha']} ha",
              "spawn -> first loot (s): " + ", ".join(f"{k} {f0[k]}->{f1[k]}" for k in f0 if f0[k] != f1[k]),
              "(after = the recommended pick of zones 1-8, M1-M13 and option B)"):
        s.text(0.05, y, t, fontsize=11.5, va="top")
        y -= 0.022
    fig.savefig(os.path.join(BRIEF, "fill_zones_map.jpg"), dpi=DPI, facecolor=fig.get_facecolor(),
                pil_kwargs=dict(quality=90))
    plt.close(fig)


# ------------------------------------------------------------------ Showhome surroundings
SH_LABELS = [
    ((370, 646), "Showhome v3 core\n(TDM arena, 6 m hedges)", "center"),
    ((396, 760), "extension: worksite + apartments\n(owned by the v3 session)", "center"),
    ((396, 701), "extension: 3 homes + park", "center"),
    ((560, 540), "Old Road (avenue)", "center"),
    ((605, 568), "to C2 Road Bridge", "left"),
    ((279, 521), "chapel crossroads", "center"),
    ((575, 640), "F_VERGE wheat", "center"),
]


def sh_common(ax, meta):
    for (x, y), t, ha in SH_LABELS:
        label(ax, x, y, t, size=12, ha=ha, va="center", fontweight="bold", zorder=26)
    poly(ax, P.rect(330, 620, 410, 671), facecolor="none", edgecolor="white", lw=1.4, ls=":", zorder=7)
    poly(ax, P.rect(310, 685, 483, 830), facecolor="none", edgecolor="white", lw=1.4, ls=":", zorder=7)
    poly(ax, P.rect(290, 671, 450, 685), facecolor="none", edgecolor="white", lw=1.4, ls=":", zorder=7)
    label(ax, 300, 688, "v3 public street (fixed)", size=10.5, zorder=26)
    # scale bar
    ax.add_patch(Rectangle((200, 506), 50, 1.6, color="white", zorder=30))
    ax.add_patch(Rectangle((200, 506), 25, 1.6, color="#111111", zorder=31))
    label(ax, 200, 510, "0", size=10)
    label(ax, 222, 510, "25", size=10)
    label(ax, 245, 510, "50 m", size=10)


def removed(ax, meta, extra=(), light=False):
    for name, pts in list(P.REMOVE["roads"]) + list(extra):
        line(ax, pts, color=OUT["red"], lw=2.6, ls=(0, (4, 3)), zorder=14)
    for g in P.REMOVE["pads"]:
        if light:      # the pad is trimmed; what replaces it is drawn on top
            poly(ax, g, facecolor="#7fb069", alpha=0.35, edgecolor="none", zorder=6)
            poly(ax, g, facecolor="none", edgecolor=OUT["red"], lw=1.0, ls=(0, (2, 3)), zorder=6)
            continue
        poly(ax, g, facecolor=OUT["red"], alpha=0.10, edgecolor="none", zorder=6)
        poly(ax, g, facecolor="none", edgecolor=OUT["red"], lw=1.0, hatch="\\\\", alpha=0.6, zorder=6)
    for r in ((256, 620, 260, 630), (460, 662, 464, 673), (478, 632, 484, 638)):
        poly(ax, P.rect(*r), facecolor="none", edgecolor=OUT["red"], lw=2.0, zorder=14)
        line(ax, [(r[0] - 2, r[1] - 2), (r[2] + 2, r[3] + 2)], color=OUT["red"], lw=2.0, zorder=14)
        line(ax, [(r[0] - 2, r[3] + 2), (r[2] + 2, r[1] - 2)], color=OUT["red"], lw=2.0, zorder=14)


def culdesac_now():
    fig, ax, side, meta = figure("showhome", 820, desat=0.85, dark=0.97)
    sh_common(ax, meta)
    notes = [
        ((252, 645), "west link"), ((491, 645), "east link"), ((300, 607), "old front street (behind the lock-ups)"),
        ((372, 606), "stub into the hedge"), ((258, 585), "West Gate gravel spur"),
        ((505, 580), "dirt loop"), ((262, 700), "gravel stub"), ((488, 694), "gravel stub"),
        ((300, 640), "pad (v3 far-field ground)"), ((420, 640), "pad"),
        ((264, 616), "X2 marker + greybox truck"), ((466, 660), "greybox box"), ((484, 628), "greybox box"),
        ((262, 760), "bare dirt pad"), ((505, 760), "bare dirt pad"),
    ]
    removed(ax, meta)
    line(ax, P.FRONT_ST_EAST, color="#ffb703", lw=2.6, ls=(0, (4, 3)), zorder=14)
    for (x, y), t in notes:
        label(ax, x, y, t, size=11, color=OUT["red"] if "X2" not in t else OUT["green"], zorder=27)
    ax.add_patch(Circle((264, 628), 10, facecolor="none", edgecolor=OUT["green"], lw=2.5, zorder=20))
    ax.text(190 + 4, 828, "Showhome surroundings today", fontsize=20, fontweight="bold", va="top", color="white",
            path_effects=HALO_DARK, zorder=30)
    s = side
    y = 0.965
    s.text(0.05, y, "What makes it read wrong", fontsize=17, fontweight="bold", va="top")
    y -= 0.04
    text = [
        "The v3 core turns its back on the old front street: its",
        "homes face an inner drive that opens north onto the v3",
        "public street, and its lock-ups back onto the south hedge.",
        "",
        "The extraction builder kept the layout's front street",
        "(y 612) and joined the public street's two open ends to it",
        "(SH_LINK_W / SH_LINK_E). The result is a loop round the",
        "core that serves no door.",
        "",
        "Inside the loop the core's own standalone ground shows",
        "outside its hedges: an empty pad 160 x 71 m (black in",
        "the review renders).",
        "",
        "Leftovers of the layout sketch: the central-street stub",
        "(8 m into the hedge), the West Gate gravel spur and the",
        "parallel site track, two back-road stubs, the dirt verge",
        "loop, and three greybox vehicle boxes (one is X2's truck).",
        "",
        "Both sides of the extension are bare dirt pads.",
    ]
    for t in text:
        s.text(0.05, y, t, fontsize=12.5, va="top")
        y -= 0.026
    y -= 0.02
    s.text(0.05, y, "Legend", fontsize=15, fontweight="bold", va="top")
    y -= 0.035
    s.plot([0.05, 0.14], [y - 0.008] * 2, color=OUT["red"], lw=2.6, ls="--", transform=s.transAxes)
    s.text(0.17, y, "goes in every option", fontsize=12, va="top")
    y -= 0.03
    s.plot([0.05, 0.14], [y - 0.008] * 2, color="#ffb703", lw=2.6, ls="--", transform=s.transAxes)
    s.text(0.17, y, "front street east: the link (V2) or a footpath (V1)", fontsize=12, va="top")
    y -= 0.03
    s.add_patch(Rectangle((0.05, y - 0.016), 0.09, 0.016, facecolor=OUT["red"], alpha=0.3, hatch="\\\\",
                          transform=s.transAxes))
    s.text(0.17, y, "pad: trimmed from the extraction map", fontsize=12, va="top")
    fig.savefig(os.path.join(BRIEF, "culdesac_now.jpg"), dpi=DPI, facecolor=fig.get_facecolor(),
                pil_kwargs=dict(quality=90))
    plt.close(fig)


def road(ax, meta, pts, w, kerb=True, colour="#3a3a3c", z=15):
    if len(pts) < 2:
        return
    if kerb:
        line(ax, pts, color="#d9d9d9", lw=lw_m(meta, w + 4.0), zorder=z, cap="butt")      # pavements
        line(ax, pts, color="#9a9a9a", lw=lw_m(meta, w + 0.5), zorder=z + 0.1, cap="butt")  # kerb
    line(ax, pts, color=colour, lw=lw_m(meta, w), zorder=z + 0.2, cap="butt")


def option(key):
    o = P.VARIANTS[key]
    fig, ax, side, meta = figure("showhome", 820, desat=0.8, dark=0.95)
    sh_common(ax, meta)
    removed(ax, meta, o["remove_extra"], light=True)
    for g in o["gardens"]:
        poly(ax, g, facecolor="#95d5b2", alpha=0.55, edgecolor="#40916c", lw=1.0, zorder=12)
    for kind, g, lab in o["extras"]:
        if kind == "sales":
            poly(ax, g, facecolor="#9d4edd", edgecolor="white", lw=1.5, zorder=16)
        elif kind == "parking":
            poly(ax, g, facecolor="#6c757d", alpha=0.6, edgecolor="white", lw=1.0, zorder=13)
            x0, y0 = np.asarray(g).min(0)
            x1, y1 = np.asarray(g).max(0)
            for x in np.arange(x0 + 2.5, x1, 2.5):
                line(ax, [(x, y0 + 0.5), (x, y0 + 5.0)], color="white", lw=0.8, zorder=13.5)
        elif kind == "pond":
            poly(ax, g, facecolor="#48cae4", alpha=0.8, edgecolor="#023e8a", lw=1.2, zorder=13)
        elif kind == "green":
            poly(ax, g, facecolor="#b7e4c7", alpha=0.8, edgecolor="#40916c", lw=1.0, zorder=13)
        elif kind == "slab":
            poly(ax, g, facecolor="#e5e5e5", alpha=0.9, edgecolor="#555", lw=1.0, hatch="..", zorder=13)
        elif kind == "terrain":
            poly(ax, g, facecolor="none", edgecolor="#ffb703", lw=2.0, ls="--", zorder=13)
        if lab:
            cx, cy = centroid(g)
            label(ax, cx, cy, lab, size=10.5, ha="center", va="center", zorder=27)
    for r in o["roads"]:
        road(ax, meta, r["pts"], r["w"], r["kerb"])
    if o.get("bulb"):
        cx, cy, rr = o["bulb"]
        ax.add_patch(Circle((cx, cy), rr + 2.0, facecolor="#d9d9d9", zorder=15))
        ax.add_patch(Circle((cx, cy), rr, facecolor="#3a3a3c", zorder=15.2))
    for pth in o["paths"]:
        line(ax, pth["pts"], color="#e9e2d0", lw=lw_m(meta, pth["w"]), zorder=14.5)
        line(ax, pth["pts"], color="#8d7b68", lw=1.0, ls=(0, (2, 2)), zorder=14.6)
        if pth["name"]:
            m = np.asarray(pth["pts"], float)
            k = len(m) // 2
            label(ax, m[k, 0] + 4, m[k, 1] - 6, pth["name"], size=10.5, zorder=27)
    for r in o["roads"]:
        if r["name"]:
            m = np.asarray(r["pts"], float)
            k = len(m) // 2
            label(ax, m[k, 0] + 6, m[k, 1], r["name"], size=11, fontweight="bold", zorder=27)
    for h in o["hedges"]:
        line(ax, h, color="#1b4332", lw=lw_m(meta, 1.4), zorder=16)
    for t in o.get("trees", []):
        ax.add_patch(Circle(t, 2.2, facecolor="#4f772d", edgecolor="white", lw=0.8, zorder=16))
    m1 = next(m for m in P.MIDFIELD if m[0] == "M1")
    line(ax, m1[2], color="#1b4332", lw=lw_m(meta, 1.4), zorder=16)
    label(ax, m1[2][1][0] + 4, m1[2][1][1] + 4, "M1 hedge", size=10.5, zorder=27)
    for f in o["fences"]:
        line(ax, f, color="#7f5539", lw=1.6, zorder=16)
    for c in o["cars"]:
        poly(ax, c, facecolor="#1d3557", edgecolor="white", lw=1.0, zorder=17)
    for p in o["furniture"]:
        ax.add_patch(Circle(p, 0.9, facecolor="#ffd60a", edgecolor="#111", lw=0.6, zorder=17))
    counts = {}
    for hid, g, facing, state in o["houses"]:
        col, _ = STATE[state]
        poly(ax, g, facecolor=col, edgecolor="#111111", lw=1.4, zorder=18,
             hatch="//" if state == "shell" else None)
        hx, hy = centroid(g)
        a = math.radians(facing)
        gx = np.asarray(g, float)
        rx = (gx[:, 0].max() - gx[:, 0].min()) / 2
        ry = (gx[:, 1].max() - gx[:, 1].min()) / 2
        tip = (hx + math.cos(a) * (rx + 2.5), hy + math.sin(a) * (ry + 2.5))
        ax.annotate("", xy=tip, xytext=(hx + math.cos(a) * rx * 0.6, hy + math.sin(a) * ry * 0.6),
                    arrowprops=dict(arrowstyle="-|>", color="#111111", lw=1.4), zorder=19)
        ax.text(hx, hy, hid, ha="center", va="center", fontsize=11, fontweight="bold", color="white",
                path_effects=HALO_DARK, zorder=20)
        counts[state] = counts.get(state, 0) + 1
    # X2
    x2 = o["x2"]
    ax.add_patch(Circle(x2, 10, facecolor=OUT["green"], alpha=0.35, edgecolor=OUT["green"], lw=2.5, zorder=19))
    label(ax, x2[0] + 11, x2[1] + 5, "X2", size=13, color=OUT["green"], fontweight="bold", zorder=27)
    if tuple(x2) != (264, 628):
        ax.annotate("", xy=x2, xytext=(264, 628), arrowprops=dict(arrowstyle="-|>", color=OUT["green"], lw=2),
                    zorder=19)
    # sight lines
    sl_text = []
    for (ex, ey, ez), (tx, ty), lab in o["sight"]:
        d = math.hypot(tx - ex, ty - ey)
        x0, y0, x1, y1 = meta["rect"]
        # clip the drawn line to the image
        t = 1.0
        for k in np.linspace(0, 1, 200):
            px, py = ex + (tx - ex) * k, ey + (ty - ey) * k
            if not (x0 + 2 < px < x1 - 2 and y0 + 2 < py < y1 - 2):
                t = k
                break
        line(ax, [(ex, ey), (ex + (tx - ex) * t, ey + (ty - ey) * t)], color="#ff006e", lw=2.0, ls=(0, (6, 2)),
             zorder=17.8)                         # under the houses, so it leaves from the facade

        mx, my = ex + (tx - ex) * min(t, 0.5), ey + (ty - ey) * min(t, 0.5)
        label(ax, mx + 2, my + 2, f"{d:.0f} m", size=11, color="#ff006e", fontweight="bold", zorder=27)
        sl_text.append(f"{lab}: {d:.0f} m")
    ax.text(194, 828, f"Showhome estate {o['short']}", fontsize=20, fontweight="bold", va="top",
            color="white", path_effects=HALO_DARK, zorder=30)
    # side panel
    s = side
    y = 0.965
    s.text(0.05, y, o["short"], fontsize=17, fontweight="bold", va="top")
    y -= 0.034
    import textwrap
    for t in textwrap.wrap(o["name"].split(": ", 1)[1], 62):
        s.text(0.05, y, t, fontsize=12, va="top")
        y -= 0.022
    y -= 0.012
    for n in o["notes"]:
        for k, t in enumerate(textwrap.wrap(n, 60)):
            s.text(0.05, y, ("- " if k == 0 else "  ") + t, fontsize=11.5, va="top")
            y -= 0.021
    y -= 0.015
    n_h = len(o["houses"])
    s.text(0.05, y, f"New homes: {n_h}  (v3 house kit, all closed)", fontsize=14, fontweight="bold", va="top")
    y -= 0.03
    for state in ("enterable", "closed", "shell", "slab"):
        if counts.get(state):
            col, txt = STATE[state]
            s.add_patch(Rectangle((0.06, y - 0.016), 0.05, 0.016, facecolor=col, edgecolor="#111",
                                  hatch="//" if state == "shell" else None, transform=s.transAxes))
            ids = ", ".join(h[0] for h in o["houses"] if h[3] == state)
            s.text(0.14, y, f"{counts[state]} {txt}: {ids}", fontsize=12, va="top")
            y -= 0.027
    y -= 0.01
    tris = sum(P.HOUSE_TRIS[h[3]] for h in o["houses"])
    s.text(0.05, y, f"Homes LOD0: about {tris // 1000}k triangles (no interiors)", fontsize=12, va="top")
    rm = json.load(open(os.path.join(BRIEF, "data", "budget.json")))["road_metres"]
    y -= 0.03
    s.text(0.05, y, "Road metres round the Showhome (besides the v3 street, 160 m)", fontsize=14,
           fontweight="bold", va="top")
    y -= 0.03
    s.text(0.06, y, f"today: {rm['now']['street']} m kerbed street + {rm['now']['gravel']} m gravel + "
           f"{rm['now']['dirt']} m dirt", fontsize=12, va="top")
    y -= 0.024
    s.text(0.06, y, f"{key}: {rm[key]['street']} m kerbed street (the one link), no gravel or dirt; "
           f"{rm[key]['footpath']} m footpath", fontsize=12, va="top", fontweight="bold")
    y -= 0.04
    s.text(0.05, y, "Sight lines (eye 4.8 m upstairs)", fontsize=14, fontweight="bold", va="top")
    y -= 0.03
    for t in sl_text:
        s.text(0.06, y, t, fontsize=11.5, va="top")
        y -= 0.024
    y -= 0.015
    s.text(0.05, y, "X2", fontsize=14, fontweight="bold", va="top", color=OUT["green"])
    y -= 0.028
    for t in textwrap.wrap(o["x2_note"], 62):
        s.text(0.06, y, t, fontsize=11.5, va="top")
        y -= 0.021
    y -= 0.025
    s.text(0.05, y, "Legend", fontsize=14, fontweight="bold", va="top")
    y -= 0.03
    leg = [("road", "#3a3a3c", "new kerbed street and pavements (the one link)"),
           ("path", "#e9e2d0", "footpath"), ("red", OUT["red"], "removed road / greybox"),
           ("box", "#95d5b2", "garden"), ("line", "#1b4332", "hedge"), ("line", "#7f5539", "garden fence"),
           ("box", "#1d3557", "parked or looted car"), ("dot", "#ffd60a", "street lamp, bin, bollard"),
           ("pink", "#ff006e", "sight line with length")]
    for kind, col, txt in leg:
        if kind in ("road", "path", "line"):
            s.plot([0.06, 0.12], [y - 0.008] * 2, color=col, lw=6 if kind == "road" else 4 if kind == "path" else 2.5,
                   transform=s.transAxes)
        elif kind in ("red", "pink"):
            s.plot([0.06, 0.12], [y - 0.008] * 2, color=col, lw=2.5, ls="--", transform=s.transAxes)
        elif kind == "box":
            s.add_patch(Rectangle((0.06, y - 0.016), 0.06, 0.016, facecolor=col, edgecolor="#111",
                                  transform=s.transAxes))
        elif kind == "dot":
            s.add_patch(Circle((0.09, y - 0.008), 0.007, facecolor=col, edgecolor="#111", transform=s.transAxes))
        s.text(0.15, y, txt, fontsize=11.5, va="top")
        y -= 0.024
    fig.savefig(os.path.join(BRIEF, f"estate_{key}.jpg"), dpi=DPI, facecolor=fig.get_facecolor(),
                pil_kwargs=dict(quality=90))
    plt.close(fig)


if __name__ == "__main__":
    which = sys.argv[1:] or ["whole", "now", "V1", "V2"]
    if "whole" in which:
        whole_map()
    if "now" in which:
        culdesac_now()
    for k in ("V1", "V2"):
        if k in which:
            option(k)
    print("done", which)
