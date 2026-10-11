"""Bridge outlines (OSM man_made=bridge) and bridge ways (bridge=yes) with deck heights from the DHMV II DSM.

usage: python -I bridges.py <raw_dir> <work_dir> <data_dir>   -> data_dir/bridges.geojson
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402

import geo  # noqa: E402
import osm_load  # noqa: E402

raw, work, data = sys.argv[1:4]
G = json.load(open(os.path.join(work, 'grid.json')))
DSM = np.load(os.path.join(work, 'local_dsm.npy'))
DTM = np.load(os.path.join(work, 'local_dtm.npy'))


def at(a, x, y):
    j = np.clip((np.asarray(x) - G['x0']).astype(int), 0, a.shape[1] - 1)
    i = np.clip((G['y1'] - np.asarray(y)).astype(int), 0, a.shape[0] - 1)
    return a[i, j]


ways, rels, nodes, _ = osm_load.load(os.path.join(raw, 'osm', 'wervik_osm.json'))
feats = []
for w in ways:
    t = w['tags']
    p = w['pts']
    if not (-1850 < p[:, 0].mean() < 560 and -980 < p[:, 1].mean() < 560):
        continue
    if t.get('man_made') == 'bridge' and w['closed']:
        P = p
        mn, mx = P.min(0), P.max(0)
        gx, gy = np.meshgrid(np.arange(mn[0], mx[0], 1.0), np.arange(mn[1], mx[1], 1.0))
        Q = np.column_stack([gx.ravel(), gy.ravel()])
        Q = Q[Path(P).contains_points(Q)]
        z = at(DSM, *Q.T) if len(Q) else np.array([0.0])
        # principal axis = length
        c = P.mean(0)
        u, s, vt = np.linalg.svd(P - c)
        L = float(np.ptp((P - c) @ vt[0]))
        Wd = float(np.ptp((P - c) @ vt[1]))
        feats.append(dict(type='Feature', geometry=dict(type='Polygon', coordinates=[p.round(1).tolist()]),
                          properties=dict(kind='bridge_outline', name=t.get('name'), osm_id=w['id'],
                                          length_m=round(L, 1), width_m=round(Wd, 1),
                                          deck_dsm_p50_taw=round(float(np.percentile(z, 50)), 2),
                                          top_dsm_p98_taw=round(float(np.percentile(z, 98)), 2))))
    elif t.get('bridge') == 'yes' and ('highway' in t or 'railway' in t):
        z = at(DSM, *p.T)
        feats.append(dict(type='Feature', geometry=dict(type='LineString', coordinates=p.round(1).tolist()),
                          properties=dict(kind='bridge_way', highway=t.get('highway'), railway=t.get('railway'),
                                          name=t.get('name'), osm_id=w['id'], layer=t.get('layer'),
                                          length_m=round(float(np.hypot(*np.diff(p, axis=0).T).sum()), 1),
                                          deck_dsm_taw=[round(float(v), 2) for v in z])))
json.dump(dict(type='FeatureCollection', name='bridges', features=feats),
          open(os.path.join(data, 'bridges.geojson'), 'w', encoding='utf-8'), separators=(',', ':'), ensure_ascii=False)
for f in feats:
    pr = f['properties']
    if pr['kind'] == 'bridge_outline':
        print(pr)
    elif pr['length_m'] > 25:
        print(pr['kind'], pr['name'], pr['highway'], pr['railway'], pr['length_m'], 'deck', pr['deck_dsm_taw'][:3], '...',
              round(float(np.mean(f['geometry']['coordinates'], axis=0)[0])), round(float(np.mean(f['geometry']['coordinates'], axis=0)[1])))
