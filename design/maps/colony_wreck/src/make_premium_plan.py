"""HULLFALL's bigger layout (proposal, 2026-12-23): the plan as data, its checks against design/maps/MAP_RESEARCH.md, and the picture.
python make_premium_plan.py  ->  ../premium_plan.png, and the same numbers for the game: game/assets/maps/hullfall/land.ron. Design frame: metres, x east, y north; the nose keeps its place on the gorge; the ship is 640 m long, so the scar is 870 m."""
import math, os, itertools
import numpy as np, matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, Polygon, Rectangle
import matplotlib.patheffects as pe
A = (-150, -180, 1250, 920)
S0, D = np.array((870., 640.)), np.array((-.829, -.559)); D = D / np.hypot(*D); N = np.array((-D[1], D[0]))
S0 = S0 + D * 650 - D * 650 * 4 / 3; q = lambda s, t=0: S0 + D * s * 4 / 3 + N * t * 4 / 3
HOT = [("THE TAIL", *q(62), 72, "engines, fuel, breaker"), ("HUB AND CRYO HALL", *q(342), 104, "two broken halves, storage below"), ("THE NOSE", *q(600), 84, "cockpit, crew decks, over the gorge"), ("THE LISTENER", 740, 205, 60, "crater, boss, richest vault")]
MID = [("BREAKERS' YARD", 480, 690, 62, "cut-up hull, cranes"), ("PINEWATCH", 1010, 400, 66, "village, shop, clinic"), ("SAWMILL", 500, 60, 52, "saw hall, log yard"), ("DAM HOUSE", 180, 790, 46, "turbine hall, tunnel"),
       ("RANGER STATION", 30, 545, 44, "offices, garage"), ("LOGGING CAMP", -30, 170, 48, "huts, fuel, loader"), ("QUARRY", 960, -40, 64, "pit, crusher, mine"), ("RIDGE STATION", 770, 800, 48, "radio mast, lookout")]
SMALL = [(b.strip(), float(x), float(y)) for b, x, y in (l.rsplit(",", 2) for l in """Torn-off tail blade,1190,850
Fuel tanker in the ditch,1000,840
Beam mast hut,1130,790
Hunters' cabin,885,865
Burnt-out drone post,1000,585
Fire crew's last line,700,655
Rope-lift foot,900,520
Cabin block thrown clear,855,462
Deer fence gate,1035,650
Bus stop with luggage,1100,440
Pinewatch chapel,1085,335
Allotments and sheds,900,340
Water tower,1000,275
Crashed cargo drone,1085,195
Survey van,850,330
Lifeboat that opened,860,185
Mill bridge,417,109.9
Upper bridge,239.1,604.6
Lifeboat that did not,925,120
Quarry weighbridge,850,45
Explosives store,1080,40
Flooded pit,1075,-90
Spoil heap digger,870,-110
Pylon on its side,760,-60
Hikers' shelter,640,-125
Charcoal burners' camp,620,20
Radar trailer aimed at the crater,625,190
Blown-down trees and a tent,690,310
Mine mouth,820,130
Lift pod in the hill,560,325
Deer stand,590,110
Bogged truck,390,-30
Weir and fish ladder,540,-130
Ferry wire,330,60
Mill workers' houses,420,180
Broken footbridge,360,170
Scaffold under the nose,280,265
Felled block with a harvester,180,235
Tree nursery,60,60
Weigh station,130,-60
Forest checkpoint,-60,-90
Old border stone and bunker,-100,50
Trapper's hut,-100,300
Bee yard,60,350
Hanging lifeboat,165,430
Helicopter pad with no helicopter,-95,430
Ranger's wrecked truck,120,640
Climbers' camp on the cliff,205,560
Fish farm,-60,660
Gauging hut,100,870
Avalanche gallery,-70,810
Pump house,320,840
Old fire tower,430,810
Hull plate standing in the trees,360,530
Breakers' bunkhouse,350,650
Cable winch,470,480
Cooks' trailer,560,642
Ropeway head,650,720
Power hut,600,810
Graves of scrapped robots,560,560
Sheep fold,700,860
Cut-up engine on a trailer,790,710
Camp behind the berm,480,300
Seat rows in the mud,528,408
Hush-day roadblock,1190,470
Birdwatchers' hide,1180,290
Quarry owner's house,1190,-15
Line repair truck,1190,650
Snow plough shed,1080,890
Cryo pods in the trees,800,420""".splitlines())]
for i, (n, x, y) in enumerate(SMALL):                                                                     # nothing stands in the scar but what fell there
    v = np.array((x, y)) - S0; ss, tt = v @ D, v @ N
    if n not in ("Seat rows in the mud", "Scaffold under the nose") and -30 < ss < 850 and abs(tt) < 86: c = S0 + D * ss + N * math.copysign(92, tt); SMALL[i] = (n, float(c[0]), float(c[1]))
START = [(1225, 60), (-120, -150), (150, -160), (330, -160), (740, -160), (1080, -160), (1225, 215), (1225, 370), (1225, 540), (1225, 790), (960, 905), (620, 905), (350, 905), (20, 905), (-140, 740), (-140, 560), (-140, 370), (-140, 200)]
EXIT = [("A", -70, 250, 1, "Logging mast"), ("B", 1110, 560, 1, "Forest road pad"), ("C", 690, 40, 1, "Mill dish"), ("D", 250, 690, 1, "River pad"), ("1", 800, 850, 0, "Ridge mast: bring a fuel cell"), ("2", 740, 205, 0, "The Listener: wake it"), ("3", 356, 294, 0, "Nose crew pad: no backpack, closes late"), ("4", 985, -72, 0, "Mine lift: needs a key")]
RIVER = [(160, 920), (200, 800), (240, 600), (290, 420), (335, 290), (410, 130), (455, 0), (505, -180)]
ROADS = [[(-150, 195), (-30, 170), (180, 110), (400, 115), (500, 85), (620, 60), (760, 100), (880, 200), (950, 330), (1010, 400), (1250, 455)], [(1010, 400), (1080, 540), (1125, 700), (1060, 830), (900, 810), (770, 705), (620, 660), (480, 690), (330, 660), (250, 605), (120, 600), (30, 545), (20, 380), (-30, 170)], [(880, 200), (900, 60), (960, -40), (1250, -60)], [(770, 705), (770, 800)], [(120, 600), (120, 720), (180, 790), (320, 830), (480, 690)], [(180, 110), (120, -60), (100, -180)]]
TUN = [[(960, -40), (880, 60), (800, 150), (740, 205)], [(180, 790), (300, 760), (400, 720), (480, 690)]]
P = [(x, y, r) for _, x, y, r, _ in HOT + MID] + [(x, y, 22) for _, x, y in SMALL]
gx, gy = np.meshgrid(np.arange(A[0] + 25, A[2], 50), np.arange(A[1] + 25, A[3], 50))
def near(x, y, pts): return min(math.hypot(x - a, y - b) - r for a, b, r in pts)
finds, pts = [], list(P); cx, cy = np.meshgrid(np.arange(A[0] + 20, A[2] - 10, 10), np.arange(A[1] + 20, A[3] - 10, 10)); cells = np.c_[cx.ravel(), cy.ravel()]
rp = np.array([np.array(a) + (np.array(b) - np.array(a)) * t for a, b in zip(RIVER, RIVER[1:]) for t in np.linspace(0, 1, 30)])
cells = cells[np.array([np.min(np.hypot(*(rp - c).T)) > 24 for c in cells])]
d = np.min([np.hypot(cells[:, 0] - x, cells[:, 1] - y) - r for x, y, r in pts], axis=0)
SV = cells - S0; cells = cells[~((SV @ D > -20) & (SV @ D < 860) & (np.abs(SV @ N) < 62))]; d = np.min([np.hypot(cells[:, 0] - x, cells[:, 1] - y) - r for x, y, r in pts], axis=0)          # none dotted in the scar: its own wreckage is the loot there
while d.max() > 42: i = d.argmax(); c = cells[i] + 0; finds.append(c); d = np.minimum(d, np.hypot(*(cells - c).T) - 4)          # hidden finds fill what the places leave
finds = [np.array((1052., 818.)) if tuple(np.round(c)) == (1060, 810) else c for c in finds]          # off the bank of the road's cutting
allp = P + [(x, y, 4) for x, y in finds]; e0 = np.mean([near(x, y, P) > 35 for x, y in zip(gx.ravel(), gy.ravel())]); e1 = np.mean([near(x, y, allp) > 35 for x, y in zip(gx.ravel(), gy.ravel())])
road = [np.array(a) + (np.array(b) - np.array(a)) * t for r in ROADS for a, b in zip(r, r[1:]) for t in np.linspace(0, 1, 12)]; rd = [max(near(*p, P), 0) for p in road]
sg = [min(math.hypot(x - a, y - b) for _, a, b in SMALL if (a, b) != (x, y)) for _, x, y in SMALL]
print(f"area {(A[2]-A[0])*(A[3]-A[1])/1e6:.2f} km2; hot {len(HOT)}, middle {len(MID)}, small {len(SMALL)}, finds {len(finds)}, starts {len(START)}, exits {len(EXIT)}")
print("hot gaps", [(a[0], b[0], round(math.hypot(a[1] - b[1], a[2] - b[2]))) for a, b in itertools.combinations(HOT, 2)])
print(f"small to next: median {np.median(sg):.0f} m, closest {min(sg):.0f}; on a road, to the next place: median {np.median(rd):.0f}, worst {max(rd):.0f}")
print(f"50 m squares with nothing within 35 m: {e0:.0%} by named places alone, {e1:.0%} with the finds")
print("small spots closest", sorted((round(math.hypot(a[1] - b[1], a[2] - b[2])), a[0], b[0]) for a, b in itertools.combinations(SMALL, 2))[:4], "| inside a bigger place", [(n, h[0]) for n, x, y in SMALL for h in HOT + MID if math.hypot(x - h[1], y - h[2]) < h[3] + 8])
print("starts apart, closest", round(min(math.hypot(a[0] - b[0], a[1] - b[1]) for a, b in itertools.combinations(START, 2))), "| start to nearest hot", round(min(near(x, y, [(h[1], h[2], 0) for h in HOT]) for x, y in START)), "| start to nearest open exit", round(min(math.hypot(x - e[1], y - e[2]) for x, y in START for e in EXIT if e[3])))
HILLS = [(700, 860, 330, 130, 48), (350, 880, 160, 110, 26), (-130, 620, 130, 260, 34), (1130, 650, 150, 190, 24), (1010, 60, 210, 190, 27), (965, -40, 70, 60, -40), (620, -120, 200, 90, 20), (-90, -40, 130, 120, 22), (480, 560, 120, 60, 12), (560, 230, 90, 60, 13), (870, 440, 60, 60, 9)]
n1 = lambda v: f"{float(v):.1f}"; pt = lambda x, y: f"({n1(x)}, {n1(y)})"; ls = lambda p: "[" + ", ".join(pt(*c) for c in p) + "]"
place = lambda k, r: "".join(f'        (name: "{n}", kind: {k}, at: {pt(x, y)}, r: {n1(rr)}),\n' for n, x, y, rr in r)
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 4, "game/assets/maps/hullfall/land.ron"), "w", encoding="utf-8", newline="\n") as o:
    o.write("// Written by design/maps/colony_wreck/src/make_premium_plan.py: do not edit. HULLFALL's bigger ground: metres, x east, y north.\n(\n"
            f"    area: ({', '.join(n1(v) for v in A)}),\n    scar_from: {pt(*S0)},\n    river: {ls(RIVER)},\n    roads: [\n" + "".join(f"        {ls(r)},\n" for r in ROADS) + "    ],\n    // (middle, how far it reaches east and north, height)\n    hills: [\n"
            + "".join(f"        (at: {pt(x, y)}, reach: {pt(a, b)}, h: {n1(h)}),\n" for x, y, a, b, h in HILLS) + "    ],\n    places: [\n" + place("Hot", [h[:4] for h in HOT]) + place("Middle", [h[:4] for h in MID]) + place("Small", [(*t, 11) for t in SMALL]) + "    ],\n"
            f"    finds: {ls(finds)},\n    starts: {ls(START)},\n    exits: [\n" + "".join(f'        (name: "{n}", at: {pt(x, y)}, open: {str(bool(k)).lower()}),\n' for _, x, y, k, n in EXIT) + "    ],\n)\n")
f, ax = plt.subplots(figsize=(21.4, 12.9), dpi=110); f.patch.set_facecolor("#f3efe6"); ax.set_position([.008, .008, .7, .925]); ax.set_xlim(A[0], A[2]); ax.set_ylim(A[1], A[3]); ax.set_aspect("equal"); ax.set_xticks([]); ax.set_yticks([])
X, Y = np.meshgrid(np.linspace(A[0], A[2], 260), np.linspace(A[1], A[3], 220)); G = lambda x, y, a, b, h: h * np.exp(-(((X - x) / a) ** 2 + ((Y - y) / b) ** 2))
Z = sum(G(*g) for g in HILLS)
ax.contourf(X, Y, Z, 12, cmap=matplotlib.colors.LinearSegmentedColormap.from_list("g", ["#8dbb74", "#a9c98a", "#cfd3a2", "#e2d8b8"]), zorder=0); ax.contour(X, Y, Z, 9, colors="#5f7f4d", linewidths=.6, alpha=.6, zorder=1)
R = np.array(RIVER); ax.plot(*R.T, color="#8d8791", lw=27, zorder=2, solid_joinstyle="round"); ax.plot(*R.T, color="#3fa9bd", lw=11, zorder=2)
for r in ROADS: r = np.array(r); ax.plot(*r.T, color="#6d5b47", lw=6.5, zorder=3); ax.plot(*r.T, color="#ead9b5", lw=4, zorder=3)
s = np.linspace(-10, 652, 80); w = 34 + 8 * np.sin(s * .031); e = 9 * np.sin(s * .02); ax.add_patch(Polygon([q(a, b + c) for a, b, c in zip(s, w, e)] + [q(a, -b + c) for a, b, c in zip(s[::-1], w[::-1], e[::-1])], fc="#b8794a", ec="#7c4c2b", lw=2, zorder=4))
for t in TUN: t = np.array(t); ax.plot(*t.T, color="#222", lw=5, ls=(0, (1.2, 1)), zorder=5)
ow = [pe.withStroke(linewidth=4, foreground="white")]
for x, y in finds: ax.add_patch(Circle((x, y), 4, fc="#fff8dc", ec="#6b5b2a", lw=1, zorder=6))
for _, x, y, r, _ in MID: ax.add_patch(Circle((x, y), r, fc="#f5a623", ec="#a8640a", lw=2, alpha=.55, zorder=5))
for _, x, y, r, _ in HOT: ax.add_patch(Circle((x, y), r, fc="#e5392b", ec="#8f150d", lw=2.5, alpha=.45, zorder=5))
def hull(s0, s1, w0, w1, rot, t=0, nose=False):
    u = np.linspace(0, 1, 20); ww = w0 + (w1 - w0) * u; ww = ww * np.sqrt(np.clip(1 - np.clip((u - .55) / .45, 0, 1) ** 2, 0, 1)) if nose else ww + 1.5 * np.sin(u * 40); L = s1 - s0; c, k = math.cos(rot), math.sin(rot); p = [(-L / 2 + L * a, b) for a, b in zip(u, ww)] + [(-L / 2 + L * a, -b) for a, b in zip(u[::-1], ww[::-1])]
    ax.add_patch(Polygon([q((s0 + s1) / 2 + a * c - b * k, t + a * k + b * c) for a, b in p], fc="#f4eee2", ec="#2a2a33", lw=2, zorder=7))
hull(8, 104, 12, 20, -.12); hull(245, 337, 24, 30, .09); hull(349, 439, 30, 34, -.12); hull(545, 655, 34, 36, .04, 0, True); ax.add_patch(Circle((740, 205), 34, fc="#9fe0d6", ec="#7c4c2b", lw=5, zorder=6))
for i, (n, x, y) in enumerate(SMALL, 1): ax.add_patch(Circle((x, y), 12, fc="white", ec="#333", lw=1.6, zorder=8)); ax.text(x, y - 1, str(i), ha="center", va="center", fontsize=10, weight="bold", zorder=9)
for n, x, y, r, sub in HOT + MID: big = (n, x, y, r, sub) in HOT; ax.text(x, y + (r + 14 if big else r * .3), n, ha="center", va="center", fontsize=17 if big else 13, weight="bold", color="#8f150d" if big else "#5a3300", path_effects=ow, zorder=12); ax.text(x, y + (r - 6 if big else -r * .15), sub, ha="center", va="center", fontsize=10, path_effects=ow, zorder=12)
for x, y in START: ax.plot(x, y, marker="^", ms=17, mfc="#5b3fd1", mec="white", mew=1.6, zorder=10)
for k, x, y, o, n in EXIT: ax.plot(x, y, marker="s", ms=21, mfc="#11915a" if o else "#f3d32c", mec="black", mew=1.5, zorder=11); ax.text(x, y - 1, k, ha="center", va="center", fontsize=12, weight="bold", color="white" if o else "black", zorder=12)
ax.plot([-130, 70], [-170, -170], color="black", lw=4, zorder=12); ax.text(-30, -163, "200 m", ha="center", fontsize=12, weight="bold", path_effects=ow, zorder=12); ax.annotate("N", (1160, 908), (1160, 863), ha="center", fontsize=14, weight="bold", arrowprops=dict(arrowstyle="->", lw=2.5), zorder=12)
f.text(.01, .957, "HULLFALL: the bigger map (layout plan)", fontsize=27, weight="bold"); f.text(.45, .96, f"1400 x 1100 m, almost twice today's 1000 x 800 m", fontsize=17)
y = .935
def line(t, fs=11.5, w="normal", c="black", dy=.0168, x=.716):
    global y; f.text(x, y, t, fontsize=fs, weight=w, color=c, va="top"); y -= dy
for m, c, t in (("o", "#e5392b", "Busy: best loot, many floors, most fights"), ("o", "#f5a623", "Middle: good loot, some fights"), ("o", "white", "Small spot, numbered below"), ("^", "#5b3fd1", "Player start"), ("s", "#11915a", "Way out, always open"), ("s", "#f3d32c", "Way out with a condition")): f.add_artist(plt.Line2D([.722], [y - .006], marker=m, ms=13, mfc=c, mec="black", ls="")); line(t, 13, x=.736, dy=.021)
f.add_artist(plt.Line2D([.722], [y - .006], marker="o", ms=6, mfc="#fff8dc", mec="black", ls="")); line(f"Hidden find: stash, crate, thrown case ({len(finds)})", 13, x=.736, dy=.021); f.add_artist(plt.Line2D([.717, .729], [y - .006] * 2, color="#222", lw=5, ls=(0, (1.2, 1)))); line("Tunnel", 13, x=.736, dy=.03)
line("Ways out", 15, "bold", dy=.021)
for k, _, _, o, n in EXIT: line(f"{k}  {n}")
y -= .008; line("Small spots", 15, "bold", dy=.021); h = (len(SMALL) + 1) // 2; y0 = y
for i, (n, _, _) in enumerate(SMALL): f.text(.716 + (.146 if i >= h else 0), y0 - .0146 * (i % h), f"{i + 1}  {n}", fontsize=9.3, va="top")
f.savefig(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "premium_plan.png"))
