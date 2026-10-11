"""Measurements for DATA.md / PLAN.md. usage: python -I measure.py <work> <data_dir>"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402

import layout_real as LR  # noqa: E402
import osm_load  # noqa: E402

work, data = sys.argv[1:3]
P = LR.STUDY
area = osm_load.poly_area(P)
c, a, n = LR.axis_of(P)
UV = LR.uv(P, c, a, n)
print(f'study area {area / 1e6:.3f} km2; axis bearing {math.degrees(math.atan2(a[0], a[1])):.1f} deg; '
      f'length {UV[:, 0].ptp():.0f} m; width (max) {UV[:, 1].ptp():.0f} m')
# width profile across the axis every 100 m
path = Path(P)
for u in np.arange(np.floor(UV[:, 0].min() / 100) * 100 + 50, UV[:, 0].max(), 150):
    vs = np.arange(-800, 800, 2.0)
    pts = c + a * u + n * vs[:, None]
    ins = path.contains_points(pts)
    print(f'  u {u:6.0f}: width {ins.sum() * 2:5.0f} m')
L = {k: np.array(v, float) for k, v in LR.LANDMARKS.items()}


def d(p, q):
    return float(np.hypot(*(L[p] - L[q])))


pairs = [('town_hall', 'church_tower'), ('town_hall', 'station'), ('town_hall', 'bridge_mid'),
         ('church_tower', 'bridge_mid'), ('town_hall', 'steenakker'), ('church_tower', 'tobacco_museum'),
         ('tobacco_museum', 'park_cemetery'), ('park_cemetery', 'station'), ('museum_footbridge', 'balokkenbrug'),
         ('bridge_mid', 'museum_footbridge'), ('church_tower', 'balokkenbrug'), ('church_tower', 'station'),
         ('church_tower', 'bird_hide'), ('church_tower', 'marina'), ('church_tower', 'steenakker'),
         ('town_hall', 'tobacco_museum')]
out = dict(study_area_km2=round(area / 1e6, 3), axis_bearing_deg=round(math.degrees(math.atan2(a[0], a[1])), 1),
           length_m=round(float(UV[:, 0].ptp())), width_max_m=round(float(UV[:, 1].ptp())), distances={})
for p, q in pairs:
    out['distances'][f'{p}-{q}'] = round(d(p, q))
    print(f'{p:16s} -> {q:16s} {d(p, q):6.0f} m  ({d(p, q) / 7.0:4.0f} s sprint)')
# buildings in the study area
fc = json.load(open(os.path.join(data, 'buildings.geojson')))
cnt = dict(main=0, annex=0, other=0)
heights = []
for f in fc['features']:
    pr = f['properties']
    if not path.contains_point(pr['centroid']):
        continue
    t = pr['grb_type']
    k = 'main' if t == 'hoofdgebouw' else 'annex' if t == 'bijgebouw' else 'other'
    cnt[k] += 1
    if k == 'main':
        heights.append((pr['h_eave'], pr['h_ridge'], pr['area_m2']))
H = np.array(heights)
out['buildings'] = cnt
out['main_heights'] = dict(eave_median=round(float(np.median(H[:, 0])), 1), ridge_median=round(float(np.median(H[:, 1])), 1),
                           ridge_p90=round(float(np.percentile(H[:, 1], 90)), 1), area_median=round(float(np.median(H[:, 2])), 1),
                           n_ridge_over_15=int((H[:, 1] > 15).sum()))
print('buildings in study area', cnt, out['main_heights'])
# tall buildings
tall = sorted([(pr['properties']['h_max'], pr['properties']['centroid'], pr['properties'].get('osm_name'),
                pr['properties']['h_ridge']) for pr in fc['features']
               if path.contains_point(pr['properties']['centroid']) and pr['properties']['h_ridge'] > 14],
              key=lambda t: -t[0])[:20]
for t in tall:
    print('  tall', t)
out['tall'] = [dict(h_max=t[0], centroid=t[1], name=t[2], h_ridge=t[3]) for t in tall]
# river width across the canal at a few stations: water mask from the OSM water polygons
wf = json.load(open(os.path.join(data, 'water.geojson'), encoding='utf-8'))
polys = [Path(np.array(f['geometry']['coordinates'][0])) for f in wf['features'] if f['geometry']['type'] == 'Polygon']
river = [(-17, -154, 'at the road bridge'), (-656, -409, 'at the museum footbridge'),
         (-1364, -468, 'at the Balokkenbrug'), (250, -55, 'by the Leiekaai (east)'), (-400, -305, 'at the old-arm mouth')]
out['river_widths'] = {}
for x, y, label in river:
    best = None
    for ang in np.radians(np.arange(0, 180, 3)):
        dvec = np.array([math.cos(ang), math.sin(ang)])
        ts = np.arange(-150, 150, 0.5)
        pts = np.array([x, y]) + ts[:, None] * dvec
        ins = np.zeros(len(ts), bool)
        for pp in polys:
            ins |= pp.contains_points(pts)
        # contiguous run through the centre
        i0 = len(ts) // 2
        if not ins[i0]:
            continue
        lo = i0
        while lo > 0 and ins[lo - 1]:
            lo -= 1
        hi = i0
        while hi < len(ts) - 1 and ins[hi + 1]:
            hi += 1
        w = (hi - lo + 1) * 0.5
        if best is None or w < best:
            best = w
    out['river_widths'][label] = best
    print(f'river width {label}: {best} m')
# Sint-Maartensplein / Steenakker / church square open areas (from the building mask): free area in a disc
json.dump(out, open(os.path.join(work, 'measure.json'), 'w'), indent=1)
