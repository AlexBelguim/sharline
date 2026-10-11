"""Build the frame lineup from the picked turnarounds: each frame's front three-quarter view, cut out of its
turnaround, scaled to its design height and stood on one floor line, in the same family order.

python make_lineup.py <base_dir> <out.jpg> [family|options|round4|scrap]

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
KEEP = [
    ("raw/PA_turn_s13", (0.0, 0.36), 1.70, 0.0, "A android: visor slit"),
    ("raw/PF1_turn_s11", (0.0, 0.36), 1.70, 0.0, "F1 screen face"),
]
H2C3 = [
    ("raw/PHs_turn_s11", (0.0, 0.36), 1.35, 0.0, "H2 hover: compact, ~1.35 m"),
    ("clean/PC_col_s11", (0.0, 0.25), 1.70, 0.0, "C3 work-frame: caged lamps"),
]
PRESETS = {
    # round 4 lineup (F2 and R before their redesign)
    "round4": KEEP + [
        ("raw/PF2_turn_s13", (0.0, 0.36), 1.70, 0.0, "F2 lantern: eye lights, fins"),
        ("raw/PR_turn_s11", (0.0, 0.36), 1.70, 0.0, "R rear-view: three optics, rear cam"),
    ] + H2C3,
    # the current family: round-5 F2 and R picks (set after reviewing round 5)
    "family": KEEP + [
        ("clean/F2av2_turn_s11", (0.0, 0.36), 1.70, 0.0, "F2a lantern: stocky, bar face"),
        ("clean/R6v2_turn_s11", (0.0, 0.36), 1.70, 0.0, "R6 rear-view: V-frame, hammerhead"),
    ] + H2C3,
    # every round-5 option next to the kept frames
    "options": KEEP + [
        ("clean/F2av2_turn_s11", (0.0, 0.36), 1.70, 0.0, "F2a stocky"),
        ("clean/F2bv2_turn_s11", (0.0, 0.36), 1.70, 0.0, "F2b slender"),
        ("clean/F2cv2_turn_s11", (0.0, 0.36), 1.70, 0.0, "F2c heavy shoulders"),
        ("clean/R5v2_turn_s11", (0.0, 0.36), 1.70, 0.0, "R5 periscope"),
        ("clean/R6v2_turn_s11", (0.0, 0.36), 1.70, 0.0, "R6 V-frame"),
        ("clean/R7v2_turn_s11", (0.0, 0.36), 1.70, 0.0, "R7 crouched sprinter"),
    ] + H2C3,
}
# the scrap robots (free runs) next to the current family, for scale. Broken ones stand lower (design heights).
PRESETS["scrap"] = PRESETS["family"] + [
    # hero shots (single figures): the scrap damage reads there; SC1's spring leg only shows in its heroes
    ("clean/SC1v4_hero_s11", (0.0, 1.0), 1.60, 0.0, "SC1 spring-leg"),
    ("clean/SC2v2_hero_s11", (0.0, 1.0), 1.72, 0.0, "SC2 claw"),
    ("clean/SC3v2_hero_s11", (0.0, 1.0), 1.50, 0.0, "SC3 sparky"),
    ("clean/SC4v2_hero_s11", (0.0, 1.0), 1.70, 0.0, "SC4 cyclops"),
    ("clean/SC5v2_hero_s11", (0.0, 1.0), 1.68, 0.0, "SC5 shield-side"),
]
FRAMES = PRESETS[sys.argv[3] if len(sys.argv) > 3 else "family"]
TITLE = {"scrap": "The scrap robots (free runs) beside the frame family, silhouettes below (frames from turnarounds, scrap "
                  "robots from hero shots; heights are design targets)"}.get(sys.argv[3] if len(sys.argv) > 3 else "family",
                                                     "The frame family in the painted style, silhouettes below "
                                                     "(assembled from each frame's turnaround; heights are design "
                                                     "targets)")
PX_PER_M = 360
FLOOR = 60 + int(1.75 * PX_PER_M)


def cutout(spec, xr):
    img = Image.open(os.path.join(base_dir, spec + ".png")).convert("RGB")
    W, H = img.size
    # xr[1] is only an upper bound: the crop ends at the first empty column gap after 20 % of the width (the space
    # between the front 3/4 view and the side view), so a wide figure is not cut off and its neighbour stays out.
    full = np.asarray(img).astype(np.float32)
    bg0 = np.median(full[: int(H * 0.04)].reshape(-1, 3), axis=0)[None, None]   # one colour, from the empty top band
    rows = slice(int(H * 0.1), int(H * 0.85))                    # skip the top vignette and the floor shadow
    strong = (np.sqrt(((full[rows] - bg0) ** 2).sum(2)) > 30).mean(0) > 0.01
    x1 = int(xr[1] * W)
    for x in (range(int(0.2 * W), int(0.5 * W)) if xr[1] < 1 else ()):   # a single-figure image keeps its width
        if not strong[x:x + 10].any():
            x1 = x + 5
            break
    img = img.crop((int(xr[0] * W), 0, x1, H))
    a = np.asarray(img).astype(np.float32)
    # background per row from the crop's left edge (the right edge can cut into the next view), compared in RGB
    # (bone and sand differ from the grey in hue more than in brightness)
    bg = np.median(a[:, :10], axis=1, keepdims=True)
    if xr[1] >= 1:   # a single figure: blend the left and right edges per row (gradient and shadow on one side)
        t = np.linspace(0, 1, a.shape[1])[None, :, None]
        bg = bg * (1 - t) + np.median(a[:, -10:], axis=1, keepdims=True) * t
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
    # silhouette: the cut-out mask minus the floor shadow, with small holes (light panels) filled. A shadow pixel
    # is the background darkened evenly (all three channels by the same factor, 0.5-0.97); only the bottom 20 %
    # of the figure is tested, so mid-grey panels higher up stay.
    ratio = a / np.maximum(bg, 1)
    m, spread = ratio.mean(2), ratio.max(2) - ratio.min(2)
    shadow = (m > 0.5) & (m < 0.97) & (spread < 0.06)
    y_top, y_bot = ys.min(), ys.max()
    shadow[: int(y_bot - 0.2 * (y_bot - y_top))] = False
    sil = ndimage.binary_opening(fig & ~shadow, iterations=2)
    lab, n = ndimage.label(sil)
    if n:
        sizes = ndimage.sum(sil, lab, range(1, n + 1))
        sil = np.isin(lab, [i + 1 for i, sz in enumerate(sizes) if sz > 0.05 * sizes.max()])
    holes, nh = ndimage.label(ndimage.binary_fill_holes(sil) & ~sil)
    hs = ndimage.sum(holes > 0, holes, range(1, nh + 1))
    sil |= np.isin(holes, [i + 1 for i, h in enumerate(hs) if h < 0.01 * sil.sum()])
    sil_img = Image.fromarray((ndimage.gaussian_filter(sil.astype(np.float32), 0.8) * 255).astype(np.uint8), "L")
    return Image.fromarray(rgba, "RGBA").crop(box), sil_img.crop(box)


figs = []
for spec, xr, h_m, lift_m, cap in FRAMES:
    im, sil = cutout(spec, xr)
    s = (h_m - lift_m) * PX_PER_M / im.height
    size = (max(1, int(im.width * s)), int(im.height * s))
    figs.append((im.resize(size, Image.LANCZOS), sil.resize(size, Image.LANCZOS), lift_m, cap))

pad = 40
W = pad + sum(f.width + pad for f, _, _, _ in figs)
SIL = 0.5
SIL_FLOOR = FLOOR + 70 + int(1.8 * PX_PER_M * SIL)
H = SIL_FLOOR + 30
S = Image.new("RGB", (W, H), (214, 214, 218))
d = ImageDraw.Draw(S)
d.rectangle((0, 0, W, 54), fill=(34, 38, 44))
d.text((16, 14), TITLE, fill=(245, 238, 220), font=ImageFont.truetype(FONT_B, 24))
for m in (0.5, 1.0, 1.5):                              # height guides
    y = FLOOR - int(m * PX_PER_M)
    d.line((0, y, W, y), fill=(196, 196, 202), width=1)
    d.text((4, y - 18), f"{m:.1f} m", fill=(150, 150, 160), font=ImageFont.truetype(FONT, 14))
d.line((0, FLOOR, W, FLOOR), fill=(120, 120, 128), width=2)
d.rectangle((0, FLOOR + 50, W, H), fill=(236, 236, 238))
d.line((0, SIL_FLOOR, W, SIL_FLOOR), fill=(150, 150, 158), width=1)
x = pad
f = ImageFont.truetype(FONT, 17)
for im, sil, lift, cap in figs:
    y = FLOOR - int(lift * PX_PER_M) - im.height
    S.paste(im, (x, y), im)
    tw = d.textlength(cap, font=f)
    d.text((x + (im.width - tw) / 2, FLOOR + 14), cap, fill=(40, 40, 48), font=f)
    sm = sil.resize((max(1, int(sil.width * SIL)), max(1, int(sil.height * SIL))), Image.LANCZOS)
    sx = x + (im.width - sm.width) // 2
    sy = SIL_FLOOR - int(lift * PX_PER_M * SIL) - sm.height
    S.paste((30, 32, 38), (sx, sy, sx + sm.width, sy + sm.height), sm)
    x += im.width + pad
for q in (90, 86, 82):
    S.save(out, "JPEG", quality=q, optimize=True, progressive=True)
    if os.path.getsize(out) < 1_000_000:
        break
print(out, S.size, os.path.getsize(out) // 1024, "KB")
