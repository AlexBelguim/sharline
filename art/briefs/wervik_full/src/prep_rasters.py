"""Resample the DHMV DSM/DTM (and the orthophoto) from Lambert 72 into the local frame.

usage: python -I prep_rasters.py <raw_dir> <work_dir>
Local grid: x -2000..700, y -1050..650 (row 0 = north edge), 1 m for heights, 0.5 m for the ortho.
Writes work/local_dtm.npy, local_dsm.npy (float32, metres TAW), local_ortho_0p5.jpg and grid.json.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np  # noqa: E402
import tifffile  # noqa: E402
from PIL import Image  # noqa: E402

import geo  # noqa: E402

Image.MAX_IMAGE_PIXELS = None
raw, work = sys.argv[1], sys.argv[2]
X0, X1, Y0, Y1 = -2000.0, 700.0, -1050.0, 650.0


def grid(res):
    xs = np.arange(X0 + res / 2, X1, res, dtype=np.float64)
    ys = np.arange(Y1 - res / 2, Y0, -res, dtype=np.float64)
    gx, gy = np.meshgrid(xs, ys)
    return gx, gy


def bilinear(a, fx, fy):
    h, w = a.shape
    x0 = np.clip(np.floor(fx).astype(np.int64), 0, w - 2)
    y0 = np.clip(np.floor(fy).astype(np.int64), 0, h - 2)
    tx = np.clip(fx - x0, 0, 1)
    ty = np.clip(fy - y0, 0, 1)
    return (a[y0, x0] * (1 - tx) * (1 - ty) + a[y0, x0 + 1] * tx * (1 - ty) + a[y0 + 1, x0] * (1 - tx) * ty
            + a[y0 + 1, x0 + 1] * tx * ty)


def read_tif(p):
    with tifffile.TiffFile(p) as t:
        pg = t.pages[0]
        a = pg.asarray().astype(np.float32)
        tags = {tg.name: tg.value for tg in pg.tags.values()}
    sx, sy, _ = tags['ModelPixelScaleTag']
    tp = tags['ModelTiepointTag']
    return a, tp[3], tp[4], sx, sy


gx, gy = grid(1.0)
lx, ly = geo.xy_to_l72(gx.ravel(), gy.ravel())
for name in ('dtm', 'dsm'):
    a, ox, oy, sx, sy = read_tif(os.path.join(raw, 'dhmv', f'{name}_1m_clean.tif'))
    # pixel-is-area: pixel (i, j) covers ox + i*sx .. ; sample at the centre convention (-0.5)
    fx = (lx - ox) / sx - 0.5
    fy = (oy - ly) / sy - 0.5
    v = bilinear(a, fx, fy).reshape(gx.shape).astype(np.float32)
    np.save(os.path.join(work, f'local_{name}.npy'), v)
    print(name, v.shape, float(v.min()), float(v.max()))

ortho = np.asarray(Image.open(os.path.join(raw, 'ortho', 'omw_0p5m.jpg')).convert('RGB'))
meta = json.load(open(os.path.join(raw, 'ortho', 'omw_0p5m.jpg.json')))
gx, gy = grid(0.5)
lx, ly = geo.xy_to_l72(gx.ravel(), gy.ravel())
fx = np.clip(((lx - meta['x0']) / meta['m_per_px']).astype(np.int64), 0, ortho.shape[1] - 1)
fy = np.clip(((meta['y1'] - ly) / meta['m_per_px']).astype(np.int64), 0, ortho.shape[0] - 1)
o = ortho[fy, fx].reshape(gx.shape + (3,))
Image.fromarray(o).save(os.path.join(work, 'local_ortho_0p5.jpg'), quality=90)
json.dump(dict(x0=X0, x1=X1, y0=Y0, y1=Y1, res_h=1.0, res_ortho=0.5, origin_lat=geo.LAT0, origin_lon=geo.LON0,
               note='row 0 = north edge (y1); column 0 = west edge (x0)'),
          open(os.path.join(work, 'grid.json'), 'w'), indent=1)
print('ortho', o.shape)
