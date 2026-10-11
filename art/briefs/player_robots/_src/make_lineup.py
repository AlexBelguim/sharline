"""Build the frame lineup from the picked turnarounds: each frame's front three-quarter view, cut out of its
turnaround, scaled to its design height and stood on one floor line, in the same family order.

python make_lineup.py <base_dir> <out.jpg>

Generated "lineup" prompts drew cartoon heads and dropped gimmicks, so this lineup is assembled from the frames'
own turnarounds instead. Heights are design targets (legged frames 1.70 m to the top of the head, the hover frame
1.35 m), so the relative scale is approximate."""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage

base_dir, out = sys.argv[1:3]
FONT = "C:/Windows/Fonts/arial.ttf"
FONT_B = "C:/Windows/Fonts/arialbd.ttf"

# (image, x-range of the front 3/4 figure as fractions, design height m, floor offset m, caption)
# floor offset: how far the figure's lowest kept point sits above the floor (0: feet or floor shadow).
FRAMES = [
    ("raw/PA_turn_s13", (0.0, 0.36), 1.70, 0.0, "A android: visor slit"),
    ("raw/PF1_turn_s11", (0.0, 0.36), 1.70, 0.0, "F1 screen face"),
    ("raw/PF2_turn_s13", (0.0, 0.36), 1.70, 0.0, "F2 lantern: eye lights, fins"),
    ("raw/PR_turn_s11", (0.0, 0.36), 1.70, 0.0, "R rear-view: three optics, rear cam"),
    ("raw/PHs_turn_s11", (0.0, 0.36), 1.35, 0.0, "H2 hover: compact, ~1.35 m"),
    ("clean/PC_col_s11", (0.0, 0.25), 1.70, 0.0, "C3 work-frame: caged lamps"),
]
PX_PER_M = 360
FLOOR = 60 + int(1.75 * PX_PER_M)


def cutout(spec, xr):
    img = Image.open(os.path.join(base_dir, spec + ".png")).convert("RGB")
    W, H = img.size
    img = img.crop((int(xr[0] * W), 0, int(xr[1] * W), H))
    a = np.asarray(img).astype(np.float32)
    # background per row from the crop's left edge (the right edge can cut into the next view), compared in RGB
    # (bone and sand differ from the grey in hue more than in brightness)
    bg = np.median(a[:, :10], axis=1, keepdims=True)
    dev = np.sqrt(((a - bg) ** 2).sum(2))
    fig = ndimage.binary_opening(dev > 13, iterations=1)
    fig = ndimage.binary_closing(fig, iterations=3)
    holes, nh = ndimage.label(ndimage.binary_fill_holes(fig) & ~fig)   # fill only small holes, not the gaps
    hs = ndimage.sum(holes > 0, holes, range(1, nh + 1))                # between an arm and the body
    fig |= np.isin(holes, [i + 1 for i, h in enumerate(hs) if h < 300])
    lab, n = ndimage.label(fig)
    sizes = ndimage.sum(fig, lab, range(1, n + 1))
    keep = [i + 1 for i, sz in enumerate(sizes) if sz > 0.02 * sizes.max()]   # body, plume, floor shadow
    fig = np.isin(lab, keep)
    ys, xs = np.where(fig)
    box = (xs.min(), ys.min(), xs.max() + 1, ys.max() + 1)
    alpha = ndimage.gaussian_filter(fig.astype(np.float32), 1.2)
    rgba = np.dstack([a, alpha * 255]).astype(np.uint8)
    return Image.fromarray(rgba, "RGBA").crop(box)


figs = []
for spec, xr, h_m, lift_m, cap in FRAMES:
    im = cutout(spec, xr)
    s = (h_m - lift_m) * PX_PER_M / im.height
    figs.append((im.resize((max(1, int(im.width * s)), int(im.height * s)), Image.LANCZOS), lift_m, cap))

pad = 40
W = pad + sum(f.width + pad for f, _, _ in figs)
H = FLOOR + 90
S = Image.new("RGB", (W, H), (214, 214, 218))
d = ImageDraw.Draw(S)
d.rectangle((0, 0, W, 54), fill=(34, 38, 44))
d.text((16, 14), "The frame family in the painted style (assembled from each frame's turnaround; heights are design "
       "targets)", fill=(245, 238, 220), font=ImageFont.truetype(FONT_B, 24))
for m in (0.5, 1.0, 1.5):                              # height guides
    y = FLOOR - int(m * PX_PER_M)
    d.line((0, y, W, y), fill=(196, 196, 202), width=1)
    d.text((4, y - 18), f"{m:.1f} m", fill=(150, 150, 160), font=ImageFont.truetype(FONT, 14))
d.line((0, FLOOR, W, FLOOR), fill=(120, 120, 128), width=2)
x = pad
for im, lift, cap in figs:
    y = FLOOR - int(lift * PX_PER_M) - im.height
    S.paste(im, (x, y), im)
    f = ImageFont.truetype(FONT, 17)
    tw = d.textlength(cap, font=f)
    d.text((x + (im.width - tw) / 2, FLOOR + 14), cap, fill=(40, 40, 48), font=f)
    x += im.width + pad
for q in (90, 86, 82):
    S.save(out, "JPEG", quality=q, optimize=True, progressive=True)
    if os.path.getsize(out) < 1_000_000:
        break
print(out, S.size, os.path.getsize(out) // 1024, "KB")
