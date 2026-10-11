"""Rectilinear view from an equirectangular panorama.
usage: python -I pano_view.py <pano.jpg> <out.jpg> <pano_azimuth_deg> <view_heading_deg> <pitch_deg> <hfov_deg> [w h]
The panorama's centre column looks along pano_azimuth (Panoramax 'view:azimuth').
"""
import sys

import numpy as np
from PIL import Image

src, out = sys.argv[1:3]
az, head, pitch, hfov = map(float, sys.argv[3:7])
W, H = (int(sys.argv[7]), int(sys.argv[8])) if len(sys.argv) > 8 else (1200, 800)
pano = np.asarray(Image.open(src).convert('RGB'))
PH, PW = pano.shape[:2]
f = (W / 2) / np.tan(np.radians(hfov) / 2)
xs, ys = np.meshgrid(np.arange(W) - W / 2 + 0.5, np.arange(H) - H / 2 + 0.5)
# camera rays (x right, y down, z forward), pitch about x
d = np.stack([xs, ys, np.full_like(xs, f)], -1)
d /= np.linalg.norm(d, axis=-1, keepdims=True)
p = np.radians(pitch)
y2 = d[..., 1] * np.cos(p) - d[..., 2] * np.sin(p)
z2 = d[..., 1] * np.sin(p) + d[..., 2] * np.cos(p)
lon = np.arctan2(d[..., 0], z2) + np.radians(head - az)
lat = np.arcsin(np.clip(-y2, -1, 1))
u = ((lon / (2 * np.pi) + 0.5) % 1.0) * PW
v = (0.5 - lat / np.pi) * PH
img = pano[np.clip(v.astype(int), 0, PH - 1), np.clip(u.astype(int), 0, PW - 1)]
Image.fromarray(img).save(out, quality=90)
print('ok', out)
