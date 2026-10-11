"""The game layout: the real data inside the play boundary (layout_real.PLAY), optionally with cut bands removed along
the strip axis ("accordion cuts"). Since the user's crop (DIRECTION_LOG 26) BANDS is empty: the layout is 1:1.

With bands, everything east of a band stays where it is (the town hall stays at 0,0); everything west of a band moves east along
the strip axis by the band's width. Buildings whose centroid falls in a band are dropped; lines and areas are mapped
with a continuous piecewise-linear function (a band collapses to a seam), street segments wholly inside a band are
dropped.

usage: python -I compress.py <data_dir> <out_dir> [--plot out.png]
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.stdout.reconfigure(encoding='utf-8')
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402

import layout_real as LR  # noqa: E402
import osm_load  # noqa: E402

C, A, N = LR.axis_of(LR.STUDY)
# cut bands in u (metres along the strip axis from C); west -> east.
# Phase A proposed three bands (PHASE_A_BANDS). The user chose a crop of the top instead (DIRECTION_LOG 26); with it
# the area is 1.54 km^2 at 1:1, so no band is cut any more and the game layout is the real layout inside LR.PLAY.
PHASE_A_BANDS = [(-590.0, -380.0, 'A: Hansbekestraat estates, the building-site field, west Balokken woods'),
                 (-260.0, -150.0, 'B: Westmolenstraat / Wallestraat blocks, central Balokken meadow'),
                 (50.0, 170.0, 'C: Klapperstraat / Briekhoekstraat blocks, Balokken meadow between the museum '
                               'footbridge and the marina')]
BANDS = []
BOUNDARY = LR.PLAY


def u_of(p):
    return (np.asarray(p, float) - C) @ A


def shift_u(u):
    """Continuous map u -> u' (bands collapse; points west of a band move east by its width)."""
    u = np.asarray(u, float)
    out = u.copy()
    for u1, u2, _ in BANDS:
        w = u2 - u1
        out = np.where(u < u1, out + w, np.where(u < u2, out + (u2 - u), out))
    return out


def map_pts(p):
    p = np.asarray(p, float)
    u = u_of(p)
    return p + (shift_u(u) - u)[..., None] * A


def in_band(u):
    u = np.asarray(u, float)
    m = np.zeros(u.shape, bool)
    for u1, u2, _ in BANDS:
        m |= (u > u1) & (u < u2)
    return m


def run(data, out, plot=None):
    os.makedirs(out, exist_ok=True)
    stats = {}
    # densify the boundary so band seams (if any) are clean
    s = np.vstack([BOUNDARY, BOUNDARY[:1]])
    dense = np.vstack([np.linspace(p, q, max(2, int(np.hypot(*(q - p)) / 5))) for p, q in zip(s[:-1], s[1:])])
    keep = ~in_band(u_of(dense))
    play = map_pts(dense[keep])
    stats['study_area_km2'] = round(osm_load.poly_area(LR.STUDY) / 1e6, 3)
    stats['play_area_km2'] = round(osm_load.poly_area(play) / 1e6, 3)
    U = u_of(BOUNDARY)
    stats['length_real_m'] = round(float(U.ptp()))
    stats['length_game_m'] = round(float(U.ptp() - sum(b[1] - b[0] for b in BANDS)))
    bb = play.min(0), play.max(0)
    stats['play_bbox'] = [round(float(v)) for v in (*bb[0], *bb[1])]
    json.dump(dict(type='Feature', geometry=dict(type='Polygon', coordinates=[play.round(1).tolist()]),
                   properties=dict(kind='play_boundary_game')), open(os.path.join(out, 'play_boundary.geojson'), 'w'))
    path_play = Path(BOUNDARY)
    # buildings
    fc = json.load(open(os.path.join(data, 'buildings.geojson')))
    kept, dropped, kept_main, kept_all = [], 0, 0, 0
    for f in fc['features']:
        pr = f['properties']
        inside = bool(path_play.contains_point(pr['centroid']))
        uc = u_of(pr['centroid'])
        if in_band(uc):
            if inside:
                dropped += 1
            continue
        d = float(shift_u(uc) - uc)
        rings = [(np.array(r) + d * A).round(1).tolist() for r in f['geometry']['coordinates']]
        g = dict(f, geometry=dict(type='Polygon', coordinates=rings))
        g['properties'] = dict(pr, centroid=(np.array(pr['centroid']) + d * A).round(1).tolist(), shift_m=round(d, 1),
                               in_play=inside)
        kept.append(g)
        if inside:
            kept_all += 1
            if pr.get('grb_type') in ('hoofdgebouw', None):
                kept_main += 1
    stats['buildings_in_study_real'] = sum(1 for f in fc['features'] if f['properties'].get('in_study'))
    stats['buildings_main_in_study_real'] = sum(1 for f in fc['features'] if f['properties'].get('in_study')
                                                and f['properties'].get('grb_type') in ('hoofdgebouw', None))
    stats['buildings_dropped'] = dropped
    stats['buildings_in_play'] = kept_all
    stats['buildings_main_in_play'] = kept_main
    json.dump(dict(fc, features=kept), open(os.path.join(out, 'buildings.geojson'), 'w'), separators=(',', ':'))
    # lines and areas
    for name in ('streets', 'water', 'landuse', 'rail'):
        fc = json.load(open(os.path.join(data, f'{name}.geojson'), encoding='utf-8'))
        feats = []
        for f in fc['features']:
            g = f['geometry']
            if g['type'] == 'LineString':
                p = densify(np.array(g['coordinates']), 4.0)
                u = u_of(p)
                ib = in_band(u)
                # split into runs of segments that are not wholly inside a band
                runs, cur = [], [0]
                for i in range(1, len(p)):
                    if ib[i] and ib[i - 1] and np.floor(0) == 0 and _same_band(u[i], u[i - 1]):
                        if len(cur) > 1:
                            runs.append(cur)
                        cur = [i]
                    else:
                        cur.append(i)
                if len(cur) > 1:
                    runs.append(cur)
                for r in runs:
                    q = map_pts(p[r])
                    q = q[np.r_[True, np.hypot(*np.diff(q, axis=0).T) > 0.05]]
                    if len(q) > 1:
                        feats.append(dict(f, geometry=dict(type='LineString', coordinates=q.round(1).tolist())))
            elif g['type'] == 'Polygon':
                rings = [map_pts(densify(np.array(r), 4.0)).round(1).tolist() for r in g['coordinates']]
                feats.append(dict(f, geometry=dict(type='Polygon', coordinates=rings)))
        json.dump(dict(fc, features=feats), open(os.path.join(out, f'{name}.geojson'), 'w', encoding='utf-8'),
                  separators=(',', ':'), ensure_ascii=False)
    lm = {k: map_pts(np.array(v)).round(1).tolist() for k, v in LR.LANDMARKS.items()}
    stats['landmarks_game'] = lm
    stats['bands'] = [dict(u1=b[0], u2=b[1], width=b[1] - b[0], what=b[2],
                           west_edge_line=[(C + A * b[0] + N * -700).round(0).tolist(), (C + A * b[0] + N * 700).round(0).tolist()],
                           east_edge_line=[(C + A * b[1] + N * -700).round(0).tolist(), (C + A * b[1] + N * 700).round(0).tolist()])
                      for b in BANDS]
    stats['axis'] = dict(c=C.round(2).tolist(), a=A.round(5).tolist(), n=N.round(5).tolist())
    json.dump(stats, open(os.path.join(out, 'stats.json'), 'w'), indent=1)
    print(json.dumps({k: v for k, v in stats.items() if k not in ('landmarks_game', 'bands')}, indent=1))
    return stats


def densify(p, step):
    out = [p[0]]
    for a_, b_ in zip(p[:-1], p[1:]):
        k = int(np.hypot(*(b_ - a_)) // step)
        for t in range(1, k + 1):
            out.append(a_ + (b_ - a_) * t / (k + 1))
        out.append(b_)
    return np.array(out)


def _same_band(ua, ub):
    for u1, u2, _ in BANDS:
        if u1 < ua < u2 and u1 < ub < u2:
            return True
    return False


if __name__ == '__main__':
    run(sys.argv[1], sys.argv[2])
