"""Painted textures for the self-storage site (system Python: numpy + Pillow), in the plant's painted style.

    python paint_storage.py

Writes into game/assets/maps/extraction/textures/ (all original, painted here):
- storage_render.png (+ normal): beige painted blockwork, 2 m a repeat (blocks 400 x 200 mm, faint mortar courses,
  paint stains and flecks): the rows' piers and walls, the two-storey block, the office.
- storage_render_teal.png (+ normal): the same blockwork painted teal-green (the block's lower band), chipped to the
  beige under it here and there.
- storage_curtain.png (+ normal, 2048^2): four roll-up door curtains in a 2 x 2 atlas, each cell mapped once over a
  door (u across, v bottom to top): teal slats with a light top bevel and a dark groove, sun-faded tops, grime and
  rust at the bottom, scratches and dents. Cell 0 lightly worn, 1 faded and scratched, 2 rusty and dented, 3 a
  darker re-painted curtain with a bare patch.
- storage_teal_metal.png (+ normal): chipped teal paint on sheet steel, 1 m a repeat (fascias, hoods, lift doors).
- storage_mesh.png (RGBA): galvanised weld mesh, 50 mm squares, 0.5 m a repeat; alpha is the wire.
"""
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from paint_plant import OUT, fbm, normal_from, save, smooth, to_img


def blockwork(n, base, seed, chip=None):
    """Painted blockwork, n px for 2 m: (colour, height) arrays."""
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:n, 0:n]
    bh = n / 10                                      # 200 mm courses
    bw = n / 5                                       # 400 mm blocks
    course = (yy // bh).astype(int)
    off = (course % 2) * bw / 2
    mortar = (np.mod(yy, bh) < 3) | (np.mod(xx + off, bw) < 3)
    noise = fbm((n, n), (256, 64, 16, 4), (1.0, 0.5, 0.3, 0.12), seed + 1)
    blockvar = np.zeros((n, n))
    for c in range(10):
        for k in range(6):
            v = rng.normal(0, 0.025)
            m = (course == c) & (((xx + (c % 2) * bw / 2) // bw).astype(int) % 5 == k % 5)
            blockvar[m] += v
    col = np.array(base) * (0.93 + 0.06 * noise[..., None] + blockvar[..., None])
    col = col * (1 - 0.07 * mortar[..., None])
    stain = smooth(0.15, 0.65, fbm((n, n), (256, 96), (1.0, 0.5), seed + 2))
    col = col * (1 - 0.07 * stain[..., None]) + np.array([0.35, 0.3, 0.22]) * 0.04 * stain[..., None]
    fleck = fbm((n, n), (2, 1), (1.0, 0.5), seed + 3) > 0.72
    col = col * (1 - 0.08 * fleck[..., None])
    height = 0.6 + 0.05 * noise - 0.35 * mortar
    if chip is not None:                             # chips in the paint showing the colour under it
        c = smooth(1.25, 1.33, fbm((n, n), (48, 12, 4), (1.0, 0.6, 0.3), seed + 4))
        col = col * (1 - c[..., None]) + np.array(chip) * c[..., None]
        height = height - 0.08 * c
    return col, height


def render_textures():
    col, h = blockwork(1024, (0.74, 0.68, 0.57), 701)
    save(to_img(col), "storage_render")
    save(normal_from(h, 2.5), "storage_render_normal")
    col, h = blockwork(1024, (0.21, 0.43, 0.38), 711, chip=(0.66, 0.61, 0.51))
    save(to_img(col), "storage_render_teal")
    save(normal_from(h, 2.5), "storage_render_teal_normal")


def curtain_cell(n, seed, base, fade, rust, dents, patch=False):
    """One roll-up curtain (n x n; row 0 = the top of the door)."""
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:n, 0:n]
    v = 1.0 - yy / n                                 # 0 at the bottom of the door, 1 at the top
    slat = n / 25.0                                  # 25 slats over the 2.5 m curtain
    ph = np.mod(yy, slat) / slat
    # the slat profile: a light rounded top, a flat face, a dark groove at the bottom edge
    prof = np.where(ph < 0.2, 0.15 + 0.85 * ph / 0.2, np.where(ph < 0.82, 1.0 - 0.35 * (ph - 0.2), 0.2))
    shade = 0.7 + 0.34 * prof
    noise = fbm((n, n), (128, 32, 8), (1.0, 0.5, 0.25), seed + 1)
    col = np.array(base) * (shade[..., None] + 0.05 * noise[..., None])
    # sun-faded toward the top, grime toward the bottom
    col = col * (1 - fade * smooth(0.5, 1.0, v)[..., None]) + np.array([0.6, 0.66, 0.62]) * fade * smooth(0.5, 1.0, v)[..., None]
    grime = smooth(0.28, 0.0, v) * (0.6 + 0.4 * fbm((n, n), (64, 16), (1.0, 0.5), seed + 2))
    col = col * (1 - 0.35 * grime[..., None]) + np.array([0.18, 0.15, 0.1]) * 0.25 * grime[..., None]
    # the darker band where hands lift it
    hand = np.exp(-((v - 0.07) / 0.05) ** 2) * np.exp(-((xx / n - 0.5) / 0.25) ** 2)
    col = col * (1 - 0.18 * hand[..., None])
    # rust: blotches near the bottom and along the slat grooves
    if rust > 0:
        rn = fbm((n, n), (96, 24, 6), (1.0, 0.6, 0.3), seed + 3)
        rm = smooth(0.45, 0.75, rn + 0.6 * rust * smooth(0.18, 0.0, v)) * smooth(0.3, 0.0, v)
        rm = np.maximum(rm, (ph > 0.82) * smooth(0.6, 0.85, rn) * rust * 0.7)
        col = col * (1 - 0.8 * rm[..., None]) + np.array([0.42, 0.2, 0.09]) * 0.8 * rm[..., None]
    im = to_img(col)
    d = ImageDraw.Draw(im)
    for _ in range(int(14 + 10 * fade)):           # scratches
        x0, y0 = rng.uniform(0, n), rng.uniform(n * 0.3, n)
        a = rng.normal(0, 0.5)
        L = rng.uniform(20, 120)
        d.line([(x0, y0), (x0 + np.sin(a) * L, y0 - np.cos(a) * L * 0.4)], fill=(150, 160, 150), width=1)
    hmap = prof * 0.6 + 0.02 * noise
    dent = np.zeros((n, n))
    for _ in range(dents):                          # dents: a soft hollow, lit from the top
        cx, cy = rng.uniform(0.1, 0.9) * n, rng.uniform(0.35, 0.95) * n
        r = rng.uniform(25, 70)
        gd = np.exp(-(((xx - cx) / r) ** 2 + ((yy - cy) / (r * 0.7)) ** 2))
        dent += gd * np.clip((yy - cy) / r + 0.3, -1, 1)
        hmap = hmap - 0.3 * gd
    if patch:                                       # a bare, primer-grey patch where a sign was scraped off
        cx, cy = 0.62 * n, 0.32 * n
        d.rounded_rectangle([cx - 90, cy - 55, cx + 90, cy + 55], 14, fill=(122, 128, 124))
    a = np.asarray(im, float) / 255
    a = a * (1 + 0.18 * dent[..., None])
    # edges darker (the guides)
    edge = smooth(0.05, 0.0, np.minimum(xx / n, 1 - xx / n))
    a = a * (1 - 0.3 * edge[..., None])
    return a, hmap


def curtains():
    n = 1024
    cells = [curtain_cell(n, 801, (0.17, 0.47, 0.44), 0.15, 0.25, 1),
             curtain_cell(n, 811, (0.2, 0.5, 0.46), 0.45, 0.15, 2),
             curtain_cell(n, 821, (0.16, 0.44, 0.41), 0.2, 0.8, 4),
             curtain_cell(n, 831, (0.13, 0.38, 0.36), 0.1, 0.45, 1, patch=True)]
    col = np.zeros((2 * n, 2 * n, 3))
    hh = np.zeros((2 * n, 2 * n))
    for k, (c, h) in enumerate(cells):
        r, cc = divmod(k, 2)
        col[r * n:(r + 1) * n, cc * n:(cc + 1) * n] = c
        hh[r * n:(r + 1) * n, cc * n:(cc + 1) * n] = h
    save(to_img(col), "storage_curtain")
    save(normal_from(hh, 3.0, 0.8), "storage_curtain_normal")


def teal_metal():
    n = 512
    noise = fbm((n, n), (128, 32, 8), (1.0, 0.5, 0.25), 901)
    col = np.array([0.15, 0.43, 0.40]) * (0.92 + 0.07 * noise[..., None])
    chips = smooth(1.25, 1.33, fbm((n, n), (32, 8, 3), (1.0, 0.6, 0.3), 902))
    rust = smooth(1.25, 1.35, fbm((n, n), (64, 16, 4), (1.0, 0.5, 0.3), 903))
    col = col * (1 - chips[..., None]) + np.array([0.52, 0.53, 0.52]) * chips[..., None]
    col = col * (1 - 0.7 * rust[..., None]) + np.array([0.4, 0.2, 0.1]) * 0.7 * rust[..., None]
    save(to_img(col), "storage_teal_metal")
    save(normal_from(0.6 - 0.2 * chips - 0.1 * rust + 0.02 * noise, 2.0), "storage_teal_metal_normal")


def mesh():
    n = 512                                          # 0.5 m: 10 squares of 50 mm
    yy, xx = np.mgrid[0:n, 0:n]
    w = 4
    wire = (np.mod(xx, n / 10) < w) | (np.mod(yy, n / 10) < w)
    noise = fbm((n, n), (64, 16), (1.0, 0.5), 911)
    col = np.array([0.62, 0.63, 0.64]) * (0.9 + 0.08 * noise[..., None])
    a = np.dstack([col, wire.astype(float)])
    Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8), "RGBA").save(os.path.join(OUT, "storage_mesh.png"),
                                                                            optimize=True)
    print("storage_mesh")


def main():
    os.makedirs(OUT, exist_ok=True)
    render_textures()
    curtains()
    teal_metal()
    mesh()


if __name__ == "__main__":
    main()
