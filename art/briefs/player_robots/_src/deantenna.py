"""Paint thin antennas out of the space above robot heads (the halo sits there; the user wants it clear).

python deantenna.py <in.png> <out.png>       (or import and call deantenna(src, dst))

Some seeds draw a small antenna on top of a head even when the prompt forbids it. On the plain grey background this
takes the top profile of the figures (for each column, the first row that differs from the background) and fills
narrow spikes in it with a 1-D closing. A spike narrower than a head that also rises above the highest wide shape
nearby (the head) and is a solid line is an antenna. Its columns are repainted from its top down to that head top,
with the background interpolated per row from just left and right of the spike. A stub where an antenna meets the head stays."""
import sys

import numpy as np
from PIL import Image
from scipy import ndimage

DEV = 22        # |L - row background| above this = figure
SPIKE_W = 30    # spikes narrower than this (px at 1024 px image height) are antennas, not heads
MIN_H = 6       # ignore spikes lower than this (px)


def deantenna(src, dst):
    img = np.asarray(Image.open(src).convert("RGB")).astype(np.float32)
    H, W, _ = img.shape
    L = img.mean(2)
    top = int(H * 0.40)
    bg = np.median(L[:top], axis=1, keepdims=True)
    mask = ndimage.binary_opening(np.abs(L[:top] - bg) > DEV, iterations=1)
    has = mask.any(0)
    t = np.where(has, mask.argmax(0), top).astype(int)
    w = max(5, int(SPIKE_W * H / 1024))
    t_c = ndimage.minimum_filter1d(ndimage.maximum_filter1d(t, w), w)
    # The top of the highest wide shape within +-60 px (the head): only what rises above it is an antenna.
    roof = ndimage.minimum_filter1d(t_c, int(121 * H / 1024))
    spike = ((t_c - t) > MIN_H) & ((roof - t) > MIN_H)
    out = img.copy()
    lab, n = ndimage.label(ndimage.binary_closing(spike, iterations=2))
    found = 0
    for i in range(1, n + 1):
        xs = np.where(lab == i)[0]
        # a solid thin line: the mask is mostly set between the spike's top and the roof
        fill = np.mean([mask[t[x]:roof[x], x].mean() if roof[x] > t[x] else 0 for x in xs])
        if fill < 0.5 or (roof[xs] - t[xs]).max() < 2 * MIN_H:
            continue
        found += 1
        xa, xb = max(1, xs[0] - 4), min(W - 8, xs[-1] + 5)
        y0 = max(0, t[xs].min() - 4)
        y1 = roof[xs].max()
        for y in range(y0, y1):
            cols = np.arange(xa, xb)
            ok = y < roof[cols] - 1                    # only the space above the head
            if not ok.any():
                continue
            left = np.median(img[y, max(0, xa - 7):xa], axis=0)
            right = np.median(img[y, xb:xb + 7], axis=0)
            f = ((cols - xa) / max(1, xb - xa))[:, None]
            fill = left * (1 - f) + right * f
            out[y, cols[ok]] = fill[ok]
        print(f"  antenna x{xs[0]}-{xs[-1]}: cleared y{y0}-{y1}")
    Image.fromarray(out.clip(0, 255).astype(np.uint8)).save(dst)
    return found


if __name__ == "__main__":
    print(sys.argv[1], "->", sys.argv[2], deantenna(sys.argv[1], sys.argv[2]), "antennas")
