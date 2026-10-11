"""Prepare the centre blockout for Blender: building outlines with roof samples (DHMV II DSM), a ground height grid
and a painted ground texture from the vector layers.

usage: python -I blockout_prep.py <work_dir> <data_dir> <out_dir>
Writes out_dir/blockout.json (z relative to Z_REF = the town hall's ground) and out_dir/ground.png.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402
from matplotlib.path import Path  # noqa: E402
from PIL import Image, ImageDraw, ImageFilter  # noqa: E402
from scipy.ndimage import gaussian_filter, median_filter  # noqa: E402

work, data, out = sys.argv[1:4]
os.makedirs(out, exist_ok=True)
G = json.load(open(os.path.join(work, 'grid.json')))
DTM = np.load(os.path.join(work, 'local_dtm.npy'))
DSM = np.load(os.path.join(work, 'local_dsm.npy'))
DSM_MED = gaussian_filter(median_filter(DSM, size=3), 0.8)
# the church: smoothed nave and aisles (no buttress spikes), the raw DSM only inside the west tower's footprint
DSM_CH = gaussian_filter(median_filter(DSM, size=5), 1.2)
_ti = slice(int(G['y1'] - (-89.0)), int(G['y1'] - (-107.0)))
_tj = slice(int(-184.0 - G['x0']), int(-169.0 - G['x0']))
DSM_CH[_ti, _tj] = np.maximum(DSM_CH[_ti, _tj], DSM[_ti, _tj])
X0, X1, Y0, Y1 = -470.0, 330.0, -330.0, 370.0     # blockout region (local frame)
Z_REF = 17.65                                      # town hall ground (TAW)
WATER_Z = 11.9                                     # Leie water level (DSM over open water)


def h_at(a, x, y):
    fx = (np.asarray(x) - G['x0']) - 0.5
    fy = (G['y1'] - np.asarray(y)) - 0.5
    h, w = a.shape
    x0 = np.clip(np.floor(fx).astype(int), 0, w - 2)
    y0 = np.clip(np.floor(fy).astype(int), 0, h - 2)
    tx = np.clip(fx - x0, 0, 1)
    ty = np.clip(fy - y0, 0, 1)
    return (a[y0, x0] * (1 - tx) * (1 - ty) + a[y0, x0 + 1] * tx * (1 - ty) + a[y0 + 1, x0] * (1 - tx) * ty
            + a[y0 + 1, x0 + 1] * tx * ty)


def load(name):
    return json.load(open(os.path.join(data, f'{name}.geojson'), encoding='utf-8'))


water_paths = [Path(np.array(f['geometry']['coordinates'][0])) for f in load('water')['features']
               if f['geometry']['type'] == 'Polygon']
# only the river (and big ponds) cut the ground; fountain basins stay painted
big_water = [Path(np.array(f['geometry']['coordinates'][0])) for f in load('water')['features']
             if f['geometry']['type'] == 'Polygon'
             and np.ptp(np.array(f['geometry']['coordinates'][0]), axis=0).max() > 80]

blds = []
for f in load('buildings')['features']:
    pr = f['properties']
    c = np.array(pr['centroid'])
    if not (X0 + 10 < c[0] < X1 - 10 and Y0 + 10 < c[1] < Y1 - 10):
        continue
    ring = np.array(f['geometry']['coordinates'][0])[:-1]
    if len(ring) < 3 or pr['area_m2'] < 6:
        continue
    # orientation: make it counter-clockwise
    s = np.sum(ring[:, 0] * np.roll(ring[:, 1], -1) - np.roll(ring[:, 0], -1) * ring[:, 1])
    if s < 0:
        ring = ring[::-1]
    if pr['h_max'] < 1.5:
        continue
    src = DSM_CH if pr['h_max'] > 35 else DSM_MED
    zg = pr['z_ground']
    # densified outline, sampled 0.6 m inside
    bpts = []
    for a, b in zip(ring, np.roll(ring, -1, axis=0)):
        L = np.hypot(*(b - a))
        k = max(1, int(L // 1.0))
        for t in range(k):
            bpts.append(a + (b - a) * t / k)
    bpts = np.array(bpts)
    nxt = np.roll(bpts, -1, axis=0)
    prv = np.roll(bpts, 1, axis=0)
    tang = nxt - prv
    tang /= np.maximum(np.hypot(*tang.T), 1e-6)[:, None]
    inward = np.stack([-tang[:, 1], tang[:, 0]], 1)
    zb = h_at(src, *(bpts + inward * 0.9).T)
    # interior samples every 1 m (cell centres)
    mn, mx = ring.min(0), ring.max(0)
    xs = np.arange(np.floor(mn[0]) + 0.5, mx[0], 1.0)
    ys = np.arange(np.floor(mn[1]) + 0.5, mx[1], 1.0)
    gx, gy = np.meshgrid(xs, ys)
    P = np.column_stack([gx.ravel(), gy.ravel()])
    path = Path(ring)
    P = P[path.contains_points(P, radius=-0.4)] if len(P) else P
    zi = h_at(src, *P.T) if len(P) else np.zeros(0)
    floor = zg + 2.4
    zb = np.maximum(zb, floor)
    zi = np.maximum(zi, floor)
    if pr.get('height_note'):
        # built after the 2013-2015 lidar flight: a plain flat-roofed block (3 storeys if large, else 2)
        hh = 9.3 if pr['area_m2'] > 120 else 6.3
        zb = np.full_like(zb, zg + hh)
        zi = np.full_like(zi, zg + hh)
    r, g, b = pr['roof_rgb']
    if r > g + 18 and r > b + 25:
        roof = 'tile'
    elif (r + g + b) / 3 > 150:
        roof = 'light'
    else:
        roof = 'slate'
    name = pr.get('osm_name') or ''
    kind = 'church' if 'Medardus' in name else 'civic' if abs(c[0] - 4.6) < 3 and abs(c[1] - 1.2) < 3 else 'house'
    blds.append(dict(ring=ring.round(2).tolist(), b=bpts.round(2).tolist(), zb=(zb - Z_REF).round(2).tolist(),
                     p=P.round(2).tolist(), zi=(zi - Z_REF).round(2).tolist(), zg=round(zg - Z_REF, 2), roof=roof,
                     kind=kind, src=pr.get('source'), c=c.tolist()))

# ground grid (2 m), water lowered below the water plane
GS = 2.0
gxs = np.arange(X0, X1 + 0.1, GS)
gys = np.arange(Y0, Y1 + 0.1, GS)
GX, GY = np.meshgrid(gxs, gys)
Z = h_at(DTM, GX, GY)
pts = np.column_stack([GX.ravel(), GY.ravel()])
wm = np.zeros(len(pts), bool)
for wp in big_water:
    wm |= wp.contains_points(pts)
Zf = Z.ravel()
Zf[wm] = WATER_Z - 1.2
Z = Zf.reshape(Z.shape)

# painted ground texture (0.33 m / px)
RES = 0.33
W, H = int((X1 - X0) / RES), int((Y1 - Y0) / RES)
# base: paved vs green from the orthophoto (winter: grass reads green, paving grey/beige), painted flat
Image.MAX_IMAGE_PIXELS = None
ortho = np.asarray(Image.open(os.path.join(work, 'local_ortho_0p5.jpg')).convert('RGB')).astype(np.int16)
oi0, oj0 = int((G['y1'] - Y1) / 0.5), int((X0 - G['x0']) / 0.5)
osub = ortho[oi0:oi0 + int((Y1 - Y0) / 0.5), oj0:oj0 + int((X1 - X0) / 0.5)]
R_, G_, B_ = osub[..., 0], osub[..., 1], osub[..., 2]
green = ((G_ - R_ > 4) & (G_ - B_ > 2)) | ((G_ > R_) & (G_ - B_ > 12))
green = median_filter(green.astype(np.uint8), size=5).astype(bool)
base = np.where(green[..., None], np.array([118, 140, 88], np.uint8), np.array([172, 164, 150], np.uint8))
img = Image.fromarray(base.astype(np.uint8)).resize((W, H), Image.NEAREST)


def px(p):
    p = np.asarray(p, float)
    return [((x - X0) / RES, (Y1 - y) / RES) for x, y in p]


d = ImageDraw.Draw(img)
LU = {'grass': (128, 150, 92), 'park': (120, 146, 88), 'cemetery': (118, 140, 90), 'grave_yard': (118, 140, 90),
      'forest': (88, 112, 70), 'wood': (88, 112, 70), 'scrub': (104, 126, 78), 'meadow': (134, 152, 96),
      'parking': (150, 146, 138), 'pitch': (120, 150, 90), 'playground': (170, 150, 120),
      'residential': None, 'industrial': (150, 146, 140), 'retail': (160, 154, 146), 'commercial': (160, 154, 146),
      'railway': (130, 120, 110), 'construction': (170, 150, 118)}
for f in load('landuse')['features']:
    col = LU.get(f['properties']['kind'])
    if col and f['geometry']['type'] == 'Polygon':
        d.polygon(px(f['geometry']['coordinates'][0]), fill=col)
# road surfaces: GRB wegbaan was rasterized in process.py; use the 0.5 m mask
rm = np.load(os.path.join(work, 'mask_roads_0p5.npy'))
j0, i0 = int((X0 - G['x0']) / 0.5), int((G['y1'] - Y1) / 0.5)
sub = rm[i0:i0 + int((Y1 - Y0) / 0.5), j0:j0 + int((X1 - X0) / 0.5)]
mask = Image.fromarray((sub * 255).astype(np.uint8)).resize((W, H), Image.NEAREST)
img.paste(Image.new('RGB', (W, H), (168, 160, 148)), (0, 0), mask)          # pavements / setts base
for f in load('streets')['features']:
    pr = f['properties']
    g = f['geometry']
    if g['type'] == 'Polygon':
        d.polygon(px(g['coordinates'][0]), fill=(190, 180, 164))           # squares (pedestrian areas)
for f in load('streets')['features']:
    pr = f['properties']
    g = f['geometry']
    if g['type'] != 'LineString':
        continue
    hw = pr['highway']
    if hw in ('footway', 'path', 'cycleway', 'steps', 'pedestrian', 'track'):
        col, w = (176, 162, 140), 1.6
    else:
        sett = (pr.get('surface') or '') in ('sett', 'cobblestone', 'paving_stones', 'unhewn_cobblestone')
        col = (122, 112, 102) if sett else (86, 86, 90)
        rw = pr.get('carriageway_m') or 8
        w = min(max(rw * 0.55, 3.2), 9.0) if hw not in ('service',) else 3.0
    d.line(px(g['coordinates']), fill=col, width=max(1, int(w / RES)), joint='curve')
for f in load('rail')['features']:
    g = f['geometry']
    if g['type'] == 'LineString':
        d.line(px(g['coordinates']), fill=(96, 84, 74), width=int(4 / RES))
    else:
        d.polygon(px(g['coordinates'][0]), fill=(150, 140, 128))
for f in load('water')['features']:
    if f['geometry']['type'] == 'Polygon':
        d.polygon(px(f['geometry']['coordinates'][0]), fill=(62, 104, 128))
img = img.filter(ImageFilter.GaussianBlur(0.6))
img.save(os.path.join(out, 'ground.png'))

# trees from OSM nodes are not in the vector layers; use the nDSM canopy outside buildings instead (3 m grid)
bm = np.load(os.path.join(work, 'mask_buildings_0p5.npy'))
trees = []
for y in np.arange(Y0 + 2, Y1 - 2, 3.0):
    for x in np.arange(X0 + 2, X1 - 2, 3.0):
        i, j = int((G['y1'] - y) / 0.5), int((x - G['x0']) / 0.5)
        if bm[max(i - 4, 0):i + 5, max(j - 4, 0):j + 5].any():
            continue
        nd = float(h_at(DSM, x, y) - h_at(DTM, x, y))
        if 4.0 < nd < 30 and not any(wp.contains_point((x, y)) for wp in water_paths[:3]):
            trees.append([round(x, 1), round(y, 1), round(float(h_at(DTM, x, y)) - Z_REF, 2), round(nd, 1)])
bridges = []
for f in load('bridges')['features']:
    pr = f['properties']
    if pr['kind'] != 'bridge_outline':
        continue
    ring = np.array(f['geometry']['coordinates'][0])
    c = ring.mean(0)
    if X0 < c[0] < X1 and Y0 < c[1] < Y1 and pr['length_m'] > 30:
        bridges.append(dict(name=pr['name'], ring=ring.round(2).tolist(), length=pr['length_m'], width=pr['width_m']))
json.dump(dict(region=[X0, X1, Y0, Y1], z_ref=Z_REF, water_z=round(WATER_Z - Z_REF, 2), grid_step=GS,
               grid_w=len(gxs), grid_h=len(gys), ground=(Z - Z_REF).round(2).ravel().tolist(), buildings=blds,
               trees=trees, bridges=bridges),
          open(os.path.join(out, 'blockout.json'), 'w'), separators=(',', ':'))
print('buildings', len(blds), 'trees', len(trees), 'ground', Z.shape, 'tex', W, H)
