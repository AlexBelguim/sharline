"""Fetch a WMS orthophoto mosaic in EPSG:31370, tiled (max 2048 px), stitched into one image.

usage: python -I fetch_ortho.py <wms_url> <layer> <x0> <y0> <x1> <y1> <m_per_px> <out.jpg> <log.tsv>
Writes <out.jpg> plus <out>.json with the L72 bounds and pixel size.
"""
import datetime
import io
import json
import math
import sys

import requests
from PIL import Image

url, layer = sys.argv[1], sys.argv[2]
x0, y0, x1, y1, res = map(float, sys.argv[3:8])
out, log = sys.argv[8], sys.argv[9]
W, H = int(round((x1 - x0) / res)), int(round((y1 - y0) / res))
T = 2000
canvas = Image.new('RGB', (W, H))
headers = {'User-Agent': 'valetf-map-research/0.1 (game prototype; one-off reference download)'}
nbytes = 0
for ty in range(math.ceil(H / T)):
    for tx in range(math.ceil(W / T)):
        px0, py0 = tx * T, ty * T
        pw, ph = min(T, W - px0), min(T, H - py0)
        bx0, bx1 = x0 + px0 * res, x0 + (px0 + pw) * res
        by1, by0 = y1 - py0 * res, y1 - (py0 + ph) * res
        p = dict(service='WMS', version='1.3.0', request='GetMap', layers=layer, styles='', crs='EPSG:31370',
                 bbox=f'{bx0},{by0},{bx1},{by1}', width=pw, height=ph, format='image/jpeg')
        r = requests.get(url, params=p, headers=headers, timeout=300)
        r.raise_for_status()
        nbytes += len(r.content)
        canvas.paste(Image.open(io.BytesIO(r.content)).convert('RGB'), (px0, py0))
canvas.save(out, quality=90)
json.dump(dict(crs='EPSG:31370', x0=x0, y0=y0, x1=x1, y1=y1, m_per_px=res, width=W, height=H, layer=layer, url=url),
          open(out + '.json', 'w'))
with open(log, 'a', encoding='utf-8') as f:
    f.write(f"{datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')}\t{url}?layers={layer}&crs=EPSG:31370"
            f"&bbox={x0},{y0},{x1},{y1}&res={res} (tiled GetMap)\t{out}\t{nbytes}\t200\timage/jpeg\n")
print(W, H, nbytes, 'bytes')
