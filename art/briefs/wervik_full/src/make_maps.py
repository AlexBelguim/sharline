"""The two plan images: the labelled real area (ortho underlay) and the numbered zone plan (game layout).

usage: python -I make_maps.py <work_dir> <data_dir> <game_dir> <out_dir>
Writes out_dir/real_area_labelled.jpg, out_dir/zone_plan.png and work/travel.json.
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import matplotlib  # noqa: E402

matplotlib.use('Agg')
import matplotlib.patheffects as pe  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
from matplotlib.patches import FancyArrow, Polygon, Rectangle  # noqa: E402
from PIL import Image  # noqa: E402

import layout_real as LR  # noqa: E402
import mapdraw  # noqa: E402
import plan_data as PD  # noqa: E402

Image.MAX_IMAGE_PIXELS = None
work, data, game, out = sys.argv[1:5]
os.makedirs(out, exist_ok=True)
HALO = [pe.withStroke(linewidth=3, foreground='white')]
HALO_D = [pe.withStroke(linewidth=3, foreground='black')]


def scalebar(ax, x, y, L=500, label='500 m', color='black'):
    ax.add_patch(Rectangle((x, y), L / 2, 8, fc=color, ec=color, zorder=20))
    ax.add_patch(Rectangle((x + L / 2, y), L / 2, 8, fc='white', ec=color, zorder=20))
    ax.text(x, y + 16, '0', fontsize=9, zorder=21, path_effects=HALO)
    ax.text(x + L, y + 16, label, fontsize=9, ha='center', zorder=21, path_effects=HALO)


def north(ax, x, y):
    ax.add_patch(FancyArrow(x, y, 0, 70, width=12, head_width=34, head_length=30, color='black', zorder=20))
    ax.text(x, y + 112, 'N', ha='center', fontsize=13, weight='bold', zorder=21, path_effects=HALO)


# =============================================================== 1. the real area, labelled
G = json.load(open(os.path.join(work, 'grid.json')))
x0, x1, y0, y1 = -1860.0, 570.0, -990.0, 570.0
im = Image.open(os.path.join(work, 'local_ortho_0p5.jpg'))
r = G['res_ortho']
crop = im.crop((int((x0 - G['x0']) / r), int((G['y1'] - y1) / r), int((x1 - G['x0']) / r), int((G['y1'] - y0) / r)))
crop = crop.resize((crop.width // 2, crop.height // 2), Image.LANCZOS)
a = np.asarray(crop).astype(float) / 255
nodata = a.min(-1) > 0.985                 # the Flemish ortho service is white outside Flanders
a[nodata] = (0.80, 0.79, 0.76)
grey = a.mean(-1, keepdims=True)
a = np.clip((0.55 * a + 0.45 * grey) * 0.85 + 0.12, 0, 1)
fig, ax = plt.subplots(figsize=(24, 24 * (y1 - y0) / (x1 - x0)), dpi=100)
ax.imshow(a, extent=(x0, x1, y0, y1), zorder=0)
st = json.load(open(os.path.join(game, 'stats.json')))
C, A, N = (np.array(st['axis'][k]) for k in ('c', 'a', 'n'))
for i, b in enumerate(st['bands']):
    poly = [C + A * b['u1'] + N * -900, C + A * b['u2'] + N * -900, C + A * b['u2'] + N * 900, C + A * b['u1'] + N * 900]
    # clip the band drawing to the study area by drawing it with the study outline as clip path
    patch = Polygon(poly, fc=(0.85, 0.1, 0.1, 0.30), ec=(0.7, 0, 0, 0.9), lw=1.5, hatch='///', zorder=5)
    ax.add_patch(patch)
    clip = Polygon(LR.STUDY, transform=ax.transData)
    patch.set_clip_path(clip)
    m = C + A * (b['u1'] + b['u2']) / 2 + N * 330
    ax.text(m[0], m[1], f"cut {b['what'][0]}\n{b['width']:.0f} m", color='white', fontsize=13, weight='bold',
            ha='center', va='center', zorder=12, path_effects=HALO_D)
ax.add_patch(Polygon(LR.STUDY, fill=False, ec='black', lw=5, zorder=8))
ax.add_patch(Polygon(LR.STUDY, fill=False, ec='#ffd23f', lw=2.5, zorder=9))
# rail, river labels
mapdraw_rail = mapdraw.load(data, 'rail')
for f in mapdraw_rail['features']:
    if f['geometry']['type'] == 'LineString' and f['properties'].get('railway') == 'rail':
        p = np.array(f['geometry']['coordinates'])
        ax.plot(*p.T, color='black', lw=3.5, zorder=6)
        ax.plot(*p.T, color='white', lw=1.5, zorder=6.1, dashes=(5, 5))
names = {}
for f in mapdraw.load(data, 'streets')['features']:
    p = f['properties']
    if f['geometry']['type'] == 'LineString' and p.get('name'):
        names.setdefault(p['name'], []).append(np.array(f['geometry']['coordinates']))
STREET_LABELS = ['Leiestraat', 'Brugstraat', 'Kasteelstraat', 'Koestraat', 'Ten Brielenlaan', 'Duivenstraat',
                 'Komenstraat', 'Magdalenastraat', 'Hansbekestraat', 'Speiestraat', 'Molenstraat', 'Stationsstraat',
                 'Westmolenstraat', 'Nieuwstraat', 'Sint-Medardusstraat', 'Akademiestraat', 'Klapperstraat']
for nm in STREET_LABELS:
    if nm not in names:
        continue
    segs = names[nm]
    seg = max(segs, key=lambda s: np.hypot(*np.diff(s, axis=0).T).sum())
    mid = seg[len(seg) // 2]
    d = seg[min(len(seg) - 1, len(seg) // 2 + 1)] - seg[max(0, len(seg) // 2 - 1)]
    ang = math.degrees(math.atan2(d[1], d[0]))
    if ang > 90:
        ang -= 180
    if ang < -90:
        ang += 180
    ax.text(mid[0], mid[1], nm, fontsize=8.5, color='#1a1a1a', rotation=ang, ha='center', va='center', zorder=11,
            rotation_mode='anchor', path_effects=HALO)
LAB = [
    (1, 'town_hall', 'Town hall (Stadhuis)'), (2, 'sint_maartensplein', 'Sint-Maartensplein'),
    (3, 'church_tower', 'Sint-Medarduskerk'), (4, 'steenakker', 'Steenakker'), (5, 'bridge_mid', 'Road bridge'),
    (6, 'station', 'Station'), (7, 'tobacco_museum', 'Tobacco museum'), (8, 'windmill', 'Briekenmolen'),
    (9, 'museum_footbridge', 'Footbridge (museum)'), (10, 'balokkenbrug', 'Balokkenbrug'),
    (11, 'marina', 'Marina (old-arm mouth)'), (12, 'bird_hide', 'Bird hide'),
    (13, 'park_cemetery', 'Parkbegraafplaats'), (14, 'old_cemetery', 'Old cemetery'),
    (15, 'lege_kruise', 'Lege Kruise'), (16, 'vrijdagmarkt', 'Vrijdagmarkt'),
    (17, 'old_arm_footbridge', 'Old-arm footbridge'), (18, 'building_site_field', 'Bare plot'),
]
OFF = {16: (14, 12), 3: (-14, -18, 'right'), 8: (-14, -14, 'right'), 2: (14, 8), 1: (14, -20)}
for n_, k, label in LAB:
    x, y = LR.LANDMARKS[k]
    ax.plot(x, y, 'o', ms=17, mfc='#c62828', mec='white', mew=2, zorder=14)
    ax.text(x, y, str(n_), color='white', fontsize=8.5, weight='bold', ha='center', va='center', zorder=15)
    o = OFF.get(n_, (14, -16))
    ax.text(x + o[0], y + o[1], label, fontsize=10, weight='bold', color='#111', zorder=15, path_effects=HALO,
            ha=o[2] if len(o) > 2 else 'left')
BIG = [((-260, -330), 'LEIE (canalised, 48-60 m wide)', -21), ((-1350, -460), 'LEIE', -2),
       ((-760, -640), 'DE BALOKKEN', 0), ((-640, -880), 'old Leie arm = border', -22),
       ((200, -500), 'FRANCE\n(Wervicq-Sud)', 0), ((-1700, 300), 'WALLONIA\n(Comines-Warneton)', 0),
       ((-1000, 420), 'railway (line 69)', 25), ((-700, 80), 'WERVIK', 0)]
for (x, y), t, rot in BIG:
    ax.text(x, y, t, fontsize=15 if t.isupper() or '\n' in t else 12, color='#0d2b45', weight='bold', ha='center',
            rotation=rot, zorder=13, path_effects=HALO, alpha=0.9)
ax.text(x0 + 30, y1 - 40, 'Wervik: the real area (as read from your outline) and the proposed cuts',
        fontsize=20, weight='bold', zorder=22, path_effects=HALO)
ax.text(x0 + 30, y1 - 90, f"Yellow outline: the area you described, {st['study_area_km2']:.2f} km², {st['length_real_m']} m "
        f"along the river.  Red hatched: the three bands removed in the plan (total "
        f"{sum(b['width'] for b in st['bands']):.0f} m); everything west of a band slides east.\n"
        f"Result: {st['length_game_m']} m long, {st['play_area_km2']:.2f} km² of play space (the extraction map is 1.43 km²). "
        f"Local frame: metres, origin = the town hall.", fontsize=11.5, zorder=22, path_effects=HALO, va='top')
scalebar(ax, x0 + 60, y0 + 70)
north(ax, x1 - 80, y0 + 60)
ax.text(x1 - 10, y0 + 12, 'Orthophoto: Digitaal Vlaanderen (winter 2025, Modellicentie Gratis Hergebruik). '
        'Streets and labels: © OpenStreetMap contributors (ODbL).', fontsize=8, ha='right', zorder=22,
        path_effects=HALO)
ax.set_xlim(x0, x1)
ax.set_ylim(y0, y1)
ax.set_aspect('equal')
ax.axis('off')
fig.subplots_adjust(0, 0, 1, 1)
fig.savefig(os.path.join(out, 'real_area_labelled.jpg'), dpi=100, pil_kwargs=dict(quality=86, optimize=True))
plt.close(fig)
print('real_area_labelled.jpg')

# =============================================================== 2. the zone plan (game layout)
pb = np.array(json.load(open(os.path.join(game, 'play_boundary.geojson')))['geometry']['coordinates'][0])
gx0, gx1, gy0, gy1 = -1840.0, 600.0, -850.0, 560.0
fig, ax = plt.subplots(figsize=(24, 24 * (gy1 - gy0) / (gx1 - gx0)), dpi=100)
ax.set_facecolor('#e9e4da')
mapdraw.draw(ax, game, scale=0.55, bld_col='#b9aa99', highlight_study=True)
outside = Polygon([(gx0, gy0), (gx1, gy0), (gx1, gy1), (gx0, gy1)], fc=(1, 1, 1, 0.55), ec='none', zorder=6)
ax.add_patch(outside)
outside.set_clip_path(Polygon(pb, transform=ax.transData))  # placeholder, replaced below
outside.remove()
# grey out everything outside the play boundary with an even-odd compound path
from matplotlib.path import Path as MPath  # noqa: E402

outer = np.array([(gx0, gy0), (gx1, gy0), (gx1, gy1), (gx0, gy1), (gx0, gy0)])
verts = np.vstack([outer, pb[::-1], pb[-1:]])
codes = [MPath.MOVETO] + [MPath.LINETO] * 3 + [MPath.CLOSEPOLY] + [MPath.MOVETO] + [MPath.LINETO] * (len(pb) - 1) + [MPath.CLOSEPOLY]
from matplotlib.patches import PathPatch  # noqa: E402

ax.add_patch(PathPatch(MPath(verts, codes), fc=(0.96, 0.95, 0.93, 0.72), ec='none', zorder=6))
ax.add_patch(Polygon(pb, fill=False, ec='#b00020', lw=3, zorder=7))
HEAT = {'hot': (0.86, 0.16, 0.12), 'warm': (0.95, 0.62, 0.10), 'quiet': (0.20, 0.55, 0.35)}
ZOFF = {10: (25, 35), 2: (-40, 0), 5: (-60, -32), 11: (45, -70)}
for zid, name, loot, heat, poly in PD.ZONES:
    col = HEAT[heat]
    ax.add_patch(Polygon(poly, fc=(*col, 0.16), ec=(*col, 0.95), lw=2.2, zorder=8, ls='-' if heat == 'hot' else '--'))
    c = np.array(poly).mean(0) + np.array(ZOFF.get(zid, (0, 0)))
    ax.plot(*c, 'o', ms=27, mfc=col, mec='white', mew=2.5, zorder=15)
    ax.text(*c, str(zid), color='white', fontsize=13, weight='bold', ha='center', va='center', zorder=16)
for sid, name, side, (x, y) in PD.SPAWNS:
    ax.plot(x, y, marker='^', ms=22, mfc='#1565c0', mec='white', mew=2, zorder=17)
    ax.text(x, y - 38, sid, color='#0d47a1', fontsize=12, weight='bold', ha='center', zorder=17, path_effects=HALO)
KCOL = {'always': '#2e7d32', 'timed': '#6a1b9a', 'paid': '#ef6c00', 'conditional': '#00838f'}
for xid, name, kind, who, (x, y), cond in PD.EXTRACTS:
    ax.plot(x, y, marker='D', ms=19, mfc=KCOL[kind], mec='white', mew=2, zorder=17)
    ax.text(x + 18, y + 14, f'{xid} {name}', color=KCOL[kind], fontsize=11.5, weight='bold', zorder=17,
            path_effects=HALO)
for cid, name, (x, y), note in PD.CROSSINGS:
    ax.plot(x, y, marker='s', ms=17, mfc='#fdd835', mec='black', mew=1.5, zorder=16)
    ax.text(x - 14, y - 30, cid, fontsize=11, weight='bold', ha='right', zorder=16, path_effects=HALO)
for pid, name, (x, y), h in PD.PERCHES:
    ax.plot(x, y, marker='*', ms=26, mfc='#212121', mec='white', mew=1.5, zorder=18)
for lid, name, p, q in PD.SIGHTLINES:
    ax.annotate('', xy=q, xytext=p, arrowprops=dict(arrowstyle='<->', color='#8e24aa', lw=1.8, ls=(0, (5, 3))),
                zorder=12)
    m = (np.array(p) + np.array(q)) / 2
    ax.text(*m, lid, color='#6a1b9a', fontsize=10, weight='bold', zorder=12, path_effects=HALO)
# seams of the closed bands
for b in st['bands']:
    u = b['u1'] + b['width']                 # the east edge stays put
    p0, p1 = C + A * u + N * -900, C + A * u + N * 900
    ax.plot([p0[0], p1[0]], [p0[1], p1[1]], color='#b00020', lw=1.2, ls=':', zorder=9)
    m = C + A * u + N * 420
    ax.text(m[0], m[1], f"seam {b['what'][0]}", color='#b00020', fontsize=9, rotation=-26, zorder=9,
            path_effects=HALO)
# legend panel (west of the play area)
lx, ly = gx0 + 20, gy1 - 25
ax.add_patch(Rectangle((gx0, gy0), 470, gy1 - gy0, fc='white', ec='#999', lw=1, zorder=29))
ax.text(lx, ly, 'Wervik: zone plan\n(phase A, game layout)', fontsize=18, weight='bold', zorder=30, va='top')
ax.text(lx, ly - 75, f"{st['length_game_m']} m long, ~750 m wide, {st['play_area_km2']:.2f} km², 16 players.\n"
        'The centre is 1:1. Three bands of 1960s-80s\nhousing and Balokken meadow are cut (red\n'
        'dotted seams); everything west of a seam\nslid east by the band width.',
        fontsize=10.5, zorder=30, va='top')
rows = [f'{zid:>2} {name} [{loot}]' for zid, name, loot, heat, poly in PD.ZONES]
for i, t in enumerate(rows):
    col = HEAT[PD.ZONES[i][3]]
    ax.text(lx, ly - 230 - i * 22, t, fontsize=9.5, color=col, weight='bold', zorder=30, va='top', family='monospace')
ky = ly - 230 - len(rows) * 22 - 14
legend = [('^', '#1565c0', 'Spawn zone (S7, S8 open with 16 players)'), ('D', '#2e7d32', 'Extract: always'),
          ('D', '#6a1b9a', 'Extract: timed'), ('D', '#ef6c00', 'Extract: paid'),
          ('D', '#00838f', 'Extract: conditional'), ('s', '#fdd835', 'River crossing (chokepoint)'),
          ('*', '#212121', 'Perch: belfry ~30 m, mill stage 3 m,\n    Balokken lookout 6 m')]
for i, (mk, col, t) in enumerate(legend):
    ax.plot(lx + 12, ky - i * 26 - 8, marker=mk, ms=12, mfc=col, mec='black' if mk == 's' else 'white', zorder=31)
    ax.text(lx + 34, ky - i * 26, t, fontsize=9.5, zorder=30, va='top')
ax.text(lx, ky - len(legend) * 26 - 20, 'Purple arrows: key sight lines L1-L6.\nZones: red hot, orange warm, green quiet.',
        fontsize=9.5, zorder=30, va='top')
scalebar(ax, gx1 - 600, gy0 + 40)
north(ax, gx1 - 50, gy0 + 40)
ax.text(gx1 - 10, gy0 + 8, 'Base data © OpenStreetMap contributors (ODbL); GRB © Digitaal Vlaanderen.', fontsize=8,
        ha='right', zorder=30, path_effects=HALO)
ax.set_xlim(gx0, gx1)
ax.set_ylim(gy0, gy1)
ax.set_aspect('equal')
ax.axis('off')
fig.subplots_adjust(0, 0, 1, 1)
fig.savefig(os.path.join(out, 'zone_plan.png'), dpi=100)
plt.close(fig)
print('zone_plan.png')

# =============================================================== travel times (game layout)
SPRINT = 7.0
URBAN = 1.25      # street-grid detour factor


def d(p, q):
    return float(np.hypot(*(np.array(p) - np.array(q))))


south = {'C1': PD.CROSSINGS[0][2], 'C2': PD.CROSSINGS[1][2], 'C4': PD.CROSSINGS[3][2]}


def is_south(p):
    # Balokken / the marina side: south of the river line through the crossings
    x, y = p
    return y < -300 - 0.0 * x and not (x > -100)


def route(p, q):
    if is_south(p) == is_south(q):
        return d(p, q) * URBAN, ''
    best = None
    for cid, c in south.items():
        t = (d(p, c) + d(c, q)) * URBAN
        if best is None or t < best[0]:
            best = (t, cid)
    return best


POIS = {'Town Hall': (5, 4), 'Church': (-141, -89), 'Steenakker': (26, 224), 'Station': (207, 415),
        'Museum': (-553, -215), 'Marina': (-339, -404), 'Balokken park': (-760, -500), 'Park cemetery': (-1077, -77)}
tab = {}
for a_, p in POIS.items():
    tab[a_] = {}
    for b_, q in POIS.items():
        if a_ != b_:
            t, via = route(p, q)
            tab[a_][b_] = [round(t / SPRINT), via]
spx = {}
for sid, name, side, p in PD.SPAWNS:
    ex = {}
    for xid, xn, kind, who, q, cond in PD.EXTRACTS:
        if who == 'everyone' or (who == 'west spawns') == (side == 'W'):
            t, via = route(p, q)
            ex[xid] = [round(t / SPRINT), via]
    spx[sid] = dict(name=name, side=side, to_town_hall=round(route(p, (5, 4))[0] / SPRINT), extracts=ex)
json.dump(dict(pois=tab, spawns=spx, sprint=SPRINT, detour=URBAN), open(os.path.join(work, 'travel.json'), 'w'),
          indent=1)
for k, v in spx.items():
    print(k, v)
for k, v in tab.items():
    print(k, v)
