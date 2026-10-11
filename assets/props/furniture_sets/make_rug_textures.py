"""Paint the three rug patterns (original flat-colour designs, the v2 painted look: no photographic grain).

  python assets/props/furniture_sets/make_rug_textures.py

Writes textures/rug_sage.png, rug_oak.png, rug_slate.png (512 x 768, sRGB, U across the rug width, V along its
length; a soft woven wash keeps the flat colours from looking printed) and tiles_white.png (the bathroom wet-wall
tiles, 0.6 m per repeat).
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
OUT = HERE / "textures"
W, H = 512, 768


def hexrgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def finish(img, seed):
    rng = np.random.default_rng(seed)
    a = np.asarray(img).astype(np.float32)
    # a woven wash: soft low-frequency patches and fine row striping, about +-4 %
    low = rng.normal(0, 1, (H // 32 + 2, W // 32 + 2)).astype(np.float32)
    low = np.asarray(Image.fromarray(low).resize((W, H), Image.BICUBIC))
    rows = np.sin(np.arange(H)[:, None] * 2 * np.pi / 3.0) * .5 + .5
    shade = 1 + .025 * low + .018 * (rows - .5)
    a = np.clip(a * shade[..., None], 0, 255)
    return Image.fromarray(a.astype(np.uint8)).filter(ImageFilter.GaussianBlur(.6))


def rug_sage():
    img = Image.new("RGB", (W, H), hexrgb("d9d1bd"))
    d = ImageDraw.Draw(img)
    sage, clay, cream = hexrgb("7f9277"), hexrgb("b05a36"), hexrgb("e8e1cf")
    d.rectangle([0, 0, W - 1, H - 1], outline=sage, width=34)
    d.rectangle([46, 46, W - 47, H - 47], outline=clay, width=6)
    d.rectangle([60, 60, W - 61, H - 61], outline=sage, width=3)
    # three stacked diamonds down the middle, a row of small clay dashes either side
    cx = W // 2
    for k, cy in enumerate((H * .30, H * .5, H * .70)):
        r = 70 if k == 1 else 54
        d.polygon([(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)], fill=sage)
        d.polygon([(cx, cy - r * .45), (cx + r * .45, cy), (cx, cy + r * .45), (cx - r * .45, cy)], fill=cream)
    for y in range(110, H - 100, 44):
        for x in (110, W - 110):
            d.rectangle([x - 14, y - 4, x + 14, y + 4], fill=clay)
    return finish(img, 11)


def rug_oak():
    img = Image.new("RGB", (W, H), hexrgb("a4512f"))
    d = ImageDraw.Draw(img)
    cream, oat, dark = hexrgb("e6d9bd"), hexrgb("c9b28c"), hexrgb("6e2f1b")
    d.rectangle([0, 0, W - 1, H - 1], outline=cream, width=44)
    # a kilim zigzag band inside the border
    for x0, x1, y0, y1 in ((44, W - 44, 44, 70), (44, W - 44, H - 70, H - 44)):
        for x in range(x0, x1, 26):
            d.polygon([(x, y1), (x + 13, y0), (x + 26, y1)], fill=dark)
    for y0, y1, x0, x1 in ((70, H - 70, 44, 70), (70, H - 70, W - 70, W - 44)):
        for y in range(y0, y1, 26):
            d.polygon([(x1, y), (x0, y + 13), (x1, y + 26)], fill=dark)
    # a lattice of oatmeal diamonds over the clay field
    for j, cy in enumerate(range(130, H - 100, 92)):
        for i, cx in enumerate(range(130, W - 100, 84)):
            r = 30
            d.polygon([(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)], outline=oat, width=5)
            if (i + j) % 2 == 0:
                d.polygon([(cx, cy - 9), (cx + 9, cy), (cx, cy + 9), (cx - 9, cy)], fill=cream)
    return finish(img, 22)


def rug_slate():
    img = Image.new("RGB", (W, H), hexrgb("2e3236"))
    d = ImageDraw.Draw(img)
    grey, light, rust = hexrgb("5a6066"), hexrgb("8d9296"), hexrgb("8a3a1e")
    # offset stripes across the rug, a thin rust line, a plain frame
    d.rectangle([0, 0, W - 1, H - 1], outline=hexrgb("24272a"), width=18)
    y = 120
    for k, (h, c) in enumerate(((60, grey), (14, light), (90, grey), (8, rust), (36, light), (70, grey))):
        d.rectangle([18 if k % 2 else 140, y, W - 19 if k % 2 == 0 else W - 160, y + h], fill=c)
        y += h + 42
    return finish(img, 33)


def tiles_white():
    """Wet-wall tiles: 150 x 75 mm half-bond, cream glaze with soft grime in the grout. 512 px = 0.6 m."""
    img = Image.new("RGB", (512, 512), hexrgb("e4e0d6"))
    d = ImageDraw.Draw(img)
    grout = hexrgb("a9a397")
    th, tw = 512 // 8, 512 // 4            # 75 mm rows, 150 mm tiles
    for r in range(8):
        y = r * th
        d.line([(0, y), (511, y)], fill=grout, width=4)
        off = (tw // 2) if r % 2 else 0
        for c in range(5):
            x = (c * tw + off) % 512
            d.line([(x, y), (x, y + th)], fill=grout, width=4)
    rng = np.random.default_rng(5)
    a = np.asarray(img).astype(np.float32)
    low = rng.normal(0, 1, (10, 10)).astype(np.float32)
    low = np.asarray(Image.fromarray(low).resize((512, 512), Image.BICUBIC))
    a = np.clip(a * (1 + .03 * low)[..., None], 0, 255)
    return Image.fromarray(a.astype(np.uint8)).filter(ImageFilter.GaussianBlur(.5))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, fn in (("rug_sage", rug_sage), ("rug_oak", rug_oak), ("rug_slate", rug_slate), ("tiles_white", tiles_white)):
        p = OUT / (name + ".png")
        fn().save(p)
        print("RUG", p)


if __name__ == "__main__":
    main()
