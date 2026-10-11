"""Load GRB GeoJSON (EPSG:31370) layers into the local frame."""
import json
import os

import numpy as np

import geo


def rings_of(geom):
    t = geom['type']
    c = geom['coordinates']
    if t == 'Polygon':
        return [c]
    if t == 'MultiPolygon':
        return c
    if t == 'LineString':
        return [[c]]
    if t == 'MultiLineString':
        return [[l] for l in c]
    if t == 'Point':
        return [[[c]]]
    return []


def load(raw, layer):
    fc = json.load(open(os.path.join(raw, 'grb', f'{layer}.geojson'), encoding='utf-8'))
    out = []
    allpts = []
    idx = []
    for fi, f in enumerate(fc['features']):
        if not f.get('geometry'):
            continue
        for pi, poly in enumerate(rings_of(f['geometry'])):
            for ri, ring in enumerate(poly):
                a = np.asarray(ring, float)[:, :2]
                allpts.append(a)
                idx.append((fi, pi, ri, len(a)))
    if not allpts:
        return []
    P = np.vstack(allpts)
    x, y = geo.l72_to_xy(P[:, 0], P[:, 1])
    L = np.column_stack([x, y])
    k = 0
    polys = {}
    for fi, pi, ri, n in idx:
        polys.setdefault((fi, pi), []).append(L[k:k + n])
        k += n
    for (fi, pi), rings in polys.items():
        out.append(dict(props=fc['features'][fi]['properties'], rings=rings))
    return out
