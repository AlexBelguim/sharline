"""Extra counts for DATA.md. usage: python -I stats_extra.py <work> <data>"""
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402

import layout_real as LR  # noqa: E402

work, data = sys.argv[1:3]
S = Path(LR.STUDY)
st = json.load(open(os.path.join(data, 'streets.geojson'), encoding='utf-8'))
L = Counter()
names = set()
for f in st['features']:
    if f['geometry']['type'] != 'LineString':
        continue
    p = np.array(f['geometry']['coordinates'])
    m = S.contains_points(p)
    if not m.any():
        continue
    seg = np.hypot(*np.diff(p, axis=0).T)
    inside = (m[:-1] & m[1:])
    L[f['properties']['highway']] += float(seg[inside].sum())
    if f['properties'].get('name'):
        names.add(f['properties']['name'])
print('street length in study (km):', {k: round(v / 1000, 2) for k, v in L.most_common()})
print('named streets:', len(names))
G = json.load(open(os.path.join(work, 'grid.json')))
dtm = np.load(os.path.join(work, 'local_dtm.npy'))
xs = np.arange(G['x0'] + 0.5, G['x1'], 4.0)
ys = np.arange(G['y1'] - 0.5, G['y0'], -4.0)
gx, gy = np.meshgrid(xs, ys)
pts = np.column_stack([gx.ravel(), gy.ravel()])
ins = S.contains_points(pts)
j = ((pts[ins, 0] - G['x0'])).astype(int)
i = ((G['y1'] - pts[ins, 1])).astype(int)
z = dtm[i, j]
print('DTM in study: min %.1f p5 %.1f median %.1f p95 %.1f max %.1f' % (z.min(), *np.percentile(z, [5, 50, 95]), z.max()))
lu = json.load(open(os.path.join(data, 'landuse.geojson'), encoding='utf-8'))
A = Counter()
for f in lu['features']:
    r = np.array(f['geometry']['coordinates'][0])
    if S.contains_point(r.mean(0)):
        x, y = r[:, 0], r[:, 1]
        A[f['properties']['kind']] += 0.5 * abs(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1)))
print('landuse in study (ha):', {k: round(v / 1e4, 1) for k, v in A.most_common(14)})
b = json.load(open(os.path.join(data, 'buildings.geojson')))
src = Counter()
notes = 0
areas = []
for f in b['features']:
    p = f['properties']
    if p.get('in_study'):
        src[p['source']] += 1
        notes += bool(p.get('height_note'))
        areas.append(p['area_m2'])
print('buildings in study by source', dict(src), 'flagged newer than DHMV', notes, 'footprint total ha',
      round(sum(areas) / 1e4, 1))
