"""Top-down room layout of Rain's ship (the menu hub). First pass, to scale, metres.

Run:  python art/briefs/ship_hub/layout/draw_ship_layout.py
Writes ship_layout.png and ship_layout.svg next to this file.

Frame used here (diagram only): x = metres from the canopy glass at the nose (+x toward the tail),
y = metres from the centreline (+y = starboard / Rain's right when she faces the nose, -y = port).
In Blender the ship's nose will face -Y like every other asset (art/STYLE_GUIDE.md); this diagram is
just drawn nose-left so it reads in the same order as the order of work.
"""
import os

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
from matplotlib.patches import Circle, FancyBboxPatch, Polygon, Rectangle  # noqa: E402
from matplotlib.ticker import MultipleLocator  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))

# Palette: the game's sage / clay / cream / slate, violet for the one accent.
C = {
    "hull": "#3B4048", "floor": "#F2EDE3", "ink": "#22262C", "slate": "#5E6773", "sage": "#B9C8B0",
    "clay": "#E2B49A", "cream": "#F5EEDC", "sand": "#E8D9BC", "violet": "#7A4DE0", "glass": "#A9D3E8",
    "reserved": "#E4E4E4", "range": "#E9D3C4", "route": "#7A4DE0",
}

# ---------------------------------------------------------------------------------------------
# Data: rooms (x0, y0, x1, y1), colour, label
# ---------------------------------------------------------------------------------------------
LENGTH = 32.0           # interior length, canopy glass to the closed cargo ramp
HALF_W = 5.0            # interior half-width of the main body (10 m wide)

ROOMS = [
    ((0.0, -3.6, 6.0, 3.6), C["sage"], ""),
    ((6.0, -1.0, 22.0, 1.0), C["cream"], ""),                       # spine aisle
    ((6.0, -5.0, 12.0, -1.0), C["clay"], "2  LOUNGE"),
    ((6.0, 1.0, 10.0, 5.0), C["sand"], "3  GALLEY"),
    ((10.0, 1.0, 14.0, 5.0), C["sand"], "4  BUNK"),
    ((14.0, 1.0, 16.0, 5.0), C["sand"], "5  HEAD"),
    ((12.0, -5.0, 16.0, -1.0), C["sage"], ""),
    ((16.0, -5.0, 22.0, -1.0), C["reserved"], "7  WORKBENCH BAY\n(reserved)"),
    ((16.0, 1.0, 22.0, 5.0), C["reserved"], "8  HYDROPONICS BAY\n(reserved)"),
    ((22.0, -5.0, 32.0, 5.0), C["range"], ""),
]

# Consoles / interactables: (x, y, marker label, short text)
CONSOLES = [
    (1.4, 0.0, "F", "flight console"),
    (4.4, 2.9, "C", "comms"),
    (4.4, -2.9, "L", "ship's log"),
    (14.0, -4.4, "K", "locker"),
    (8.5, 4.4, "", ""),
    (24.0, 3.5, "R", "range console"),
]

SEATS = [(2.4, 0.0, "pilot seat"), (3.2, 1.9, "co-pilot")]


def room(ax, r, fc, label, fs=8.5):
    x0, y0, x1, y1 = r
    ax.add_patch(Rectangle((x0, y0), x1 - x0, y1 - y0, facecolor=fc, edgecolor=C["ink"], lw=1.2, zorder=2))
    if label:
        ax.text((x0 + x1) / 2, (y0 + y1) / 2, label, ha="center", va="center", fontsize=fs, weight="bold",
                color=C["ink"], zorder=6)


def marker(ax, x, y, ch, text, side="below"):
    ax.add_patch(Circle((x, y), 0.36, facecolor=C["violet"], edgecolor="white", lw=1.0, zorder=8))
    ax.text(x, y, ch, ha="center", va="center", fontsize=7.5, weight="bold", color="white", zorder=9)
    if text:
        dy = -0.62 if side == "below" else 0.62
        ax.text(x, y + dy, text, ha="center", va="center", fontsize=6.5, color=C["ink"], zorder=9)


def main():
    fig, ax = plt.subplots(figsize=(16, 7.6), dpi=130)
    fig.patch.set_facecolor("white")

    # Hull outline: rounded nose (canopy), straight body, ramp at the tail.
    hull = Polygon([(-1.2, -2.2), (-0.6, -3.6), (0.8, -4.6), (6.0, -5.8), (32.6, -5.8), (32.6, 5.8),
                    (6.0, 5.8), (0.8, 4.6), (-0.6, 3.6), (-1.2, 2.2)], closed=True, facecolor=C["hull"],
                   edgecolor=C["hull"], lw=1.0, zorder=1)
    ax.add_patch(hull)
    # Canopy glass arc (wraps about 180 degrees around the pilot seat).
    canopy = Polygon([(0.0, -3.6), (-0.55, -2.4), (-0.75, 0.0), (-0.55, 2.4), (0.0, 3.6), (0.4, 3.6),
                      (-0.15, 2.4), (-0.35, 0.0), (-0.15, -2.4), (0.4, -3.6)], closed=True,
                     facecolor=C["glass"], edgecolor=C["ink"], lw=0.8, zorder=3)
    ax.add_patch(canopy)
    ax.text(-0.9, 4.9, "canopy", fontsize=7, color="white", ha="left")

    for r, fc, label in ROOMS:
        room(ax, r, fc, label)
    ax.text(3.0, -1.5, "1  COCKPIT", ha="center", va="center", fontsize=8.5, weight="bold", zorder=6)
    ax.text(13.3, -1.8, "6  LOCKER", ha="center", va="center", fontsize=8.5, weight="bold", zorder=6)

    # Cargo hold range detail.
    ax.text(27.8, 4.5, "9  CARGO HOLD  =  GUN RANGE", ha="center", va="center", fontsize=9, weight="bold",
            color=C["ink"], zorder=6)
    ax.text(27.8, 3.85, "10 x 10 m, 5 m high, ramp at the tail", ha="center", fontsize=6.8, color=C["ink"], zorder=6)
    ax.add_patch(Rectangle((23.0, -3.2), 0.7, 6.0, facecolor=C["slate"], edgecolor=C["ink"], lw=0.8, zorder=4))
    ax.text(23.35, -3.65, "shooting\ncounter", fontsize=6.3, ha="center", va="top", zorder=6)
    for i, yc in enumerate((-2.2, 0.0, 2.2)):
        ax.plot([23.7, 31.6], [yc - 1.1, yc - 1.1], color=C["ink"], lw=0.5, ls=(0, (4, 3)), zorder=4)
        for xt in (28.0, 31.0):
            ax.add_patch(Rectangle((xt - 0.1, yc - 0.45), 0.2, 0.9, facecolor=C["clay"], edgecolor=C["ink"],
                                   lw=0.6, zorder=5))
    ax.plot([23.7, 31.6], [3.3, 3.3], color=C["ink"], lw=0.5, ls=(0, (4, 3)), zorder=4)
    ax.text(28.0, -3.7, "5 m", fontsize=6.3, ha="center")
    ax.text(31.0, -3.7, "8 m", fontsize=6.3, ha="center")
    for (x0, y0, w, h) in ((24.4, -4.9, 2.4, 0.9), (29.5, -4.9, 2.4, 0.9)):
        ax.add_patch(Rectangle((x0, y0), w, h, facecolor=C["sand"], edgecolor=C["ink"], lw=0.6, hatch="//",
                               zorder=4))
    ax.text(30.7, -5.35, "crates", fontsize=6, ha="center", color="white")
    # Ramp and the long lanes out of the open ramp.
    ax.add_patch(Rectangle((32.0, -3.0), 0.6, 6.0, facecolor=C["violet"], alpha=0.35, edgecolor=C["violet"],
                           lw=1.2, zorder=4))
    ax.annotate("", xy=(37.6, 0.0), xytext=(32.8, 0.0),
                arrowprops=dict(arrowstyle="->", color=C["violet"], lw=1.6))
    ax.text(33.0, 1.55, "ramp down behind a shield membrane:\ndrone targets out in space\nat 25 / 50 / 100 m",
            fontsize=7, ha="left", va="center", color=C["violet"])

    # Drop-pod hatch at the front of the hold (belly pod).
    ax.add_patch(Circle((22.0, 0.0), 0.75, facecolor="white", edgecolor=C["violet"], lw=1.4, ls="--", zorder=7))
    ax.text(22.0, 0.0, "pod", fontsize=6.3, ha="center", va="center", color=C["violet"], zorder=8)
    ax.text(22.0, -1.55, "drop-pod hatch\n(belly dock)", fontsize=6.0, ha="center", va="center", zorder=8)

    # Seats.
    for x, y, t in SEATS:
        ax.add_patch(FancyBboxPatch((x - 0.35, y - 0.35), 0.7, 0.7, boxstyle="round,pad=0.05",
                                    facecolor=C["slate"], edgecolor=C["ink"], lw=0.7, zorder=7))
        ax.text(x + 0.62, y + 0.05, t, fontsize=6.2, ha="left", va="center", zorder=8)
    # Menu camera.
    ax.add_patch(Polygon([(5.3, 0.0), (5.75, -0.3), (5.75, 0.3)], closed=True, facecolor=C["ink"], zorder=8))
    ax.plot([5.3, 0.2], [0.0, -2.2], color=C["ink"], lw=0.5, ls=":", zorder=7)
    ax.plot([5.3, 0.2], [0.0, 2.2], color=C["ink"], lw=0.5, ls=":", zorder=7)
    ax.text(5.6, -0.75, "menu camera", fontsize=6.0, ha="center", zorder=8)

    # Lounge / galley / bunk contents.
    ax.add_patch(Rectangle((6.6, -4.8), 4.8, 0.8, facecolor=C["sage"], edgecolor=C["ink"], lw=0.6, zorder=4))
    ax.text(9.0, -4.4, "sofa bench + porthole", fontsize=6.2, ha="center", va="center", zorder=6)
    ax.add_patch(Circle((9.0, -2.6), 0.6, facecolor=C["sand"], edgecolor=C["ink"], lw=0.6, zorder=4))
    ax.add_patch(Rectangle((6.3, 4.1), 3.4, 0.7, facecolor=C["slate"], edgecolor=C["ink"], lw=0.6, zorder=4))
    ax.text(8.0, 3.7, "counter, cooktop, kettle", fontsize=6.0, ha="center", va="center", zorder=6)
    ax.add_patch(Rectangle((10.3, 3.0), 2.2, 1.8, facecolor=C["cream"], edgecolor=C["ink"], lw=0.6, zorder=4))
    ax.text(11.4, 2.3, "Rain's bunk\n(walk-mode spawn)", fontsize=6.0, ha="center", va="center", zorder=6)
    ax.add_patch(Rectangle((12.5, -4.9), 3.0, 0.6, facecolor=C["slate"], edgecolor=C["ink"], lw=0.6, zorder=4))
    ax.add_patch(Circle((15.2, -2.2), 0.5, facecolor="white", edgecolor=C["violet"], lw=1.0, zorder=4))
    ax.text(15.2, -3.2, "halo stand\n+ mirror pad", fontsize=5.8, ha="center", va="center", zorder=6)
    ax.text(19.0, -2.2, "workbench along the hull wall", fontsize=5.8, ha="center", color=C["slate"], zorder=6)
    ax.text(19.0, 2.2, "grow racks in two rows", fontsize=5.8, ha="center", color=C["slate"], zorder=6)

    # Doors (gaps drawn as white ticks on the aisle walls).
    for (x0, x1, y) in ((7.0, 8.4, -1.0), (7.0, 8.4, 1.0), (11.0, 12.2, 1.0), (14.4, 15.4, 1.0),
                        (12.6, 13.8, -1.0), (18.4, 19.6, -1.0), (18.4, 19.6, 1.0)):
        ax.plot([x0, x1], [y, y], color=C["cream"], lw=3.2, zorder=3)
    ax.plot([6.0, 6.0], [-1.0, 1.0], color=C["cream"], lw=3.2, zorder=3)
    ax.plot([22.0, 22.0], [-1.0, 1.0], color=C["cream"], lw=3.2, zorder=3)

    for x, y, ch, t in CONSOLES:
        if ch:
            marker(ax, x, y, ch, t, side="above" if (y < -2 or y > 3.2) else "below")

    # Walking route from the pilot seat to the shooting counter.
    ax.plot([3.0, 6.0, 22.8], [0.0, 0.0, 0.0], color=C["route"], lw=1.2, ls="--", zorder=5, alpha=0.8)
    ax.text(14.0, 0.35, "pilot seat to range counter: about 21 m  =  3 s sprint, 8 s walk", fontsize=6.8,
            ha="center", color=C["route"], zorder=6)

    # Side labels and scale.
    ax.text(16.0, 6.35, "STARBOARD (Rain's right facing the nose)", ha="center", fontsize=7.5, color=C["slate"])
    ax.text(16.0, -6.55, "PORT (Rain's left)", ha="center", fontsize=7.5, color=C["slate"])
    ax.text(-1.4, -6.55, "NOSE", ha="left", fontsize=8, weight="bold", color=C["slate"])
    ax.text(32.6, -6.55, "TAIL / RAMP", ha="right", fontsize=8, weight="bold", color=C["slate"])

    # Legend.
    legend = [("F", "Flight console = PLAY (star map: pick a destination, host or join, lobby)"),
              ("C", "Comms console = FRIENDS (list, codes, invites, join)"),
              ("L", "Ship's log = MATCH HISTORY"),
              ("K", "Locker = LOADOUT (halo stand + mirror pad for the 3rd-person preview)"),
              ("R", "Range console = range options (targets, lane distance, personal exact-ammo toggle)")]
    for i, (ch, t) in enumerate(legend):
        y = -8.0 - i * 0.7
        ax.add_patch(Circle((0.0, y), 0.28, facecolor=C["violet"], edgecolor="white", lw=0.8, zorder=8))
        ax.text(0.0, y, ch, ha="center", va="center", fontsize=6.5, weight="bold", color="white", zorder=9)
        ax.text(0.6, y, t, ha="left", va="center", fontsize=7.4)
    notes = ["Settings, profile and quit live only in the flat menu overlay (ESC / Tab), which stays on top",
             "of everything: every console above is a diegetic shortcut, never the only way in.",
             "Interior: 32 m from canopy glass to ramp, 10 m wide, one deck. Hold ceiling 5 m, rest 2.8 m.",
             "Grey bays are shells now (closed doors, no lights); the hideout fills them later.",
             "In the ship Rain walks and sprints only: no jetpack, no slide, guns only in the hold."]
    for i, t in enumerate(notes):
        ax.text(16.5, -8.0 - i * 0.7, t, ha="left", va="center", fontsize=7.4)

    ax.set_xlim(-2.0, 40.0)
    ax.set_ylim(-11.6, 7.4)
    ax.set_aspect("equal")
    ax.xaxis.set_major_locator(MultipleLocator(2))
    ax.tick_params(axis="x", labelsize=7)
    ax.set_yticks([])
    for s in ("top", "right", "left"):
        ax.spines[s].set_visible(False)
    ax.spines["bottom"].set_bounds(0, LENGTH)
    ax.set_xticks(range(0, int(LENGTH) + 1, 2))
    ax.set_xlabel("metres from the canopy glass", fontsize=7.5)
    ax.set_title("Rain's ship: first room layout (top-down, to scale)", fontsize=12, weight="bold", loc="left")
    fig.tight_layout()
    fig.savefig(os.path.join(HERE, "ship_layout.png"))
    fig.savefig(os.path.join(HERE, "ship_layout.svg"))
    print("wrote ship_layout.png / .svg")


if __name__ == "__main__":
    main()
