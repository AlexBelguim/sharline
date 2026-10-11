"""Measure the cropped play area (layout_real.PLAY) against the original outline. usage: python -I crop_measure.py <data> <out.json>"""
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

data, out = sys.argv[1:3]
P, S = LR.PLAY, LR.STUDY
aP, aS = osm_load.poly_area(P), osm_load.poly_area(S)
c, a, n = LR.axis_of(S)                     # the same axis as phase A
UVp = LR.uv(P, c, a, n)
path = Path(P)
widths = []
for u in np.arange(UVp[:, 0].min() + 50, UVp[:, 0].max(), 50):
    vs = np.arange(-900, 900, 2.0)
    pts = c + a * u + n * vs[:, None]
    widths.append(path.contains_points(pts).sum() * 2)
widths = np.array(widths)
# the town only (north of the river): the width of the built strip
res = dict(play_area_km2=round(aP / 1e6, 3), study_area_km2=round(aS / 1e6, 3), cropped_km2=round((aS - aP) / 1e6, 3),
           length_m=round(float(np.ptp(UVp[:, 0]))), width_median_m=round(float(np.median(widths))),
           width_p10_m=round(float(np.percentile(widths, 10))), width_max_m=round(float(widths.max())),
           players_per_km2_16=round(16 / (aP / 1e6), 1))
fc = json.load(open(os.path.join(data, 'buildings.geojson')))
cnt = dict(main=0, annex=0, osm=0)
for f in fc['features']:
    pr = f['properties']
    if path.contains_point(pr['centroid']):
        if pr['source'] == 'OSM':
            cnt['osm'] += 1
        elif pr['grb_type'] == 'hoofdgebouw':
            cnt['main'] += 1
        else:
            cnt['annex'] += 1
res['buildings_in_play'] = cnt
res['main_buildings_in_play'] = cnt['main'] + cnt['osm']
# the edge road
L = 0.0
for name, d, pts in LR.EDGE:
    p = np.asarray(pts, float)
    L += float(np.hypot(*np.diff(p, axis=0).T).sum())
res['edge_length_m'] = round(L)
res['edge_roads'] = [e[0] for e in LR.EDGE]
# with band A (210 m) still cut, for comparison
u1, u2 = -590.0, -380.0
UV = LR.uv(P, c, a, n)
mask = (UV[:, 0] > u1) & (UV[:, 0] < u2)
band_area = 0.0
for u in np.arange(u1 + 1, u2, 2.0):
    vs = np.arange(-900, 900, 2.0)
    band_area += path.contains_points(c + a * u + n * vs[:, None]).sum() * 2 * 2
res['with_band_A'] = dict(area_km2=round((aP - band_area) / 1e6, 3), length_m=round(float(np.ptp(UVp[:, 0])) - 210))
# cemeteries
ways, rels, nodes, _ = osm_load.load(os.path.join(os.path.dirname(os.path.abspath(data)), '..', 'wervik_raw', 'osm',
                                                  'wervik_osm.json')) if False else (None, None, None, None)
print(json.dumps(res, indent=1))
json.dump(res, open(out, 'w'), indent=1)
