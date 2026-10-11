"""Painted textures for the extraction fill (fill.py): the market garden's torn polytunnel film.

    python paint_fill.py

Writes game/assets/maps/extraction/textures/polytunnel_film.png (1024 x 1024 RGBA, 4 m a repeat): milky, weathered
polythene (straight alpha about 0.5, so the tunnel's hoops and crops show through and its shape reads), green-grey
algae along the bottom of each 4 m width (the film's foot is the texture's bottom), a few long tears and torn-out
holes (alpha 0) with frayed, curled edges, a patch of tape. Original, procedural (numpy and PIL); deterministic.
"""
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "..", "..", "..", "game", "assets", "maps", "extraction", "textures"))


def noise(rng, n, scale, octaves=4):
    out = np.zeros((n, n))
    amp = 1.0
    for o in range(octaves):
        k = max(2, int(n / scale * 2 ** o))
        small = rng.random((k, k))
        im = Image.fromarray((small * 255).astype(np.uint8)).resize((n, n), Image.BICUBIC)
        out += np.asarray(im, float) / 255.0 * amp
        amp *= 0.5
    return out / out.max()


def polytunnel_film(n=1024, seed=17):
    rng = np.random.default_rng(seed)
    base = np.array([0.88, 0.91, 0.88])
    nz = noise(rng, n, 160)
    v = np.linspace(1.0, 0.0, n)[:, None]                      # 1 at the top row (the ridge), 0 at the foot
    rgb = base[None, None, :] * (0.9 + 0.12 * nz[..., None])
    # algae and soil splash along the foot, streaks of dirt run down from the ridge
    foot = np.clip(1.0 - v / 0.28, 0.0, 1.0) ** 1.6 * (0.6 + 0.4 * nz)
    rgb = rgb * (1 - foot[..., None] * 0.55) + np.array([0.36, 0.42, 0.30])[None, None, :] * foot[..., None] * 0.55
    streak = noise(rng, n, 60)[0:1, :].repeat(n, 0) * (1 - v) ** 0.5
    rgb *= 1.0 - 0.12 * np.clip(streak - 0.55, 0, 1)[..., None] * 2.0
    alpha = 0.46 + 0.1 * nz + 0.3 * foot
    # tears: long splits, torn-out holes with frayed edges
    mask = Image.new("L", (n, n), 0)
    d = ImageDraw.Draw(mask)
    for _ in range(4):                                          # holes
        cx, cy = rng.uniform(0.1, 0.9) * n, rng.uniform(0.15, 0.85) * n
        r = rng.uniform(0.05, 0.13) * n
        pts = []
        stretch = rng.uniform(1.0, 1.8)                         # torn along the film more than across
        wob = rng.uniform(0, 6.28, 4)
        for k in range(40):
            a = 2 * np.pi * k / 40
            rr = r * (1.0 + 0.18 * np.sin(3 * a + wob[0]) + 0.12 * np.sin(5 * a + wob[1])) * rng.uniform(0.9, 1.08)
            pts.append((cx + np.cos(a) * rr * stretch, cy + np.sin(a) * rr))
        d.polygon(pts, fill=255)
    for _ in range(5):                                          # splits, mostly along the film
        x, y = rng.uniform(0, n), rng.uniform(0.1 * n, 0.9 * n)
        pts = [(x, y)]
        ang = rng.uniform(-0.6, 0.6) + (np.pi / 2 if rng.random() < 0.3 else 0.0)
        for _ in range(int(rng.integers(6, 14))):
            ang += rng.normal(0, 0.25)
            x, y = x + np.cos(ang) * n * 0.03, y + np.sin(ang) * n * 0.03
            pts.append((x, y))
        d.line(pts, fill=255, width=int(rng.integers(4, 12)))
    m = np.asarray(mask.filter(ImageFilter.GaussianBlur(1.2)), float) / 255.0
    rim = np.asarray(mask.filter(ImageFilter.MaxFilter(9)), float) / 255.0 - m
    alpha = alpha * (1 - m) + np.clip(rim, 0, 1) * 0.25            # the curled, doubled edge is a little denser
    rgb = rgb * (1 - np.clip(rim, 0, 1)[..., None] * 0.12)
    # a strip of silver repair tape
    ty = int(rng.uniform(0.35, 0.6) * n)
    tx0, tx1 = int(0.62 * n), int(0.8 * n)
    rgb[ty:ty + 14, tx0:tx1] = [0.7, 0.71, 0.72]
    alpha[ty:ty + 14, tx0:tx1] = 0.95
    out = np.dstack([np.clip(rgb, 0, 1), np.clip(alpha, 0, 1)])
    Image.fromarray((out * 255).astype(np.uint8), "RGBA").save(os.path.join(OUT, "polytunnel_film.png"), optimize=True)
    print("polytunnel_film.png")


if __name__ == "__main__":
    polytunnel_film()
