"""Load an Overpass JSON into local-frame geometry (ways as polylines/polygons, multipolygons assembled)."""
import json

import numpy as np

import geo


def load(path):
    d = json.load(open(path, encoding='utf-8'))
    nodes = {}
    tagged_nodes = []
    ways = {}
    rels = []
    for e in d['elements']:
        if e['type'] == 'node' and 'lat' in e:
            nodes[e['id']] = (e['lat'], e['lon'])
            if e.get('tags'):
                tagged_nodes.append(e)
        elif e['type'] == 'way':
            if e['id'] not in ways or e.get('tags'):
                ways[e['id']] = e
        elif e['type'] == 'relation':
            rels.append(e)
    ids = np.array(list(nodes.keys()))
    ll = np.array(list(nodes.values()))
    x, y = geo.ll_to_xy(ll[:, 0], ll[:, 1])
    xy = {i: (a, b) for i, a, b in zip(ids, x, y)}
    out_ways = []
    for w in ways.values():
        pts = [xy[n] for n in w.get('nodes', []) if n in xy]
        if len(pts) < 2:
            continue
        out_ways.append(dict(id=w['id'], tags=w.get('tags', {}), pts=np.array(pts), nodes=w.get('nodes', []),
                             closed=w.get('nodes', [None])[0] == w.get('nodes', [None])[-1]))
    wmap = {w['id']: w for w in out_ways}
    out_rels = []
    for r in rels:
        outers, inners = [], []
        for m in r.get('members', []):
            if m['type'] == 'way' and m['ref'] in wmap:
                (inners if m.get('role') == 'inner' else outers).append(wmap[m['ref']])
        out_rels.append(dict(id=r['id'], tags=r.get('tags', {}), outer=join_rings(outers), inner=join_rings(inners),
                             members=r.get('members', [])))
    pts_nodes = []
    for n in tagged_nodes:
        a, b = xy[n['id']]
        pts_nodes.append(dict(id=n['id'], tags=n['tags'], xy=(a, b)))
    return out_ways, out_rels, pts_nodes, d.get('osm3s', {})


def join_rings(ways):
    """Join way segments into closed rings (by node ids)."""
    segs = [list(zip(w['nodes'], map(tuple, w['pts']))) if len(w['nodes']) == len(w['pts']) else None for w in ways]
    segs = [s for s in segs if s]
    rings = []
    while segs:
        cur = segs.pop(0)
        changed = True
        while cur[0][0] != cur[-1][0] and changed:
            changed = False
            for i, s in enumerate(segs):
                if s[0][0] == cur[-1][0]:
                    cur = cur + s[1:]
                elif s[-1][0] == cur[-1][0]:
                    cur = cur + s[::-1][1:]
                elif s[-1][0] == cur[0][0]:
                    cur = s + cur[1:]
                elif s[0][0] == cur[0][0]:
                    cur = s[::-1] + cur[1:]
                else:
                    continue
                segs.pop(i)
                changed = True
                break
        rings.append(np.array([p for _, p in cur]))
    return rings


def poly_area(p):
    x, y = p[:, 0], p[:, 1]
    return 0.5 * abs(np.dot(x, np.roll(y, -1)) - np.dot(y, np.roll(x, -1)))
