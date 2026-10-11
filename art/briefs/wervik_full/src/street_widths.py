"""Summarise carriageway and facade widths per street name. usage: python -I street_widths.py <streets.geojson> [names...]"""
import json
import sys
from collections import defaultdict

import numpy as np

fc = json.load(open(sys.argv[1], encoding='utf-8'))
want = set(sys.argv[2:])
acc = defaultdict(lambda: dict(L=0.0, rw=[], fw=[], cls=set()))
for f in fc['features']:
    p = f['properties']
    if f['geometry']['type'] != 'LineString' or not p.get('name'):
        continue
    if want and p['name'] not in want:
        continue
    a = acc[p['name']]
    a['L'] += p['length_m']
    a['cls'].add(p['highway'])
    if p.get('carriageway_m'):
        a['rw'] += [p['carriageway_m']] * max(1, int(p['length_m'] // 10))
    if p.get('facade_to_facade_m'):
        a['fw'] += [p['facade_to_facade_m']] * max(1, int(p['length_m'] // 10))
rows = sorted(acc.items(), key=lambda kv: -kv[1]['L'])
for name, a in rows[:80]:
    rw = f"{np.median(a['rw']):.1f}" if a['rw'] else '-'
    fw = f"{np.median(a['fw']):.1f}" if a['fw'] else '-'
    print(f"{name:32s} {'/'.join(sorted(a['cls'])):24s} len {a['L']:7.0f}  carriageway {rw:>5}  facades {fw:>5}")
