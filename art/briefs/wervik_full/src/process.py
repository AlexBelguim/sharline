"""Build the clean vector layer (local frame, metres) from OSM + GRB + DHMV.

usage: python -I process.py <raw_dir> <work_dir> <out_data_dir>

Writes to <out_data_dir>:
  buildings.geojson   GRB footprints: ground z, eave/ridge/max heights above ground (DHMV II nDSM), roof colour (ortho),
                      GRB type, OSM tags (name, building kind) where an OSM building overlaps
  streets.geojson     OSM highway centrelines: class, name, surface, carriageway width (GRB WBN) and facade-to-facade
                      width (GRB GBG), both medians of perpendicular probes every 4 m
  water.geojson       river / pond polygons and waterway lines (OSM)
  rail.geojson        rail lines and platforms (OSM)
  landuse.geojson     landuse / leisure / natural polygons (OSM)
  landmarks.geojson   named points of interest used in the plan
  dtm_4m.png + dtm_4m.json   16-bit terrain heights (DHMV II DTM), 4 m grid
and work/measure.json with the measurements quoted in DATA.md.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402
from PIL import Image  # noqa: E402

import geo  # noqa: E402
import grb_load  # noqa: E402
import osm_load  # noqa: E402

raw, work, outd = sys.argv[1:4]
os.makedirs(outd, exist_ok=True)
G = json.load(open(os.path.join(work, 'grid.json')))
DTM = np.load(os.path.join(work, 'local_dtm.npy'))
DSM = np.load(os.path.join(work, 'local_dsm.npy'))
Image.MAX_IMAGE_PIXELS = None
ORTHO = np.asarray(Image.open(os.path.join(work, 'local_ortho_0p5.jpg')))
X0, X1, Y0, Y1 = G['x0'], G['x1'], G['y0'], G['y1']
# Export extent (the strip plus a margin; the treatment-plant lobe west of x -1800 is left out on purpose)
EX = (-1850.0, 560.0, -980.0, 560.0)


def h_at(a, x, y, res=1.0):
    """Bilinear sample of a 1 m local raster at local x, y."""
    fx = (np.asarray(x) - X0) / res - 0.5
    fy = (Y1 - np.asarray(y)) / res - 0.5
    h, w = a.shape
    x0 = np.clip(np.floor(fx).astype(int), 0, w - 2)
    y0 = np.clip(np.floor(fy).astype(int), 0, h - 2)
    tx = np.clip(fx - x0, 0, 1)
    ty = np.clip(fy - y0, 0, 1)
    return (a[y0, x0] * (1 - tx) * (1 - ty) + a[y0, x0 + 1] * tx * (1 - ty) + a[y0 + 1, x0] * (1 - tx) * ty
            + a[y0 + 1, x0 + 1] * tx * ty)


def inside_pts(ring, step=1.0):
    mn, mx = ring.min(0), ring.max(0)
    xs = np.arange(np.floor(mn[0]) + step / 2, mx[0], step)
    ys = np.arange(np.floor(mn[1]) + step / 2, mx[1], step)
    if len(xs) == 0 or len(ys) == 0:
        return np.zeros((0, 2))
    gx, gy = np.meshgrid(xs, ys)
    P = np.column_stack([gx.ravel(), gy.ravel()])
    return P[Path(ring).contains_points(P)]


def area(r):
    return osm_load.poly_area(r)


def rdp(pts, eps):
    if len(pts) < 3:
        return pts
    a, b = pts[0], pts[-1]
    ab = b - a
    n = np.hypot(*ab)
    if n < 1e-9:
        d = np.hypot(*(pts - a).T)
    else:
        d = np.abs(ab[0] * (pts[:, 1] - a[1]) - ab[1] * (pts[:, 0] - a[0])) / n
    i = int(np.argmax(d))
    if d[i] > eps:
        return np.vstack([rdp(pts[:i + 1], eps)[:-1], rdp(pts[i:], eps)])
    return np.vstack([a, b])


def simplify_ring(r, eps=0.15):
    if len(r) < 5:
        return r
    # split the closed ring at the point farthest from the first
    i = int(np.argmax(np.hypot(*(r - r[0]).T)))
    s = np.vstack([rdp(r[:i + 1], eps)[:-1], rdp(r[i:], eps)])
    return s if len(s) >= 4 else r


def in_ext(p):
    return p[:, 0].max() > EX[0] and p[:, 0].min() < EX[1] and p[:, 1].max() > EX[2] and p[:, 1].min() < EX[3]


def rnd(a, n=1):
    return [[round(float(x), n), round(float(y), n)] for x, y in a]


def feat(geom_type, coords, props):
    return dict(type='Feature', geometry=dict(type=geom_type, coordinates=coords), properties=props)


def fc(name, feats):
    return dict(type='FeatureCollection', name=name,
                frame=dict(desc='local metres: x east, y north, origin = Wervik town hall centroid',
                           origin_lat=geo.LAT0, origin_lon=geo.LON0, m_per_deg_lat=round(geo.MLAT, 3),
                           m_per_deg_lon=round(geo.MLON, 3),
                           to_wgs84='lat = origin_lat + y / m_per_deg_lat; lon = origin_lon + x / m_per_deg_lon',
                           heights='metres; z_ground is TAW (Belgian datum), other heights are above z_ground'),
                features=feats)


# ------------------------------------------------------------------ OSM
ways, rels, nodes, meta = osm_load.load(os.path.join(raw, 'osm', 'wervik_osm.json'))
osm_bld = [w for w in ways if 'building' in w['tags'] and w['closed'] and in_ext(w['pts'])]
osm_bld_paths = [(Path(w['pts']), w) for w in osm_bld]

# ------------------------------------------------------------------ buildings (GRB, plus OSM where GRB has none)
import layout_real as LR  # noqa: E402

STUDY = Path(LR.STUDY)
_s = np.vstack([LR.STUDY, LR.STUDY[:1]])
STUDY_DENSE = np.vstack([np.linspace(p, q, max(2, int(np.hypot(*(q - p)) / 10))) for p, q in zip(_s[:-1], _s[1:])])
grb = [b for b in grb_load.load(raw, 'GBG') if in_ext(b['rings'][0])]
for b in grb:
    b['source'] = 'GRB'
grb_paths = [Path(b['rings'][0]) for b in grb]
grb_bbox = np.array([np.r_[b['rings'][0].min(0), b['rings'][0].max(0)] for b in grb])
n_osm = 0
for w in osm_bld:
    c = w['pts'].mean(0)
    near = np.where((grb_bbox[:, 0] < c[0] + 30) & (grb_bbox[:, 2] > c[0] - 30) & (grb_bbox[:, 1] < c[1] + 30)
                    & (grb_bbox[:, 3] > c[1] - 30))[0]
    pts = np.vstack([w['pts'], c[None]])
    if any(grb_paths[i].contains_points(pts).any() for i in near):
        continue
    # keep the backdrop only near the study area (the Wervicq-Sud river front, the Komen strip)
    if not STUDY.contains_point(c) and np.min(np.hypot(*(STUDY_DENSE - c).T)) > 220:
        continue
    # outside Flanders (Comines-Warneton / Wervicq-Sud): OSM footprint (Walloon PICC / French cadastre imports)
    grb.append(dict(rings=[w['pts']], source='OSM', props=dict(OIDN=None, LBLTYPE=None, osm_id=w['id'])))
    n_osm += 1
print('osm-only buildings', n_osm)
bfeats = []
heights_for_stats = []
for b in grb:
    ring = b['rings'][0]
    a = area(ring)
    P = inside_pts(ring, 1.0)
    if len(P) < 2:
        c = ring.mean(0)
        P = np.vstack([P, c[None]])
    g = h_at(DTM, P[:, 0], P[:, 1])
    s = h_at(DSM, P[:, 0], P[:, 1])
    zg = float(np.median(h_at(DTM, ring[:, 0], ring[:, 1])))
    nd = s - zg
    # eave: DSM sampled 0.8 m inside along the outline (dense), robust low quantile of the outline heights
    seg = np.diff(np.vstack([ring, ring[:1]]), axis=0)
    samples = []
    cw = np.sign(np.sum(ring[:, 0] * np.roll(ring[:, 1], -1) - np.roll(ring[:, 0], -1) * ring[:, 1]))  # +1 = ccw
    for p, d in zip(ring, seg):
        L = np.hypot(*d)
        if L < 0.5:
            continue
        n = np.array([-d[1], d[0]]) / L * (1 if cw > 0 else -1)   # inward normal
        for t in np.arange(0.25, L, 1.0):
            samples.append(p + d * (t / L) + n * 0.8)
    if samples:
        S = np.array(samples)
        edge = h_at(DSM, S[:, 0], S[:, 1]) - zg
        eave = float(np.percentile(edge, 30))
    else:
        eave = float(np.percentile(nd, 30))
    ridge = float(np.percentile(nd, 95))
    hmax = float(nd.max())
    # roof colour: median ortho RGB over the inner points
    oi = np.clip(((Y1 - P[:, 1]) / 0.5).astype(int), 0, ORTHO.shape[0] - 1)
    oj = np.clip(((P[:, 0] - X0) / 0.5).astype(int), 0, ORTHO.shape[1] - 1)
    rgb = np.median(ORTHO[oi, oj], axis=0).astype(int).tolist()
    c = P.mean(0)
    osm_tags = {}
    for path, w in osm_bld_paths:
        if path.contains_point(c):
            osm_tags = {k: v for k, v in w['tags'].items() if k in ('building', 'name', 'amenity', 'historic',
                                                                    'building:levels', 'height', 'man_made')}
            break
    pr = b['props']
    if b['source'] == 'OSM' and (hmax < 2.0 or osm_tags.get('amenity') == 'parking_space'):
        continue    # OSM-only outlines with no height in the DSM are carports, parking bays or demolished
    props = dict(source=b['source'], grb_oidn=pr.get('OIDN'), grb_type=pr.get('LBLTYPE'), area_m2=round(a, 1),
                 in_study=bool(STUDY.contains_point(c)),
                 z_ground=round(zg, 2), h_eave=round(max(eave, 0.0), 1), h_p50=round(max(float(np.median(nd)), 0.0), 1),
                 h_ridge=round(max(ridge, 0.0), 1),
                 h_max=round(max(hmax, 0.0), 1), roof_rgb=rgb, centroid=[round(float(c[0]), 1), round(float(c[1]), 1)])
    if pr.get('osm_id'):
        props['osm_way'] = pr['osm_id']
    if pr.get('OPNDATUM'):
        props['grb_surveyed'] = pr['OPNDATUM']
    # DHMV II was flown in 2013-2015: a footprint surveyed later with almost no height in the DSM was built after it
    if b['source'] == 'GRB' and str(pr.get('OPNDATUM', '')) >= '2015-06' and props['h_p50'] < 2.5:
        props['height_note'] = 'newer than DHMV II (2013-2015): height unknown, use photos'
    props.update({f'osm_{k}': v for k, v in osm_tags.items()})
    rings_out = [rnd(simplify_ring(r))[:] for r in b['rings']]
    for r in rings_out:
        if r[0] != r[-1]:
            r.append(r[0])
    bfeats.append(feat('Polygon', rings_out, props))
    heights_for_stats.append((a, ridge, eave))
json.dump(fc('buildings', bfeats), open(os.path.join(outd, 'buildings.geojson'), 'w'), separators=(',', ':'))
print('buildings', len(bfeats))

# ------------------------------------------------------------------ masks for width probes (0.5 m)
R = 0.5
W_ = int((X1 - X0) / R)
H_ = int((Y1 - Y0) / R)


def rasterize(polys):
    m = np.zeros((H_, W_), bool)
    for ring in polys:
        mn, mx = ring.min(0), ring.max(0)
        j0, j1 = int(max((mn[0] - X0) / R, 0)), int(min((mx[0] - X0) / R + 1, W_))
        i0, i1 = int(max((Y1 - mx[1]) / R, 0)), int(min((Y1 - mn[1]) / R + 1, H_))
        if j1 <= j0 or i1 <= i0:
            continue
        xs = X0 + (np.arange(j0, j1) + 0.5) * R
        ys = Y1 - (np.arange(i0, i1) + 0.5) * R
        gx, gy = np.meshgrid(xs, ys)
        inside = Path(ring).contains_points(np.column_stack([gx.ravel(), gy.ravel()])).reshape(gx.shape)
        m[i0:i1, j0:j1] |= inside
    return m


bmask = rasterize([b['rings'][0] for b in grb])
# OSM buildings fill the French side (GRB stops at the border)
bmask |= rasterize([w['pts'] for w in osm_bld])
wbn = grb_load.load(raw, 'WBN')
rmask = rasterize([b['rings'][0] for b in wbn])
np.save(os.path.join(work, 'mask_buildings_0p5.npy'), bmask)
np.save(os.path.join(work, 'mask_roads_0p5.npy'), rmask)


def mask_at(m, x, y):
    j = ((x - X0) / R).astype(int)
    i = ((Y1 - y) / R).astype(int)
    ok = (i >= 0) & (i < H_) & (j >= 0) & (j < W_)
    out = np.zeros(len(x), bool)
    out[ok] = m[i[ok], j[ok]]
    return out


def probe(pts, step=4.0, maxd=40.0):
    """Median carriageway width and facade-to-facade width along a polyline."""
    seg = np.diff(pts, axis=0)
    lens = np.hypot(*seg.T)
    rw, fw = [], []
    for p, d, L in zip(pts[:-1], seg, lens):
        if L < 1e-6:
            continue
        u = d / L
        n = np.array([-u[1], u[0]])
        for t in np.arange(step / 2, L, step):
            c = p + u * t
            ts = np.arange(0.25, maxd, 0.25)
            res = []
            for side in (1, -1):
                q = c[None] + side * n[None] * ts[:, None]
                rm = mask_at(rmask, q[:, 0], q[:, 1])
                bm = mask_at(bmask, q[:, 0], q[:, 1])
                r_out = ts[np.argmax(~rm)] if (~rm).any() else maxd
                b_hit = ts[np.argmax(bm)] if bm.any() else np.inf
                res.append((r_out, b_hit))
            if mask_at(rmask, c[None, 0], c[None, 1])[0]:
                rw.append(res[0][0] + res[1][0])
            fw.append(res[0][1] + res[1][1])
    rw_m = float(np.median(rw)) if rw else None
    fw = np.array(fw)
    fin = fw[np.isfinite(fw)]
    fw_m = float(np.median(fin)) if len(fin) > len(fw) * 0.5 else None
    return rw_m, fw_m


HW_KEEP = {'trunk', 'primary', 'secondary', 'tertiary', 'residential', 'unclassified', 'living_street', 'service',
           'pedestrian', 'track', 'footway', 'path', 'cycleway', 'steps', 'trunk_link', 'primary_link',
           'secondary_link', 'tertiary_link'}
sfeats = []
for w in ways:
    t = w['tags']
    if t.get('highway') not in HW_KEEP or not in_ext(w['pts']) or t.get('area') == 'yes':
        continue
    p = w['pts']
    rw, fw = (None, None)
    if t['highway'] not in ('footway', 'path', 'cycleway', 'steps', 'track'):
        rw, fw = probe(p)
    props = dict(osm_id=w['id'], highway=t['highway'], name=t.get('name'), ref=t.get('ref'),
                 surface=t.get('surface'), oneway=t.get('oneway'), bridge=t.get('bridge'), layer=t.get('layer'),
                 osm_width=t.get('width'), length_m=round(float(np.hypot(*np.diff(p, axis=0).T).sum()), 1),
                 carriageway_m=None if rw is None else round(rw, 1),
                 facade_to_facade_m=None if fw is None else round(fw, 1))
    sfeats.append(feat('LineString', rnd(p), props))
# pedestrian areas (squares)
for w in ways:
    t = w['tags']
    if t.get('highway') == 'pedestrian' and t.get('area') == 'yes' and in_ext(w['pts']):
        sfeats.append(feat('Polygon', [rnd(w['pts'])], dict(osm_id=w['id'], highway='pedestrian_area',
                                                             name=t.get('name'), area_m2=round(area(w['pts']), 1))))
json.dump(fc('streets', sfeats), open(os.path.join(outd, 'streets.geojson'), 'w'), separators=(',', ':'))
print('streets', len(sfeats))

# ------------------------------------------------------------------ water, rail, landuse
wf = []
for r in rels:
    t = r['tags']
    if t.get('natural') == 'water' or t.get('waterway') == 'riverbank':
        for ring in r['outer']:
            if len(ring) > 3 and in_ext(ring):
                wf.append(feat('Polygon', [rnd(ring)], dict(kind=t.get('water', 'water'), name=t.get('name'),
                                                            osm_rel=r['id'], role='outer')))
for w in ways:
    t = w['tags']
    if not in_ext(w['pts']):
        continue
    if w['closed'] and (t.get('natural') == 'water' or t.get('waterway') == 'riverbank'):
        wf.append(feat('Polygon', [rnd(w['pts'])], dict(kind=t.get('water', 'water'), name=t.get('name'),
                                                        osm_id=w['id'], area_m2=round(area(w['pts']), 1))))
    elif 'waterway' in t and not w['closed']:
        wf.append(feat('LineString', rnd(w['pts']), dict(waterway=t['waterway'], name=t.get('name'), osm_id=w['id'])))
json.dump(fc('water', wf), open(os.path.join(outd, 'water.geojson'), 'w'), separators=(',', ':'))
rf = []
for w in ways:
    t = w['tags']
    if not in_ext(w['pts']):
        continue
    if t.get('railway') in ('rail', 'disused', 'abandoned', 'platform') or t.get('public_transport') == 'platform':
        g = 'Polygon' if w['closed'] else 'LineString'
        c = [rnd(w['pts'])] if g == 'Polygon' else rnd(w['pts'])
        rf.append(feat(g, c, dict(railway=t.get('railway'), name=t.get('name'), electrified=t.get('electrified'),
                                  tracks=t.get('tracks'), ref=t.get('ref'), osm_id=w['id'])))
json.dump(fc('rail', rf), open(os.path.join(outd, 'rail.geojson'), 'w'), separators=(',', ':'))
LU = ('landuse', 'leisure', 'natural', 'amenity')
LU_VALS = {'forest', 'wood', 'grass', 'meadow', 'farmland', 'residential', 'industrial', 'cemetery', 'park',
           'recreation_ground', 'wetland', 'scrub', 'retail', 'commercial', 'railway', 'allotments', 'garden',
           'pitch', 'playground', 'parking', 'grave_yard', 'school', 'marina', 'village_green', 'construction',
           'brownfield', 'orchard', 'sports_centre', 'heath', 'farmyard', 'greenfield', 'flowerbed'}
lf = []
for w in ways:
    t = w['tags']
    k = next((t[k] for k in LU if t.get(k) in LU_VALS), None)
    if k and w['closed'] and in_ext(w['pts']) and 'building' not in t:
        lf.append(feat('Polygon', [rnd(simplify_ring(w['pts'], 0.5))], dict(kind=k, name=t.get('name'), osm_id=w['id'],
                                                                         area_m2=round(area(w['pts']), 1))))
for r in rels:
    t = r['tags']
    k = next((t[k] for k in LU if t.get(k) in LU_VALS), None)
    if k:
        for ring in r['outer']:
            if len(ring) > 3 and in_ext(ring):
                lf.append(feat('Polygon', [rnd(simplify_ring(ring, 0.5))], dict(kind=k, name=t.get('name'),
                                                                             osm_rel=r['id'])))
json.dump(fc('landuse', lf), open(os.path.join(outd, 'landuse.geojson'), 'w'), separators=(',', ':'))
print('water', len(wf), 'rail', len(rf), 'landuse', len(lf))

# ------------------------------------------------------------------ DTM 2 m PNG16
step = 4
d2 = DTM[::step, ::step]
# crop to the export extent
j0 = int((EX[0] - X0) / step)
j1 = int((EX[1] - X0) / step)
i0 = int((Y1 - EX[3]) / step)
i1 = int((Y1 - EX[2]) / step)
d2 = d2[i0:i1, j0:j1]
lo, hi = float(np.floor(d2.min())), float(np.ceil(d2.max()))
img = np.round((d2 - lo) / (hi - lo) * 65535).astype(np.uint16)
Image.fromarray(img).save(os.path.join(outd, 'dtm_4m.png'))
json.dump(dict(x0=EX[0], x1=EX[1], y0=EX[2], y1=EX[3], m_per_px=step, z_min_taw=lo, z_max_taw=hi,
               decode='z_TAW = z_min + pixel/65535 * (z_max - z_min); row 0 = north edge (y1)',
               source='DHMV II DTM 1 m (Digitaal Vlaanderen), bilinear resample to the local frame, every 4th sample'),
          open(os.path.join(outd, 'dtm_4m.json'), 'w'), indent=1)
print('dtm', img.shape, lo, hi)
