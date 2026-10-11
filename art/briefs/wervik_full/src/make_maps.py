"""The two plan images: the labelled real area with the play boundary (ortho underlay) and the numbered zone plan.

usage: python -I make_maps.py <work_dir> <data_dir> <game_dir> <out_dir>
Writes out_dir/real_area_labelled.jpg, out_dir/zone_plan.png and work/travel.json.
Since DIRECTION_LOG 26 the play boundary is layout_real.PLAY (the top cropped, 1:1, no cut bands).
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
from matplotlib.patches import FancyArrow, PathPatch, Polygon, Rectangle  # noqa: E402
from matplotlib.path import Path as MPath  # noqa: E402
from PIL import Image  # noqa: E402

import layout_real as LR  # noqa: E402
import mapdraw  # noqa: E402
import plan_data as PD  # noqa: E402

Image.MAX_IMAGE_PIXELS = None
work, data, game, out = sys.argv[1:5]
os.makedirs(out, exist_ok=True)
HALO = [pe.withStroke(linewidth=3, foreground='white')]
HALO_D = [pe.withStroke(linewidth=3, foreground='black')]
MEAS = json.load(open(os.path.join(work, 'crop_measure.json')))


def scalebar(ax, x, y, L=500, label='500 m', color='black'):
    ax.add_patch(Rectangle((x, y), L / 2, 8, fc=color, ec=color, zorder=40))
    ax.add_patch(Rectangle((x + L / 2, y), L / 2, 8, fc='white', ec=color, zorder=40))
    ax.text(x, y + 16, '0', fontsize=9, zorder=41, path_effects=HALO)
    ax.text(x + L, y + 16, label, fontsize=9, ha='center', zorder=41, path_effects=HALO)


def north(ax, x, y):
    ax.add_patch(FancyArrow(x, y, 0, 70, width=12, head_width=34, head_length=30, color='black', zorder=40))
    ax.text(x, y + 112, 'N', ha='center', fontsize=13, weight='bold', zorder=41, path_effects=HALO)


def ring_path(outer, inner):
    o = np.vstack([outer, outer[:1]])
    i = np.vstack([inner, inner[:1]])
    verts = np.vstack([o, i])
    codes = ([MPath.MOVETO] + [MPath.LINETO] * (len(o) - 2) + [MPath.CLOSEPOLY]
             + [MPath.MOVETO] + [MPath.LINETO] * (len(i) - 2) + [MPath.CLOSEPOLY])
    return MPath(verts, codes)


# =============================================================== 1. the real area with the play boundary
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
# the cropped strip (phase-A outline minus the play area), greyed and hatched
crop_patch = PathPatch(ring_path(LR.STUDY, LR.PLAY[::-1]), fc=(0.15, 0.15, 0.15, 0.42), ec='none', hatch='\\\\',
                       zorder=5)
ax.add_patch(crop_patch)
ax.add_patch(Polygon(LR.STUDY, fill=False, ec='#ffd23f', lw=1.6, ls=(0, (6, 4)), zorder=8))
ax.add_patch(Polygon(LR.PLAY, fill=False, ec='black', lw=5.5, zorder=9))
ax.add_patch(Polygon(LR.PLAY, fill=False, ec='#ff6d00', lw=2.8, zorder=10))
for f in mapdraw.load(data, 'rail')['features']:
    if f['geometry']['type'] == 'LineString' and f['properties'].get('railway') == 'rail':
        p = np.array(f['geometry']['coordinates'])
        ax.plot(*p.T, color='black', lw=3.5, zorder=6)
        ax.plot(*p.T, color='white', lw=1.5, zorder=6.1, dashes=(5, 5))
# the edge roads, highlighted
for name, d, pts in LR.EDGE:
    p = np.asarray(pts, float)
    if 'cemetery' in name or 'chapel' in name:
        continue
    ax.plot(*p.T, color='#ffe082', lw=7, zorder=11, solid_capstyle='round', alpha=0.95)
    ax.plot(*p.T, color='#e65100', lw=2.2, zorder=11.1, solid_capstyle='round')
    mid = p[len(p) // 2]
    dvec = p[min(len(p) - 1, len(p) // 2 + 1)] - p[max(0, len(p) // 2 - 1)]
    ang = math.degrees(math.atan2(dvec[1], dvec[0]))
    ang = ang - 180 if ang > 90 else ang + 180 if ang < -90 else ang
    ax.text(mid[0] - 6, mid[1] + 18, name, fontsize=11, weight='bold', color='#bf360c', rotation=ang, ha='center',
            rotation_mode='anchor', zorder=12, path_effects=HALO)
# the cemeteries
NEW = np.array([(-1344, -229), (-1355, -261), (-1367, -321), (-1374, -383), (-1422, -383), (-1506, -397),
                (-1592, -419), (-1670, -444), (-1690, -422), (-1562, -266), (-1537, -210), (-1500, -201), (-1483, -194),
                (-1407, -208), (-1346, -226)])
OLD = np.array([(-788, 209), (-820, 318), (-988, 246), (-971, 190), (-968, 144), (-790, 208)])
ax.add_patch(Polygon(NEW, fc=(0.2, 0.75, 0.3, 0.25), ec='#1b5e20', lw=2.5, zorder=7))
ax.add_patch(Polygon(OLD, fc=(0.85, 0.1, 0.1, 0.25), ec='#b71c1c', lw=2.5, zorder=7))
oc = OLD.mean(0)
ax.plot([OLD[:, 0].min() + 20, OLD[:, 0].max() - 20], [OLD[:, 1].min() + 20, OLD[:, 1].max() - 20], color='#b71c1c',
        lw=3, zorder=7.5)
ax.plot([OLD[:, 0].min() + 20, OLD[:, 0].max() - 20], [OLD[:, 1].max() - 20, OLD[:, 1].min() + 20], color='#b71c1c',
        lw=3, zorder=7.5)
ax.text(oc[0], oc[1] + 95, 'OLD cemetery\n(Oude Stedelijke Begraafplaats)\nout of the map', fontsize=11, weight='bold',
        color='#b71c1c', ha='center', zorder=13, path_effects=HALO)
ax.text(-1520, -330, 'NEW cemetery\n(Parkbegraafplaats)\nits top = the edge', fontsize=11, weight='bold',
        color='#1b5e20', ha='center', zorder=13, path_effects=HALO)
LAB = [
    (1, 'town_hall', 'Town hall'), (2, 'sint_maartensplein', 'Sint-Maartensplein'),
    (3, 'church_tower', 'Sint-Medarduskerk'), (4, 'steenakker', 'Steenakker'), (5, 'bridge_mid', 'Road bridge'),
    (6, 'station', 'STATION'), (7, 'tobacco_museum', 'Tobacco museum'), (8, 'windmill', 'Briekenmolen'),
    (9, 'museum_footbridge', 'Footbridge (museum)'), (10, 'balokkenbrug', 'Balokkenbrug'),
    (11, 'marina', 'Marina'), (12, 'bird_hide', 'Bird hide'), (15, 'lege_kruise', 'Lege Kruise'),
    (16, 'vrijdagmarkt', 'Vrijdagmarkt'), (17, 'old_arm_footbridge', 'Old-arm footbridge'),
]
OFF = {16: (14, 12), 3: (-14, -18, 'right'), 8: (-14, -14, 'right'), 2: (14, 8), 1: (14, -20), 6: (16, 10)}
for n_, k, label in LAB:
    x, y = LR.LANDMARKS[k]
    big = k == 'station'
    ax.plot(x, y, 'o', ms=24 if big else 17, mfc='#c62828', mec='white', mew=2, zorder=14)
    ax.text(x, y, str(n_), color='white', fontsize=8.5, weight='bold', ha='center', va='center', zorder=15)
    o = OFF.get(n_, (14, -16))
    ax.text(x + o[0], y + o[1], label, fontsize=14 if big else 10, weight='bold', color='#111', zorder=15,
            path_effects=HALO, ha=o[2] if len(o) > 2 else 'left')
BIG = [((-260, -330), 'LEIE (canal, 48-60 m wide)', -21), ((-1350, -460), 'LEIE', -2),
       ((-760, -640), 'DE BALOKKEN', 0), ((-640, -880), 'old Leie arm = border', -22),
       ((200, -500), 'FRANCE\n(Wervicq-Sud)', 0), ((-1700, 300), 'WALLONIA\n(Comines-Warneton)', 0),
       ((-1000, 420), 'railway', 25), ((-430, 20), 'WERVIK', 0), ((-1180, 120), 'cropped', 25),
       ((-120, 380), 'cropped', -15)]
for (x, y), t, rot in BIG:
    ax.text(x, y, t, fontsize=15 if t.isupper() or '\n' in t else 12, color='#0d2b45', weight='bold', ha='center',
            rotation=rot, zorder=13, path_effects=HALO, alpha=0.9)
ax.text(x0 + 30, y1 - 40, 'Wervik: the play boundary after your answer (crop the top)', fontsize=20, weight='bold',
        zorder=22, path_effects=HALO)
ax.text(x0 + 30, y1 - 88,
        f"Orange: the new play boundary, {MEAS['play_area_km2']:.2f} km², {MEAS['length_m']} m long x "
        f"{MEAS['width_median_m']} m (median width; 420-1000 m), all at 1:1, no cuts.  Dashed yellow: the phase-A outline "
        f"({MEAS['study_area_km2']:.2f} km²); hatched: the {MEAS['cropped_km2']:.2f} km² cropped.\n"
        'The edge: the top of the new cemetery, then Hansbekestraat > Barrierestraat > Komenstraat > Lege Kruise > '
        'Duivenstraat > Steenakker > Molenstraat to the station. The edge roads stay playable; the far facades are the wall.',
        fontsize=11.5, zorder=22, path_effects=HALO, va='top')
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

# =============================================================== 2. the zone plan
pb = LR.PLAY
gx0, gx1, gy0, gy1 = -1870.0, 570.0, -990.0, 570.0
fig, ax = plt.subplots(figsize=(28, 28 * (gy1 - gy0) / (gx1 - gx0)), dpi=100)
ax.set_facecolor('#e9e4da')
mapdraw.draw(ax, game, scale=0.6, bld_col='#b9aa99', highlight_study=True)
outer = np.array([(gx0, gy0), (gx1, gy0), (gx1, gy1), (gx0, gy1)])
ax.add_patch(PathPatch(ring_path(outer, pb[::-1]), fc=(0.96, 0.95, 0.93, 0.72), ec='none', zorder=6))
ax.add_patch(Polygon(pb, fill=False, ec='#b00020', lw=3, zorder=7))
HEAT = {'hot': (0.86, 0.16, 0.12), 'warm': (0.95, 0.62, 0.10), 'quiet': (0.20, 0.55, 0.35)}
ZOFF = {2: (-40, 0), 5: (-60, -32), 11: (40, -60), 12: (-120, -40), 10: (0, 25)}
for zid, name, loot, heat, poly in PD.ZONES:
    col = HEAT[heat]
    ax.add_patch(Polygon(poly, fc=(*col, 0.16), ec=(*col, 0.95), lw=2.2, zorder=8, ls='-' if heat == 'hot' else '--'))
    c = np.array(poly).mean(0) + np.array(ZOFF.get(zid, (0, 0)))
    ax.plot(*c, 'o', ms=27, mfc=col, mec='white', mew=2.5, zorder=15)
    ax.text(*c, str(zid), color='white', fontsize=13, weight='bold', ha='center', va='center', zorder=16)
for sid, name, side, (x, y) in PD.SPAWNS:
    ax.plot(x, y, marker='^', ms=22, mfc='#1565c0', mec='white', mew=2, zorder=17)
    ax.text(x, y - 40, sid, color='#0d47a1', fontsize=12, weight='bold', ha='center', zorder=17, path_effects=HALO)
KCOL = {'always': '#2e7d32', 'timed': '#6a1b9a', 'paid': '#ef6c00', 'conditional': '#00838f'}
XOFF = {'X1': (18, 22), 'X6': (18, -30), 'X2': (-215, 22), 'X3': (18, -30)}
for xid, name, kind, who, (x, y), cond in PD.EXTRACTS:
    ax.plot(x, y, marker='D', ms=19, mfc=KCOL[kind], mec='white', mew=2, zorder=17)
    o = XOFF.get(xid, (18, 14))
    ax.text(x + o[0], y + o[1], f'{xid} {name}', color=KCOL[kind], fontsize=12, weight='bold', zorder=17,
            path_effects=HALO)
for cid, name, (x, y), note in PD.CROSSINGS:
    ax.plot(x, y, marker='s', ms=17, mfc='#fdd835', mec='black', mew=1.5, zorder=16)
    ax.text(x - 14, y + (14 if cid == 'C3' else -32), f'{cid} {name}', fontsize=11, weight='bold', ha='right', zorder=16,
            path_effects=HALO)
for pid, name, (x, y), h in PD.PERCHES:
    ax.plot(x, y, marker='*', ms=26, mfc='#212121', mec='white', mew=1.5, zorder=18)
for lid, name, p, q in PD.SIGHTLINES:
    ax.annotate('', xy=q, xytext=p, arrowprops=dict(arrowstyle='<->', color='#8e24aa', lw=1.8, ls=(0, (5, 3))),
                zorder=12)
    m = (np.array(p) + np.array(q)) / 2
    ax.text(*m, lid, color='#6a1b9a', fontsize=10, weight='bold', zorder=12, path_effects=HALO)
# legend panel, top left (outside the play area)
bx0, bx1, by1, by0 = gx0 + 10, -1360, gy1 - 10, -175
ax.add_patch(Rectangle((bx0, by0), bx1 - bx0, by1 - by0, fc='white', ec='#999', lw=1, zorder=29))
lx, ly = bx0 + 12, by1 - 12
ax.text(lx, ly, 'Wervik: zone plan', fontsize=18, weight='bold', zorder=30, va='top')
ax.text(lx, ly - 34, f"{MEAS['play_area_km2']:.2f} km², {MEAS['length_m']} m x ~{MEAS['width_median_m']} m, "
        f"1:1, 16 players.\nThe top cropped (your answer); no cuts.", fontsize=10.5, zorder=30, va='top')
rows = [f'{zid:>2} {name} [{loot}]' for zid, name, loot, heat, poly in PD.ZONES]
for i, t in enumerate(rows):
    col = HEAT[PD.ZONES[i][3]]
    ax.text(lx, ly - 92 - i * 21, t, fontsize=9.5, color=col, weight='bold', zorder=30, va='top', family='monospace')
ky = ly - 92 - len(rows) * 21 - 10
legend = [('^', '#1565c0', 'Spawn zone (S7, S8: 16 players)'), ('D', '#2e7d32', 'Extract: always'),
          ('D', '#6a1b9a', 'Extract: timed'), ('D', '#ef6c00', 'Extract: paid'),
          ('D', '#00838f', 'Extract: conditional'), ('s', '#fdd835', 'Crossing (chokepoint)'),
          ('*', '#212121', 'Perch: belfry ~30 m, windmill ring 3 m,\n    lookout 6 m')]
for i, (mk, col, t) in enumerate(legend):
    ax.plot(lx + 12, ky - i * 24 - 8, marker=mk, ms=12, mfc=col, mec='black' if mk == 's' else 'white', zorder=31)
    ax.text(lx + 34, ky - i * 24, t, fontsize=9.5, zorder=30, va='top')
ax.text(lx, ky - len(legend) * 24 - 16, 'Purple: key sight lines L1-L6. Zones: red hot,\norange warm, green quiet.',
        fontsize=9.5, zorder=30, va='top')
scalebar(ax, gx1 - 620, gy0 + 40)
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

# =============================================================== travel times (1:1 layout)
SPRINT = 7.0
URBAN = 1.25      # street-grid detour factor
CANAL = np.array(PD.CANAL, float)
CROSS = {c[0]: np.array(c[2], float) for c in PD.CROSSINGS}


def canal_y(x):
    return float(np.interp(x, CANAL[:, 0], CANAL[:, 1]))


def region(p):
    x, y = p
    if y >= canal_y(x):
        return 'town'
    return 'balokken' if x < -255 else 'border'


def d(p, q):
    return float(np.hypot(*(np.asarray(p, float) - np.asarray(q, float))))


def route(p, q):
    rp, rq = region(p), region(q)
    if rp == rq:
        return d(p, q) * URBAN, ''
    if {rp, rq} == {'town', 'balokken'}:
        return min(((d(p, CROSS[c]) + d(CROSS[c], q)) * URBAN, c) for c in ('C1', 'C2'))
    if {rp, rq} == {'town', 'border'}:
        return (d(p, CROSS['C3']) + d(CROSS['C3'], q)) * URBAN, 'C3'
    # balokken <-> border: back over C1 or C2, through town, over C3
    b = p if rp == 'balokken' else q
    o = q if rp == 'balokken' else p
    return min(((d(b, CROSS[c]) + d(CROSS[c], CROSS['C3']) + d(CROSS['C3'], o)) * URBAN, c + '+C3')
               for c in ('C1', 'C2'))


POIS = {'Town Hall Square': (35, 42), 'Church Square': (-141, -89), 'Market Square': (26, 224), 'Station': (207, 415),
        'Tobacco Museum': (-669, -273), 'Marina': (-370, -420), 'Nature Park': (-1000, -620),
        'West Cemetery': (-1479, -279)}
tab = {}
for a_, p in POIS.items():
    tab[a_] = {b_: [round(route(p, q)[0] / SPRINT), route(p, q)[1]] for b_, q in POIS.items() if a_ != b_}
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
