"""Game textures for the extraction map (system Python: numpy + Pillow).

    python make_textures.py [--only tree|terrain|grid]

Writes into game/assets/maps/extraction/textures/:
- tree_atlas.png (2048^2, RGBA): the tree kit's single material.
    top-left quadrant  = the trees' own leaf cards (tree_leaves.png from paint_leaves.py, 4 x 4 cells, one set per
                         species), for LOD1;
    top-right quadrant = pine needle clusters (4 x 4 cells, drawn here);
    bottom half        = 8 vertical bark strips (256 px each): oak, poplar, birch, pine, apple, shrub, canopy core
                         (opaque dark leaves for the inner volume), beech. Alpha 1 everywhere outside leaf cards.
- greybox_grid.png: a 1 m proto grid (4 m major lines) multiplied over greybox colours, so scale reads in playtests.
- road_markings.png: white paint with soft wear, for lane lines.
- terrain textures (<name>.png + <name>_normal.png) from the Krea2 raws in ../textures/_src/raw/ (gen_textures.sh)
  and from the Showhome v2 library (dirt, yard): meadow, wheat_rows, maize_rows, ploughed, forest_floor, riprap,
  dirt, yard. Colour is kept but pulled toward neutral where the terrain tints carry the hue (meadow, dirt, yard).
"""
import argparse
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
OUT = os.path.join(ROOT, "game", "assets", "maps", "extraction", "textures")
RAW = os.path.join(HERE, "..", "textures", "_src", "raw")
V2 = os.path.join(ROOT, "assets", "maps", "showhome", "textures", "v2")
LEAVES = os.path.join(ROOT, "game", "assets", "maps", "extraction", "textures", "tree_leaves.png")
rng = np.random.default_rng(31)


def fbm(shape, scales, amps, seed):
    """Tileable value noise: sum of upsampled random grids (wrap-around)."""
    r = np.random.default_rng(seed)
    h, w = shape
    out = np.zeros(shape)
    for s, a in zip(scales, amps):
        g = r.random((max(1, h // s), max(1, w // s)))
        img = Image.fromarray((g * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)
        # make it wrap: blend with a rolled copy
        arr = np.asarray(img, float) / 255.0
        arr = 0.5 * (arr + np.roll(np.roll(arr, h // 2, 0), w // 2, 1))
        out += (arr - 0.5) * a
    return out


def bark(kind, w=256, h=1024, seed=0):
    y = np.linspace(0, 1, h)[:, None]
    x = np.linspace(0, 1, w)[None, :]
    n = fbm((h, w), (64, 16, 4), (1.0, 0.6, 0.25), seed)
    if kind == "birch":
        base = np.array([0.86, 0.84, 0.78])
        img = np.ones((h, w, 3)) * base
        img *= (0.92 + 0.12 * n[..., None])
        # dark lenticel dashes, horizontal
        im = Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8))
        d = ImageDraw.Draw(im)
        r = np.random.default_rng(seed + 5)
        for _ in range(140):
            cx, cy = r.integers(0, w), r.integers(0, h)
            L = r.integers(10, 60)
            t = r.integers(2, 6)
            col = tuple(int(c) for c in (np.array([0.18, 0.17, 0.16]) * 255))
            d.rectangle([cx - L // 2, cy, cx + L // 2, cy + t], fill=col)
            d.rectangle([cx - L // 2 + w, cy, cx + L // 2 + w, cy + t], fill=col)
            d.rectangle([cx - L // 2 - w, cy, cx + L // 2 - w, cy + t], fill=col)
        im = im.filter(ImageFilter.GaussianBlur(0.8))
        return np.asarray(im, float) / 255.0
    if kind == "beech":            # smooth grey bark, faint horizontal marks and darker mottling
        base = np.array([0.50, 0.50, 0.47])
        mott = fbm((h, w), (48, 12), (1.0, 0.5), seed + 3)
        bands = 0.5 + 0.5 * np.sin(y * 140 + 2.0 * n)
        shade = 1.0 + 0.16 * mott - 0.06 * (bands > 0.93)
        return np.clip(base[None, None, :] * shade[..., None], 0, 1)
    cols = dict(oak=(0.30, 0.25, 0.20), poplar=(0.42, 0.40, 0.34), pine=(0.42, 0.26, 0.17),
                apple=(0.33, 0.27, 0.21), shrub=(0.30, 0.26, 0.21))
    base = np.array(cols[kind])
    # vertical furrows: stretched noise
    fur = fbm((h // 8, w), (8, 3), (1.0, 0.5), seed + 1)
    fur = np.asarray(Image.fromarray(((fur + 1) * 127).clip(0, 255).astype(np.uint8)).resize((w, h), Image.BICUBIC),
                     float) / 127.0 - 1.0
    ridges = 0.5 + 0.5 * np.sin((x * (10 if kind != "pine" else 6) + 0.15 * fur) * 2 * np.pi)
    k = dict(oak=0.45, poplar=0.25, pine=0.35, apple=0.3, shrub=0.25)[kind]
    shade = 1.0 - k * ridges + 0.18 * n
    if kind == "pine":
        shade *= 0.9 + 0.2 * (np.sin(y * 70 + n * 3) > 0.6)          # plates
    return np.clip(base[None, None, :] * shade[..., None], 0, 1)


def needles(cell=256, seed=0):
    """A pine needle cluster on transparent ground: radiating dark green strokes."""
    im = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    r = np.random.default_rng(seed)
    c = cell / 2
    for _ in range(26):
        # a twig with needles along it
        ang = r.uniform(0, 2 * np.pi)
        L = r.uniform(0.25, 0.46) * cell
        x0, y0 = c + r.normal(0, 8), c + r.normal(0, 8)
        x1, y1 = x0 + np.cos(ang) * L, y0 + np.sin(ang) * L
        for t in np.linspace(0.1, 1.0, 14):
            px, py = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            for side in (-1, 1):
                a2 = ang + side * r.uniform(0.6, 1.0)
                nl = r.uniform(10, 22) * (1.1 - 0.4 * t)
                g = r.uniform(0.75, 1.15)
                col = (int(40 * g), int(78 * g), int(44 * g), 255)
                d.line([(px, py), (px + np.cos(a2) * nl, py + np.sin(a2) * nl)], fill=col, width=3)
        d.line([(x0, y0), (x1, y1)], fill=(70, 50, 34, 255), width=3)
    return im.filter(ImageFilter.GaussianBlur(0.6))


def tree_atlas():
    A = Image.new("RGBA", (2048, 2048), (0, 0, 0, 0))
    hedge = Image.open(LEAVES).convert("RGBA").resize((1024, 1024), Image.LANCZOS)
    A.paste(hedge, (0, 0))
    for k in range(16):
        A.paste(needles(256, seed=100 + k), (1024 + (k % 4) * 256, (k // 4) * 256))
    kinds = ["oak", "poplar", "birch", "pine", "apple", "shrub"]
    for i, kind in enumerate(kinds):
        img = bark(kind, 256, 1024, seed=10 + i)
        strip = Image.fromarray((img * 255).astype(np.uint8)).convert("RGBA")
        A.paste(strip, (i * 256, 1024))
    # canopy core: the leaf cards' dense centres, darkened, tiled into an opaque leafy strip
    h = np.asarray(hedge, float) / 255.0
    core = np.zeros((1024, 256, 3))
    for k in range(4):
        cell = h[k * 256 + 64:k * 256 + 192, 64:192, :3]                 # 128 x 128 opaque centre of a card
        tile = np.asarray(Image.fromarray((cell * 255).astype(np.uint8)).resize((256, 256)), float) / 255.0
        core[k * 256:(k + 1) * 256] = tile * 0.62
    A.paste(Image.fromarray((core * 255).astype(np.uint8)).convert("RGBA"), (6 * 256, 1024))
    img = bark("beech", 256, 1024, seed=17)
    A.paste(Image.fromarray((img * 255).astype(np.uint8)).convert("RGBA"), (7 * 256, 1024))
    os.makedirs(OUT, exist_ok=True)
    A.save(os.path.join(OUT, "tree_atlas.png"), optimize=True)
    print("tree_atlas.png")


def grid():
    n = 256                                                   # one 4 m tile: major line every tile, minor every 1 m
    img = np.ones((n, n)) * 0.94
    for k in range(4):
        p = k * n // 4
        w = 3 if k == 0 else 1
        img[:, p:p + w] = 0.78 if k == 0 else 0.86
        img[p:p + w, :] = 0.78 if k == 0 else 0.86
    img += fbm((n, n), (32, 8), (0.05, 0.03), 3)
    im = Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8)).convert("RGB")
    im.save(os.path.join(OUT, "greybox_grid.png"))
    m = 0.9 + 0.1 * fbm((256, 256), (32, 8, 2), (0.6, 0.4, 0.3), 9)
    wear = fbm((256, 256), (16, 4), (1.0, 0.6), 11) > 0.18
    paint = np.where(wear[..., None], np.array([0.55, 0.55, 0.53]), np.array([0.93, 0.92, 0.88]) * m[..., None])
    Image.fromarray((np.clip(paint, 0, 1) * 255).astype(np.uint8)).save(os.path.join(OUT, "road_markings.png"))
    print("greybox_grid.png, road_markings.png")


LIBRARY = ["asphalt", "gravel_compacted", "worn_dirt", "paving_slabs", "kerb_concrete", "grass_lawn",
           # the water treatment plant (plant.py)
           "concrete_smooth", "metal_scaffold_tube", "metal_painted_yellow", "fibercement_panel", "foundation_slab",
           "metal_corrugated_site", "plaster_interior_stained", "tile_floor_grimy", "printed_concrete_weathered",
           # its art pass: patched roads, gravel strips, boarded windows (the rest is painted in paint_plant.py)
           "asphalt_aged", "gravel", "wood_boards_stained"]


def brick_red(n=1024, seed=41):
    """Red brick in stretcher bond for the plant's pump house, gate house and boiler house: 1.2 m a repeat (bricks
    215 x 65 mm with 10 mm mortar, 16 courses), painted flat with per-brick colour, worn edges and a little soot."""
    r = np.random.default_rng(seed)
    px = n / 1.2
    im = Image.new("RGB", (n, n), (150, 140, 128))
    d = ImageDraw.Draw(im)
    course = 1.2 / 16
    for row in range(16):
        y0 = int(row * course * px)
        y1 = int((row + 1) * course * px - 0.010 * px)
        off = 0.0 if row % 2 == 0 else 0.1125
        x = -off
        while x < 1.2:
            x0, x1 = int(x * px), int((x + 0.215) * px)
            v = r.uniform(0.82, 1.12)
            base = np.array([0.56, 0.27, 0.19]) * v + r.normal(0, 0.02, 3)
            col = tuple(int(c * 255) for c in np.clip(base, 0, 1))
            for wrap in (0, n):
                d.rectangle([x0 - wrap, y0, x1 - wrap, y1], fill=col)
                d.rectangle([x0 + wrap, y0, x1 + wrap, y1], fill=col)
            x += 0.225
    a = np.asarray(im, float) / 255.0
    a *= (0.92 + 0.12 * fbm((n, n), (64, 8), (1.0, 0.4), seed)[..., None])
    soot = np.clip(fbm((n, n), (256, 64), (1.0, 0.5), seed + 1), 0, 1)[..., None]
    a = a * (1.0 - 0.18 * soot)
    out = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))
    out.save(os.path.join(OUT, "brick_red.png"), optimize=True)
    normal_from(out, 3.0).save(os.path.join(OUT, "brick_red_normal.png"), optimize=True)
    print("brick_red.png")


def library():
    """Road and ground surfaces reused from the Showhome v2 texture library (colour + normal), as 1024 px copies."""
    os.makedirs(OUT, exist_ok=True)
    for name in LIBRARY:
        for suffix in ("", "_normal"):
            src = os.path.join(V2, name + suffix + ".png")
            im = Image.open(src)
            im = im.convert("RGB")
            if im.size[0] > 1024:
                im = im.resize((1024, 1024), Image.LANCZOS)
            im.save(os.path.join(OUT, name + suffix + ".png"), optimize=True)
    print("library:", ", ".join(LIBRARY))


def normal_from(img, strength=2.0):
    lum = np.asarray(img.convert("L"), float) / 255.0
    lum = np.asarray(Image.fromarray((lum * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.2)), float) / 255
    gx = np.roll(lum, -1, 1) - np.roll(lum, 1, 1)
    gy = np.roll(lum, -1, 0) - np.roll(lum, 1, 0)
    n = np.stack([-gx * strength, gy * strength, np.ones_like(lum)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return Image.fromarray(((n * 0.5 + 0.5) * 255).astype(np.uint8))


def procedural(name, n=1024):
    """Stand-in terrain textures, drawn here (used until the Krea2 raws exist): same names and repeats."""
    r = np.random.default_rng(abs(hash(name)) % 2**31)
    im = Image.new("RGB", (n, n))
    d = ImageDraw.Draw(im)

    def base(col, var, seed):
        f = fbm((n, n), (128, 32, 8), (0.6, 0.3, 0.2), seed)
        a = np.clip(np.array(col)[None, None, :] * (1.0 + var * f[..., None]), 0, 1)
        return Image.fromarray((a * 255).astype(np.uint8))

    def strokes(img, count, cols, length, width, angle=None, rows=None, jitter=0.0):
        dr = ImageDraw.Draw(img)
        for _ in range(count):
            if rows:
                k = r.integers(0, rows)
                x = (k + 0.5) * n / rows + r.normal(0, jitter)
            else:
                x = r.uniform(0, n)
            y = r.uniform(0, n)
            a = angle if angle is not None else r.uniform(0, np.pi)
            a += r.normal(0, 0.25)
            L = r.uniform(*length)
            col = tuple(int(c * 255 * r.uniform(0.85, 1.15)) for c in cols[r.integers(0, len(cols))])
            for ox in (-n, 0, n):
                for oy in (-n, 0, n):
                    dr.line([(x + ox, y + oy), (x + ox + np.cos(a) * L, y + oy + np.sin(a) * L)], fill=col,
                            width=int(width))
        return img

    if name == "meadow":
        img = base((0.42, 0.52, 0.24), 0.35, 1)
        img = strokes(img, 9000, [(0.50, 0.62, 0.28), (0.34, 0.44, 0.18), (0.58, 0.64, 0.32)], (6, 16), 2)
    elif name == "wheat_rows":
        img = base((0.62, 0.48, 0.24), 0.2, 2)
        img = strokes(img, 7000, [(0.86, 0.70, 0.36), (0.78, 0.60, 0.28), (0.92, 0.80, 0.46)], (14, 34), 3,
                      angle=np.pi / 2, rows=8, jitter=9)
    elif name == "maize_rows":
        img = base((0.40, 0.30, 0.20), 0.25, 3)
        img = strokes(img, 2600, [(0.26, 0.40, 0.14), (0.20, 0.32, 0.11), (0.32, 0.46, 0.17)], (30, 70), 7,
                      rows=4, jitter=14)
    elif name == "ploughed":
        y = np.arange(n)[None, :]
        band = 0.5 + 0.5 * np.sin(y / n * 2 * np.pi * 8 + fbm((n, n), (64, 16), (0.8, 0.3), 4) * 2)
        f = fbm((n, n), (32, 8, 2), (0.5, 0.4, 0.3), 5)
        a = np.array([0.40, 0.28, 0.19])[None, None, :] * (0.7 + 0.45 * band[..., None] + 0.25 * f[..., None])
        img = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))
    elif name == "forest_floor":
        img = base((0.32, 0.25, 0.16), 0.3, 6)
        dr = ImageDraw.Draw(img)
        for _ in range(9000):
            x, y = r.uniform(0, n, 2)
            w, h = r.uniform(6, 16), r.uniform(3, 8)
            col = [(0.52, 0.34, 0.16), (0.40, 0.26, 0.14), (0.60, 0.44, 0.20), (0.30, 0.36, 0.16)][r.integers(0, 4)]
            col = tuple(int(c * 255 * r.uniform(0.8, 1.15)) for c in col)
            dr.ellipse([x, y, x + w, y + h], fill=col)
    elif name == "riprap":
        pts = r.uniform(0, n, (420, 2))
        yy, xx = np.mgrid[0:n, 0:n]
        best = np.full((n, n), 1e9)
        second = np.full((n, n), 1e9)
        shade = np.zeros((n, n))
        for k, (px, py) in enumerate(pts):
            dx = np.minimum(np.abs(xx - px), n - np.abs(xx - px))
            dy = np.minimum(np.abs(yy - py), n - np.abs(yy - py))
            dd = np.sqrt(dx * dx + dy * dy)
            closer = dd < best
            second = np.where(closer, best, np.minimum(second, dd))
            shade = np.where(closer, 0.8 + 0.3 * ((k * 37) % 11) / 10, shade)
            best = np.minimum(best, dd)
        edge = np.clip((second - best) / 6.0, 0, 1)
        a = np.array([0.50, 0.50, 0.47])[None, None, :] * (shade * (0.35 + 0.65 * edge))[..., None]
        img = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))
    else:
        raise ValueError(name)
    return img.filter(ImageFilter.GaussianBlur(0.6))


def demirror(im):
    """comfy_gen's --tileable can return a four-way mirrored image (kaleidoscope diamonds). Keep one quadrant and
    make it tile by blending it with its half-offset copy under a smooth mask (seams hidden in the blend)."""
    a = np.asarray(im, float)
    n = a.shape[0] // 2
    q = np.asarray(Image.fromarray(a[:n, :n].astype(np.uint8)).resize((2 * n, 2 * n), Image.LANCZOS), float)
    h = q.shape[0]
    t = (np.arange(h) + 0.5) / h
    w = np.outer(np.sin(np.pi * t), np.sin(np.pi * t)) ** 0.6
    rolled = np.roll(np.roll(q, h // 2, 0), h // 2, 1)
    out = q * w[..., None] + rolled * (1 - w[..., None])
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8))


# Which source each terrain texture uses: the Krea2 raw as is, the raw de-mirrored, or the procedural drawing
# (wheat rows and riprap came out as mirrored diamonds, which the procedural versions avoid).
SOURCE = dict(meadow="demirror", wheat_rows="procedural", maize_rows="krea", ploughed="krea", forest_floor="demirror",
              riprap="procedural")


def terrain():
    os.makedirs(OUT, exist_ok=True)
    # name: (source, desaturation, normal strength, target brightness of the 60th percentile)
    jobs = dict(
        meadow=(os.path.join(RAW, "meadow.png"), 0.55, 2.0, 0.6),
        wheat_rows=(os.path.join(RAW, "wheat_rows.png"), 0.0, 2.5, 0.6),
        maize_rows=(os.path.join(RAW, "maize_rows.png"), 0.0, 2.5, 0.4),
        ploughed=(os.path.join(RAW, "ploughed.png"), 0.0, 3.0, 0.34),
        forest_floor=(os.path.join(RAW, "forest_floor.png"), 0.0, 2.5, 0.34),
        riprap=(os.path.join(RAW, "riprap.png"), 0.0, 3.5, 0.48),
        dirt=(os.path.join(V2, "worn_dirt.png"), 0.35, 2.0, 0.52),
        yard=(os.path.join(V2, "gravel_compacted.png"), 0.6, 1.5, 0.58),
    )
    for name, (src, desat, strength, target) in jobs.items():
        how = SOURCE.get(name, "krea")
        if how != "procedural" and os.path.exists(src):
            im = Image.open(src).convert("RGB").resize((1024, 1024), Image.LANCZOS)
            if how == "demirror":
                im = demirror(im)
        elif name in SOURCE:
            if how != "procedural":
                print("no Krea2 raw yet for", name, "- procedural stand-in")
            im = procedural(name)
        else:
            print("missing source for", name)
            continue
        a = np.asarray(im, float) / 255.0
        if desat > 0:
            # pull toward neutral (keep luminance) so the per-class tint carries the hue; normalise brightness
            lum = (a * np.array([0.2126, 0.7152, 0.0722])).sum(-1, keepdims=True)
            a = a * (1 - desat) + lum * desat
        a = a / max(1e-3, float(np.percentile(a.mean(-1), 60))) * target
        im = Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))
        im.save(os.path.join(OUT, name + ".png"), optimize=True)
        normal_from(im, strength).save(os.path.join(OUT, name + "_normal.png"), optimize=True)
        print(name)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", choices=["tree", "terrain", "grid", "library"])
    a = ap.parse_args()
    if a.only in (None, "tree"):
        tree_atlas()
    if a.only in (None, "grid"):
        grid()
    if a.only in (None, "terrain"):
        terrain()
    if a.only in (None, "library"):
        library()
        brick_red()
