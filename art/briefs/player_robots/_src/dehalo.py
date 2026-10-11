"""Paint the halo ring out of round-1 concept images (the user wants no halo in concept art; the game adds it).

python dehalo.py <in.png> <out.png> [--debug dbg.png]

The round-1 prompts drew a thin glowing white ring floating over each head on a plain grey background. This finds
each ring (a wide, flat, near-white blob in the top tenth of the image), then repaints its box plus a glow margin
with the background, interpolated per row from just left and right of the box. The box stops four pixels above the
head under it, and pixels darker than the background (an antenna crossing the ring) are kept."""
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

CORE = 236      # ring core brightness (background is ~200-215)
MARGIN = 18     # glow margin around the core, px
FIG = 14        # |L - background| above this (outside the glow) = the figure


def dehalo(src, dst, debug=None):
    img = np.asarray(Image.open(src).convert("RGB")).astype(np.float32)
    H, W, _ = img.shape
    L = img.mean(2)
    top = int(H * 0.12)
    lab, n = ndimage.label(L[:top] > CORE)
    cands = []
    for i, sl in enumerate(ndimage.find_objects(lab), 1):
        ys, xs = sl
        h, w = ys.stop - ys.start, xs.stop - xs.start
        if w < 40 or w < 2.2 * h or (lab[sl] == i).sum() < 60:
            continue
        cands.append((xs.start, ys.start, xs.stop, ys.stop))
    # Only the topmost blob over each figure is a ring; bright blobs under it are the head's own highlights.
    boxes = []
    for b in sorted(cands, key=lambda b: b[1]):
        if not any(min(b[2], k[2]) - max(b[0], k[0]) > 0.3 * (b[2] - b[0]) for k in boxes):
            boxes.append(b)
    out = img.copy()
    core = ndimage.binary_dilation(L > CORE, iterations=3)
    for x0, y0, x1, y1 in boxes:
        X0, X1 = max(2, x0 - MARGIN), min(W - 10, x1 + MARGIN)
        Y0 = max(0, y0 - MARGIN)

        def bg_row(y):
            left = np.median(img[y, max(0, X0 - 8):X0 - 1], axis=0)
            right = np.median(img[y, X1 + 1:X1 + 8], axis=0)
            t = np.linspace(0, 1, X1 - X0)[:, None]
            return left * (1 - t) + right * t

        # the head below: the first row under the ring core with figure pixels in the ring's x range
        head = H
        for y in range(y1, min(H, y1 + 4 * MARGIN)):
            bg = bg_row(y).mean(1)
            fig = (np.abs(L[y, X0:X1] - bg) > FIG) & ~core[y, X0:X1]
            if fig[(x0 - X0):(x1 - X0)].sum() >= 10:      # >= 10 px wide: a head, not a thin antenna
                head = y
                break
        Y1 = min(y1 + MARGIN, head - 4)
        for y in range(Y0, Y1):
            bg = bg_row(y)
            keep = L[y, X0:X1] < bg.mean(1) - 10        # darker than the background: an antenna, keep it
            row = out[y, X0:X1]
            row[~keep] = bg[~keep]
        # A ring that touches the head: below the cut, repaint only the ring's grey-white core and glow pixels
        # (low saturation, brighter than the background); the head's painted plates are more saturated.
        sat = img.max(2) - img.min(2)
        for y in range(max(Y0, Y1), min(H, y1 + MARGIN // 2)):
            bg = bg_row(y)
            ring = (L[y, X0:X1] > bg.mean(1) + 4) & (sat[y, X0:X1] < 16)
            row = out[y, X0:X1]
            row[ring] = bg[ring]
        print(f"  ring x{x0}-{x1} y{y0}-{y1}, repainted y{Y0}-{Y1}" + ("" if head == H else f", head at y{head}"))
    Image.fromarray(out.clip(0, 255).astype(np.uint8)).save(dst)
    if debug:
        d = Image.fromarray(img.astype(np.uint8))
        dr = ImageDraw.Draw(d)
        for b in boxes:
            dr.rectangle(b, outline=(255, 0, 0), width=2)
        d.save(debug)
    return len(boxes)


if __name__ == "__main__":
    a = sys.argv[1:]
    dbg = a[a.index("--debug") + 1] if "--debug" in a else None
    print(a[0], "->", a[1], dehalo(a[0], a[1], dbg), "rings")
