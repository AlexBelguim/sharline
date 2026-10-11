"""Painted textures for the water treatment plant's art pass (system Python: numpy + Pillow).

    python paint_plant.py

Writes into game/assets/maps/extraction/textures/ (all original, painted here in the stylised, flat-shaded look of
the Showhome v2 library):
- plant_decals.png (2048^2 RGBA, 4 x 4 cells of 512 px): weathering and ground decals on alpha.
    row 0  rust runs: a bolt, a bracket, a sill, a bleeding seam
    row 1  soot / rain streaks from a coping (2), wall-base grime and moss (2, tile left-right)
    row 2  oil stain, crack network, tyre tracks (tile top-bottom), asphalt patch
    row 3  puddle, leaf litter, algae and scum on water, algae band at a waterline (tiles left-right)
- plant_weeds.png (1024^2 RGBA, 4 x 4 cells): weed tufts for crossed cards (grass, dry grass, rosettes, seed heads,
  clover, thistle, moss, dead stalks).
- steel_grating.png (+ normal): open-mesh floor grating, 0.5 m a repeat.
- steel_painted.png (+ normal): blue-grey painted structural steel, chipped and rust-spotted, 1 m a repeat.
- egg_plates.png (+ normal, 2048 x 1024): the digesters' painted stainless shell, mapped once around the egg (u round,
  v bottom to top): plate courses, weld seams, rust and grime runs below the gallery and the top.
- mimic_panel.png (2048 x 640): the control room's mimic board (coloured process lines, valves, lamps, no text).
- plant_signs.png (1024^2, 2 x 2): blank signboards (white, blue, a hazard triangle, a green arrow), no text.
- water_scum.png (+ normal): murky green tank water with algae and scum, 8 m a repeat.
- concrete_yard.png (+ normal): yard slabs with expansion joints (4 m a repeat), cracks and stains.
- ceiling_tiles.png (+ normal): 600 mm suspended ceiling tiles, water-stained, 2.4 m a repeat.
- console_paint.png (+ normal): the control desks' beige enamel with switch rows and worn edges, 1 m a repeat.
- plant_palette.png (64^2, 4 x 4 flat swatches): small parts in solid colours (binders, lamps, tyres, paint).
- weld_mesh.png (RGBA), ewaste_stack.png (+ normal), recycle_signs.png: the container park's fence mesh, stacked
  electronics and pictogram signboards (container_park.py).
- plant_concrete.png, plant_concrete_stain.png (+ normals): the library's concrete_smooth and
  printed_concrete_weathered with the plant's light tint baked in (glTF colour factors stop at 1, so a tint above 1
  in the kit material reached the renders but not the game).
"""
import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
OUT = os.path.join(ROOT, "game", "assets", "maps", "extraction", "textures")


# ------------------------------------------------------------------ helpers
def fbm(shape, scales, amps, seed):
    """Tileable value noise (sum of wrapped, upsampled random grids), roughly in [-1, 1]."""
    r = np.random.default_rng(seed)
    h, w = shape
    out = np.zeros(shape)
    for s, a in zip(scales, amps):
        gh, gw = max(2, h // s), max(2, w // s)
        g = r.random((gh, gw))
        g = np.vstack([g, g[:1]])
        g = np.hstack([g, g[:, :1]])
        img = Image.fromarray((g * 255).astype(np.uint8)).resize((w + w // gw, h + h // gh), Image.BICUBIC)
        arr = np.asarray(img, float)[:h, :w] / 255.0
        out += (arr - 0.5) * 2 * a
    return out


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def to_img(a, mode="RGB"):
    a = np.asarray(a)
    if a.ndim == 2:
        mode = "L"
    return Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8), mode)


def normal_from(lum, strength=2.0, blur=1.0):
    """A tangent-space normal map (OpenGL, +Y up) from a height field in [0, 1]."""
    h = np.asarray(Image.fromarray((np.clip(lum, 0, 1) * 255).astype(np.uint8)).filter(
        ImageFilter.GaussianBlur(blur)), float) / 255.0
    gx = np.roll(h, -1, 1) - np.roll(h, 1, 1)
    gy = np.roll(h, -1, 0) - np.roll(h, 1, 0)
    n = np.stack([-gx * strength, gy * strength, np.ones_like(h)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return to_img(n * 0.5 + 0.5)


def save(im, name):
    im.save(os.path.join(OUT, name + ".png"), optimize=True)
    print(name)


def runs(n, rng, xs, length, width, count, y0=0.0, wobble=0.25, taper=1.3, w_px=None):
    """Alpha of vertical runs down a cell (n x n): `count` runs starting at the given x positions (pixels, picked at
    random), each up to `length` (fraction of n) long and `width` px wide, fading toward their ends."""
    A = np.zeros((n, n))
    xx = np.arange(n)
    for _ in range(count):
        x = float(rng.choice(xs)) + rng.normal(0, 2.0)
        L = rng.uniform(0.25, 1.0) * length * n
        w = rng.uniform(0.5, 1.0) * width
        ys = np.arange(int(y0 * n + rng.uniform(0, 0.03) * n), min(n, int(y0 * n + L)))
        if len(ys) < 2:
            continue
        path = x + np.cumsum(rng.normal(0, wobble, len(ys)))
        fade = (1 - (ys - ys[0]) / L) ** taper
        for y, px, f in zip(ys, path, fade):
            lo, hi = int(max(0, px - 3 * w)), int(min(n, px + 3 * w + 1))
            prof = np.exp(-((xx[lo:hi] - px) / w) ** 2)
            A[y, lo:hi] = np.maximum(A[y, lo:hi], prof * f)
    return A


# ------------------------------------------------------------------ the decal atlas
def decal_cell(kind, n, seed):
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:n, 0:n] / n
    rgba = np.zeros((n, n, 4))
    noise = fbm((n, n), (64, 16, 4), (1.0, 0.5, 0.25), seed)
    if kind.startswith("rust"):
        k = int(kind[-1])
        spread = [0.02, 0.08, 0.3, 0.16][k]
        count = [10, 22, 60, 40][k]
        width = [2.2, 3.0, 2.6, 3.4][k]
        xs = n / 2 + rng.normal(0, spread * n, 64)
        A = runs(n, rng, xs, [0.75, 0.9, 0.7, 0.95][k], width, count, y0=0.06)
        src = np.exp(-(((xx - 0.5) / max(spread * 1.6, 0.04)) ** 2 + ((yy - 0.08) / 0.05) ** 2))
        if k == 3:
            src = np.exp(-(((xx - 0.5) / 0.22) ** 2 + ((yy - 0.18) / 0.12) ** 2)) * (0.6 + 0.4 * noise)
        A = np.clip(np.maximum(A * (0.75 + 0.35 * noise), src * 0.9), 0, 1)
        t = np.clip(yy * 1.4, 0, 1)[..., None]
        col = np.array([0.36, 0.16, 0.06]) * (1 - t) + np.array([0.58, 0.32, 0.13]) * t
        rgba[..., :3] = col * (0.9 + 0.2 * noise[..., None])
        rgba[..., 3] = np.clip(A * 0.85, 0, 1)
    elif kind.startswith("soot"):
        k = int(kind[-1])
        xs = np.linspace(0, n, 90)
        A = runs(n, rng, xs, [0.85, 0.6][k], [2.6, 4.0][k], [70, 50][k], y0=0.0, wobble=0.15, taper=1.6)
        band = smooth(0.18, 0.0, yy) * (0.7 + 0.3 * noise)
        A = np.clip(np.maximum(A * (0.6 + 0.4 * noise), band), 0, 1)
        # the cell's sides fade so a decal never shows a hard edge
        A *= smooth(0.0, 0.08, xx) * smooth(1.0, 0.92, xx)
        rgba[..., :3] = np.array([0.11, 0.11, 0.10]) * (0.9 + 0.2 * noise[..., None])
        rgba[..., 3] = A * 0.72
    elif kind.startswith("grime"):
        k = int(kind[-1])
        top = 0.45 + 0.18 * fbm((n, n), (128, 32), (1.0, 0.5), seed + 1)[0][None, :]   # tiles left-right
        h = 1 - yy                                                                     # 0 at the cell's bottom
        A = smooth(top, top - 0.35, h)
        speck = (fbm((n, n), (8, 2), (1.0, 0.6), seed + 2) > 0.35) * smooth(top + 0.05, top - 0.25, h)
        moss = np.clip(fbm((n, n), (32, 8), (1.0, 0.5), seed + 3), 0, 1)
        base = np.array([0.20, 0.17, 0.12]) if k == 0 else np.array([0.16, 0.19, 0.10])
        green = np.array([0.20, 0.30, 0.09])
        rgba[..., :3] = base * (1 - moss[..., None] * 0.8) + green * moss[..., None] * 0.8
        al = np.clip(A * 0.7 + speck * 0.2, 0, 0.85)
        al = np.asarray(to_img(np.hstack([al, al, al])).filter(ImageFilter.GaussianBlur(2.0)), float)[:, n:2 * n] / 255
        rgba[..., 3] = al
    elif kind == "oil":
        d = np.hypot(xx - 0.5 + 0.06 * noise, (yy - 0.5) * 1.2 + 0.06 * fbm((n, n), (32, 8), (1, .5), seed + 4))
        A = smooth(0.42, 0.18, d) * (0.75 + 0.25 * noise)
        for _ in range(4):                                      # drips and smaller blots around it
            cx, cy, r = rng.uniform(0.2, 0.8), rng.uniform(0.2, 0.8), rng.uniform(0.04, 0.1)
            A = np.maximum(A, smooth(r, r * 0.4, np.hypot(xx - cx, yy - cy)) * 0.7)
        rgba[..., :3] = np.array([0.09, 0.085, 0.08])
        rgba[..., 3] = np.clip(A * 0.7, 0, 0.6)
    elif kind == "crack":
        im = Image.new("L", (n, n), 0)
        d = ImageDraw.Draw(im)

        def crack(x, y, ang, L, w, depth):
            pts = [(x, y)]
            for _ in range(int(L / 8)):
                ang += rng.normal(0, 0.35)
                x, y = x + np.cos(ang) * 8, y + np.sin(ang) * 8
                pts.append((x, y))
                if depth < 3 and rng.random() < 0.07:
                    crack(x, y, ang + rng.choice([-1, 1]) * rng.uniform(0.6, 1.2), L * 0.45, max(1, w - 1),
                          depth + 1)
            d.line(pts, fill=255, width=int(w))

        for _ in range(3):
            crack(rng.uniform(0.1, 0.9) * n, rng.uniform(0.1, 0.9) * n, rng.uniform(0, 6.3), n * 0.7, 3, 0)
        line = np.asarray(im.filter(ImageFilter.GaussianBlur(0.7)), float) / 255
        halo = np.asarray(im.filter(ImageFilter.GaussianBlur(5)), float) / 255
        A = np.clip(line * 0.9 + halo * 0.5, 0, 1)
        A *= smooth(0.0, 0.06, xx) * smooth(1.0, 0.94, xx) * smooth(0.0, 0.06, yy) * smooth(1.0, 0.94, yy)
        rgba[..., :3] = np.array([0.08, 0.07, 0.06])
        rgba[..., 3] = A
    elif kind == "tyres":
        lane = np.zeros((n, n))
        for c in (0.27, 0.73):                         # two wheel tracks, 46 % of the cell apart
            lane = np.maximum(lane, smooth(0.13, 0.08, np.abs(xx - c)))
        per = np.sin(2 * np.pi * (yy * 8 + np.abs(xx - 0.5) * 3))   # chevron tread, 8 repeats: tiles top-bottom
        tread = smooth(0.4, 0.9, per) * 0.12
        mud = smooth(0.1, 0.5, fbm((n, n), (32, 8, 2), (1.0, 0.6, 0.4), seed + 11)) * 0.25
        A = lane * (0.38 + 0.2 * noise + tread + mud)
        rgba[..., :3] = np.array([0.13, 0.11, 0.09]) * (0.9 + 0.2 * noise[..., None])
        rgba[..., 3] = np.clip(A, 0, 0.75)
    elif kind == "patch":
        e = 0.11 + 0.035 * fbm((n, n), (64, 16), (1, .5), seed + 5)
        inside = (smooth(e, e + 0.01, xx) * smooth(1 - e, 1 - e - 0.01, xx) *
                  smooth(e, e + 0.01, yy) * smooth(1 - e, 1 - e - 0.01, yy))
        rim = inside - (smooth(e + 0.02, e + 0.03, xx) * smooth(1 - e - 0.02, 1 - e - 0.03, xx) *
                        smooth(e + 0.02, e + 0.03, yy) * smooth(1 - e - 0.02, 1 - e - 0.03, yy))
        speck = fbm((n, n), (4, 2), (1.0, 0.5), seed + 6)
        col = np.array([0.17, 0.17, 0.18]) * (0.9 + 0.15 * speck[..., None] + 0.1 * noise[..., None])
        col = col * (1 - 0.6 * np.clip(rim, 0, 1)[..., None])
        rgba[..., :3] = col
        rgba[..., 3] = inside
    elif kind == "puddle":
        f = np.zeros((n, n))
        for _ in range(6):
            cx, cy = rng.uniform(0.3, 0.7), rng.uniform(0.3, 0.7)
            sx, sy = rng.uniform(0.1, 0.22), rng.uniform(0.08, 0.18)
            f += np.exp(-(((xx - cx) / sx) ** 2 + ((yy - cy) / sy) ** 2))
        f += 0.25 * noise
        A = smooth(0.55, 0.75, f)
        wet = smooth(0.35, 0.6, f) * 0.35
        rgba[..., :3] = np.array([0.08, 0.09, 0.10]) * (1 + 0.6 * (1 - A))[..., None]
        rgba[..., 3] = np.clip(np.maximum(A * 0.9, wet), 0, 0.92)
    elif kind == "litter":
        im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        cols = [(150, 96, 40), (120, 70, 30), (176, 128, 52), (96, 70, 40), (140, 120, 60)]
        for _ in range(220):
            x, y = rng.normal(0.5, 0.2, 2) * n
            w, h = rng.uniform(8, 18), rng.uniform(4, 9)
            a = rng.uniform(0, np.pi)
            pts = [(x + np.cos(a) * w - np.sin(a) * 0, y + np.sin(a) * w), (x - np.sin(a) * h, y + np.cos(a) * h),
                   (x - np.cos(a) * w, y - np.sin(a) * w), (x + np.sin(a) * h, y - np.cos(a) * h)]
            c = cols[rng.integers(0, len(cols))]
            d.polygon(pts, fill=(*c, 235))
        for _ in range(500):
            x, y = rng.normal(0.5, 0.22, 2) * n
            r = rng.uniform(1, 3)
            d.ellipse([x - r, y - r, x + r, y + r], fill=(60, 50, 40, 200))
        a = np.asarray(im.filter(ImageFilter.GaussianBlur(0.6)), float) / 255
        a[..., 3] *= smooth(0.5, 0.36, np.hypot(xx - 0.5, yy - 0.5))
        return a
    elif kind == "scum":
        f = fbm((n, n), (96, 32, 8), (1.0, 0.6, 0.3), seed + 7)
        A = smooth(0.05, 0.35, f) * smooth(0.5, 0.3, np.hypot(xx - 0.5, yy - 0.5))
        foam = (fbm((n, n), (6, 2), (1, .5), seed + 8) > 0.45) * A
        rgba[..., :3] = np.array([0.26, 0.33, 0.11]) * (1 - foam[..., None]) + np.array([0.62, 0.62, 0.50]) * foam[..., None]
        rgba[..., :3] *= (0.85 + 0.25 * noise[..., None])
        rgba[..., 3] = np.clip(A * 0.9, 0, 0.9)
    elif kind == "algae":
        top = 0.30 + 0.08 * fbm((n, n), (128, 32), (1.0, 0.5), seed + 9)[0][None, :]
        bot = 0.75 + 0.06 * fbm((n, n), (64, 16), (1.0, 0.5), seed + 10)[0][None, :]
        A = smooth(top, top + 0.06, yy) * smooth(bot + 0.15, bot, yy)
        drips = runs(n, rng, np.linspace(0, n, 60), 0.35, 2.5, 40, y0=0.45, wobble=0.1)
        A = np.clip(np.maximum(A * (0.7 + 0.3 * noise), drips * 0.6), 0, 1)
        rgba[..., :3] = np.array([0.14, 0.22, 0.07]) * (0.85 + 0.3 * noise[..., None])
        rgba[..., 3] = A * 0.85
    return rgba


DECALS = [["rust0", "rust1", "rust2", "rust3"], ["soot0", "soot1", "grime0", "grime1"],
          ["oil", "crack", "tyres", "patch"], ["puddle", "litter", "scum", "algae"]]


def decals():
    n = 512
    A = np.zeros((4 * n, 4 * n, 4))
    for r, row in enumerate(DECALS):
        for c, kind in enumerate(row):
            cell = decal_cell(kind, n, 100 + r * 4 + c)
            # keep a 6 px clear border so mips never bleed into a neighbour (the tiling cells keep their tiling edge)
            m = np.ones((n, n))
            if kind not in ("grime0", "grime1", "algae"):
                m[:, :6] = m[:, -6:] = 0
            if kind != "tyres":
                m[:6, :] = m[-6:, :] = 0
            cell[..., 3] *= m
            A[r * n:(r + 1) * n, c * n:(c + 1) * n] = cell
    # colour under zero alpha takes the cell's mean colour so filtering never pulls in black
    a = A[..., 3:4]
    for r in range(4):
        for c in range(4):
            sl = (slice(r * n, (r + 1) * n), slice(c * n, (c + 1) * n))
            w = a[sl]
            mean = (A[sl][..., :3] * w).sum((0, 1)) / max(w.sum(), 1e-6)
            A[sl][..., :3] = A[sl][..., :3] * np.clip(w * 4, 0, 1) + mean * (1 - np.clip(w * 4, 0, 1))
    save(to_img(A, "RGBA"), "plant_decals")


# ------------------------------------------------------------------ weeds
def weed_cell(kind, n, seed):
    rng = np.random.default_rng(seed)
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    greens = [(78, 112, 40), (96, 128, 46), (64, 96, 34), (110, 136, 58)]
    dry = [(160, 140, 80), (140, 118, 64), (176, 156, 96)]
    bx = n / 2

    def blade(x0, ang, L, w, col):
        pts_l, pts_r = [], []
        bend = rng.normal(0, 0.25)
        for t in np.linspace(0, 1, 8):
            a = ang + bend * t * t
            px = x0 + np.sin(a) * L * t
            py = n - 2 - np.cos(a) * L * t
            ww = w * (1 - t) + 0.6
            pts_l.append((px - ww, py))
            pts_r.append((px + ww, py))
        g = rng.uniform(0.8, 1.15)
        c = tuple(int(min(255, v * g)) for v in col)
        d.polygon(pts_l + pts_r[::-1], fill=(*c, 255))

    def leaf(cx, cy, ang, L, w, col):
        pts = []
        for t in np.linspace(0, 1, 10):
            r = np.sin(np.pi * t) * w
            px = cx + np.sin(ang) * L * t
            py = cy - np.cos(ang) * L * t
            pts.append((px + np.cos(ang) * r, py + np.sin(ang) * r))
        for t in np.linspace(1, 0, 10):
            r = np.sin(np.pi * t) * w
            px = cx + np.sin(ang) * L * t
            py = cy - np.cos(ang) * L * t
            pts.append((px - np.cos(ang) * r, py - np.sin(ang) * r))
        g = rng.uniform(0.8, 1.15)
        d.polygon(pts, fill=(*tuple(int(min(255, v * g)) for v in col), 255))

    if kind in ("grass", "grass2", "grass3", "grass4"):
        cols = greens if kind != "grass4" else greens[2:] + dry[:1]
        for _ in range(55):
            blade(bx + rng.normal(0, n * 0.08), rng.normal(0, 0.45), rng.uniform(0.45, 0.95) * n, rng.uniform(2, 4),
                  cols[rng.integers(0, len(cols))])
    elif kind in ("dry", "dry2"):
        for _ in range(60):
            blade(bx + rng.normal(0, n * 0.1), rng.normal(0, 0.5), rng.uniform(0.4, 0.9) * n, rng.uniform(1.5, 3),
                  dry[rng.integers(0, len(dry))])
    elif kind in ("rosette", "rosette2"):
        for _ in range(14):
            a = rng.uniform(-1.3, 1.3)
            leaf(bx + rng.normal(0, 6), n - 4, a, rng.uniform(0.3, 0.55) * n, rng.uniform(10, 18),
                 greens[rng.integers(0, 4)])
        if kind == "rosette2":
            for _ in range(3):
                x = bx + rng.normal(0, 20)
                top = n * rng.uniform(0.25, 0.45)
                d.line([(x, n - 4), (x + rng.normal(0, 8), top)], fill=(90, 110, 50, 255), width=3)
                d.ellipse([x - 9, top - 9, x + 9, top + 9], fill=(226, 196, 60, 255))
    elif kind in ("seed", "seed2"):
        for _ in range(18):
            blade(bx + rng.normal(0, n * 0.06), rng.normal(0, 0.3), rng.uniform(0.3, 0.6) * n, 2.5,
                  greens[rng.integers(0, 4)])
        for _ in range(6):
            x0 = bx + rng.normal(0, n * 0.06)
            ang = rng.normal(0, 0.25)
            L = rng.uniform(0.7, 0.95) * n
            x1, y1 = x0 + np.sin(ang) * L, n - 2 - np.cos(ang) * L
            d.line([(x0, n - 2), (x1, y1)], fill=(120, 116, 70, 255), width=2)
            for t in np.linspace(0.0, 0.18, 7):
                px, py = x1 - np.sin(ang) * L * t, y1 + np.cos(ang) * L * t
                d.ellipse([px - 4, py - 3, px + 4, py + 3], fill=(150, 132, 84, 255))
    elif kind == "clover":
        for _ in range(26):
            x = bx + rng.normal(0, n * 0.16)
            top = n - rng.uniform(0.12, 0.38) * n
            d.line([(x, n - 2), (x, top)], fill=(80, 110, 44, 255), width=2)
            for k in range(3):
                a = k * 2.1 + rng.uniform(0, 0.5)
                cx, cy = x + np.cos(a) * 7, top + np.sin(a) * 5
                d.ellipse([cx - 7, cy - 5, cx + 7, cy + 5], fill=(*greens[rng.integers(0, 4)], 255))
    elif kind in ("thistle", "thistle2"):
        for _ in range(4):
            x0 = bx + rng.normal(0, n * 0.08)
            top = n * rng.uniform(0.08, 0.3)
            d.line([(x0, n - 2), (x0 + rng.normal(0, 6), top)], fill=(70, 96, 40, 255), width=4)
            for t in np.linspace(0.15, 0.8, 5):
                y = n - 2 - (n - 2 - top) * t
                for side in (-1, 1):
                    leaf(x0, y, side * rng.uniform(0.9, 1.4), rng.uniform(0.12, 0.22) * n, 6, greens[2])
            if kind == "thistle2":
                d.ellipse([x0 - 10, top - 10, x0 + 10, top + 6], fill=(150, 90, 160, 255))
    elif kind == "moss":
        for _ in range(400):
            x = bx + rng.normal(0, n * 0.2)
            y = n - 2 - abs(rng.normal(0, n * 0.1))
            r = rng.uniform(3, 7)
            d.ellipse([x - r, y - r, x + r, y + r], fill=(*greens[rng.integers(0, 4)], 255))
    elif kind == "dead":
        for _ in range(16):
            x0 = bx + rng.normal(0, n * 0.1)
            ang = rng.normal(0, 0.4)
            L = rng.uniform(0.4, 0.9) * n
            pts = [(x0, n - 2)]
            for t in np.linspace(0.1, 1, 6):
                pts.append((x0 + np.sin(ang + rng.normal(0, .1)) * L * t, n - 2 - np.cos(ang) * L * t))
            d.line(pts, fill=(122, 100, 70, 255), width=2)
    a = np.asarray(im, float) / 255
    # darker toward the roots (ambient occlusion in the tuft)
    yy = np.mgrid[0:n, 0:n][0] / n
    a[..., :3] *= (0.55 + 0.45 * smooth(1.0, 0.55, yy))[..., None]
    return a


WEEDS = ["grass", "grass2", "grass3", "grass4", "dry", "dry2", "rosette", "rosette2",
         "seed", "seed2", "clover", "thistle", "thistle2", "moss", "dead", "grass"]


def weeds():
    n = 256
    A = np.zeros((4 * n, 4 * n, 4))
    for k, kind in enumerate(WEEDS):
        r, c = divmod(k, 4)
        A[r * n:(r + 1) * n, c * n:(c + 1) * n] = weed_cell(kind, n, 300 + k)
    # bleed colour into the transparent texels (mips and alpha-to-coverage stay green, not black)
    rgb = A[..., :3].copy()
    alpha = A[..., 3]
    filled = alpha > 0.5
    for _ in range(10):
        im = to_img(rgb).filter(ImageFilter.MaxFilter(3))
        grown = np.asarray(im, float) / 255
        rgb = np.where(filled[..., None], rgb, grown)
        filled = np.asarray(to_img(filled.astype(float)[..., None].repeat(3, -1)).filter(ImageFilter.MaxFilter(3)),
                            float)[..., 0] / 255 > 0.5
    A[..., :3] = rgb
    save(to_img(A, "RGBA"), "plant_weeds")


# ------------------------------------------------------------------ surfaces
def grating():
    n = 256                                          # 0.5 m: bearing bars every 33 mm, cross bars every 100 mm
    yy, xx = np.mgrid[0:n, 0:n]
    bear = (np.mod(xx, n / 15) < 3.2)
    cross = (np.mod(yy, n / 5) < 2.4)
    metal = bear | cross
    noise = fbm((n, n), (32, 8), (1, .5), 401)
    rust = np.clip(fbm((n, n), (16, 4), (1, .6), 402), 0, 1)
    col = np.where(metal[..., None], np.array([0.42, 0.42, 0.40]) * (0.85 + 0.2 * noise[..., None]),
                   np.array([0.035, 0.035, 0.035]))
    col = np.where(metal[..., None], col * (1 - rust[..., None] * 0.6) + np.array([0.36, 0.18, 0.08]) * rust[..., None] * 0.6, col)
    save(to_img(col), "steel_grating")
    save(normal_from(metal.astype(float) * 0.8 + bear * 0.2, 6.0, 0.6), "steel_grating_normal")


def steel_painted():
    n = 512
    noise = fbm((n, n), (128, 32, 8), (1.0, 0.5, 0.25), 411)
    chips = fbm((n, n), (48, 12, 4), (0.6, 0.6, 0.4), 412)
    rust = smooth(0.62, 0.78, chips)
    edge = smooth(0.52, 0.62, chips) - rust
    yy = np.mgrid[0:n, 0:n][0] / n
    streak = runs(n, np.random.default_rng(413), np.linspace(0, n, 40), 0.9, 2.0, 18, y0=0.0, wobble=0.1) * 0.5
    paint = np.array([0.25, 0.29, 0.33]) * (0.9 + 0.15 * noise[..., None])
    col = paint * (1 - rust[..., None]) + np.array([0.33, 0.16, 0.07]) * (0.85 + 0.3 * noise[..., None]) * rust[..., None]
    col = col * (1 + 0.3 * edge[..., None])
    col = col * (1 - streak[..., None] * 0.35) + np.array([0.4, 0.2, 0.08]) * streak[..., None] * 0.35
    save(to_img(col), "steel_painted")
    save(normal_from(1 - rust * 0.6 + 0.05 * noise, 2.5), "steel_painted_normal")


def egg_plates():
    W, H = 2048, 1024
    rng = np.random.default_rng(421)
    yy, xx = np.mgrid[0:H, 0:W]
    v = 1 - yy / H                                     # 0 at the egg's bottom tip, 1 at the top
    u = xx / W
    noise = fbm((H, W), (256, 64, 16), (1.0, 0.45, 0.2), 422)
    brush = fbm((H // 16, W), (2, 1), (1.0, 0.5), 423)
    brush = np.asarray(Image.fromarray(((brush + 1) * 127).clip(0, 255).astype(np.uint8)).resize((W, H)), float) / 127 - 1
    base = np.array([0.66, 0.67, 0.66]) * (0.92 + 0.07 * noise[..., None] + 0.03 * brush[..., None])
    height = np.zeros((H, W))
    seam = np.zeros((H, W))
    courses = np.linspace(0.08, 0.94, 10)
    for k, vc in enumerate(courses):
        d = np.abs(v - vc) * H
        seam = np.maximum(seam, smooth(3.0, 0.5, d))
        if k < len(courses) - 1:
            band = (v > vc) & (v < courses[k + 1])
            for j in range(8):
                uc = (j + 0.5 * (k % 2)) / 8
                du = np.abs(((u - uc + 0.5) % 1.0) - 0.5) * W
                seam = np.maximum(seam, band * smooth(3.0, 0.5, du))
    # each plate a slightly different tone, the weld seams dark lines with a light bead
    tone = np.zeros((H, W))
    for k in range(len(courses) - 1):
        band = (v > courses[k]) & (v < courses[k + 1])
        for j in range(8):
            uc = (j + 0.5 * (k % 2)) / 8
            inplate = band & ((((u - uc) % 1.0) < 1 / 8))
            tone[inplate] = rng.uniform(-0.05, 0.05)
    bead = np.zeros((H, W))
    for vc in courses:
        bead = np.maximum(bead, smooth(1.2, 0.2, np.abs(v - vc) * H))
    height += seam
    col = base * (1 + tone[..., None]) * (1 - 0.32 * seam[..., None]) + 0.18 * bead[..., None]
    # rust and grime runs: below the gallery band (v ~ 0.5), from the top cap, a dark foot
    A = np.zeros((H, W))
    xx1 = np.arange(W)
    for vc, count, length in ((0.52, 140, 0.32), (0.93, 90, 0.38), (0.30, 50, 0.2)):
        y0 = int((1 - vc) * H)
        for _ in range(count):
            x = rng.uniform(0, W)
            L = rng.uniform(0.25, 1.0) * length * H
            w = rng.uniform(1.5, 4.0)
            ys = np.arange(y0, min(H, int(y0 + L)))
            path = x + np.cumsum(rng.normal(0, 0.2, len(ys)))
            fade = (1 - (ys - y0) / L) ** 1.4
            for y, px, f in zip(ys, path, fade):
                span = np.arange(int(px - 3 * w), int(px + 3 * w + 1))
                idx = span % W                          # the texture wraps around the egg
                A[y, idx] = np.maximum(A[y, idx], np.exp(-((span - px) / w) ** 2) * f)
    rust = np.clip(A * (0.6 + 0.4 * noise), 0, 1)
    col = col * (1 - rust[..., None] * 0.55) + np.array([0.45, 0.24, 0.10]) * rust[..., None] * 0.55
    foot = smooth(0.2, 0.0, v)
    col = col * (1 - 0.45 * foot[..., None]) + np.array([0.22, 0.20, 0.16]) * 0.45 * foot[..., None]
    save(to_img(col), "egg_plates")
    save(normal_from(height * 0.8 + 0.02 * noise, 4.0, 0.8), "egg_plates_normal")


def mimic_panel():
    W, H = 2048, 640
    rng = np.random.default_rng(431)
    noise = fbm((H, W), (128, 32), (1.0, 0.5), 432)
    base = np.array([0.74, 0.71, 0.62]) * (0.93 + 0.07 * noise[..., None])
    im = to_img(base)
    d = ImageDraw.Draw(im)
    # panel joints
    for x in range(0, W, 256):
        d.line([(x, 0), (x, H)], fill=(120, 116, 104), width=3)
    d.rectangle([0, 0, W - 1, H - 1], outline=(90, 88, 80), width=8)
    cols = [(52, 120, 64), (170, 52, 40), (44, 86, 150), (200, 170, 50), (90, 90, 96)]
    for _ in range(26):
        c = cols[rng.integers(0, len(cols))]
        x, y = rng.uniform(40, W - 40), rng.uniform(60, H - 60)
        pts = [(x, y)]
        for _ in range(rng.integers(3, 7)):
            if rng.random() < 0.5:
                x = np.clip(x + rng.normal(0, 260), 30, W - 30)
            else:
                y = np.clip(y + rng.normal(0, 140), 40, H - 40)
            pts.append((x, y))
        d.line(pts, fill=c, width=int(rng.integers(6, 11)), joint="curve")
        for p in pts[1:-1]:
            if rng.random() < 0.5:
                d.ellipse([p[0] - 11, p[1] - 11, p[0] + 11, p[1] + 11], fill=(40, 40, 40), outline=c, width=4)
    for _ in range(12):                                    # tanks and units
        x, y = rng.uniform(80, W - 160), rng.uniform(80, H - 160)
        w, h = rng.uniform(60, 140), rng.uniform(50, 110)
        d.rounded_rectangle([x, y, x + w, y + h], radius=12, fill=(200, 196, 180), outline=(60, 60, 60), width=4)
    for _ in range(70):                                    # indicator lamps
        x, y = rng.uniform(30, W - 30), rng.uniform(30, H - 30)
        c = [(230, 60, 40), (60, 200, 80), (240, 200, 60), (250, 250, 240)][rng.integers(0, 4)]
        d.ellipse([x - 6, y - 6, x + 6, y + 6], fill=c, outline=(30, 30, 30), width=2)
    a = np.asarray(im, float) / 255
    grime = np.clip(fbm((H, W), (256, 64), (1, .5), 433), 0, 1)
    a *= 1 - 0.1 * grime[..., None]
    save(to_img(a), "mimic_panel")


def signs():
    n = 512
    A = Image.new("RGB", (2 * n, 2 * n), (200, 200, 200))
    d = ImageDraw.Draw(A)
    # white board, blue frame, three faded blank panels (the lettering long gone)
    d.rectangle([0, 0, n - 1, n - 1], fill=(226, 224, 214), outline=(40, 80, 140), width=26)
    for k in range(3):
        y = 120 + k * 120
        d.rectangle([70, y, n - 70, y + 60], fill=(208, 206, 196))
    # blue board, white band
    d.rectangle([n, 0, 2 * n - 1, n - 1], fill=(40, 84, 140), outline=(230, 230, 226), width=14)
    d.rectangle([n + 60, 200, 2 * n - 60, 300], fill=(222, 222, 216))
    # hazard triangle on yellow
    d.rectangle([0, n, n - 1, 2 * n - 1], fill=(226, 190, 48))
    d.polygon([(n / 2, n + 80), (n - 70, 2 * n - 90), (70, 2 * n - 90)], fill=(20, 20, 20))
    d.polygon([(n / 2, n + 150), (n - 130, 2 * n - 125), (130, 2 * n - 125)], fill=(226, 190, 48))
    d.rectangle([n / 2 - 16, n + 230, n / 2 + 16, 2 * n - 230], fill=(20, 20, 20))
    d.ellipse([n / 2 - 20, 2 * n - 210, n / 2 + 20, 2 * n - 170], fill=(20, 20, 20))
    # green board, white arrow
    d.rectangle([n, n, 2 * n - 1, 2 * n - 1], fill=(36, 120, 70), outline=(230, 230, 226), width=14)
    d.polygon([(n + 100, n + 220), (n + 300, n + 220), (n + 300, n + 140), (n + 420, n + 256), (n + 300, n + 372),
               (n + 300, n + 292), (n + 100, n + 292)], fill=(236, 236, 230))
    a = np.asarray(A, float) / 255
    noise = fbm((2 * n, 2 * n), (128, 32, 8), (1.0, 0.5, 0.3), 441)
    fade = np.clip(fbm((2 * n, 2 * n), (64, 16), (1, .5), 442), 0, 1)
    a = a * (0.9 + 0.1 * noise[..., None])
    a = a * (1 - 0.35 * fade[..., None]) + np.array([0.6, 0.58, 0.52]) * 0.35 * fade[..., None]
    rust = runs(2 * n, np.random.default_rng(443), np.linspace(0, 2 * n, 30), 0.25, 3.0, 30, y0=0.0) \
        + runs(2 * n, np.random.default_rng(444), np.linspace(0, 2 * n, 30), 0.25, 3.0, 30, y0=0.5)
    rust = np.clip(rust, 0, 1)[..., None] * 0.5
    a = a * (1 - rust) + np.array([0.45, 0.24, 0.1]) * rust
    save(to_img(a), "plant_signs")


def water_scum():
    n = 1024
    noise = fbm((n, n), (256, 64, 16), (1.0, 0.5, 0.25), 451)
    algae = smooth(0.0, 0.6, fbm((n, n), (256, 96, 24), (1.0, 0.5, 0.2), 452))
    scum = smooth(0.45, 0.75, fbm((n, n), (96, 24, 6), (1.0, 0.5, 0.25), 453))
    water = np.array([0.07, 0.11, 0.08]) * (0.9 + 0.2 * noise[..., None])
    col = water * (1 - 0.7 * algae[..., None]) + np.array([0.15, 0.22, 0.08]) * 0.7 * algae[..., None]
    col = col * (1 - scum[..., None] * 0.45) + np.array([0.36, 0.38, 0.26]) * scum[..., None] * 0.45
    col = np.asarray(to_img(col).filter(ImageFilter.GaussianBlur(1.5)), float) / 255
    save(to_img(col), "water_scum")
    save(normal_from(0.5 + 0.3 * noise + 0.2 * scum, 1.2, 1.5), "water_scum_normal")


def concrete_yard():
    n = 1024                                       # 4 m: an expansion joint at the tile edge, a saw cut at 2 m
    rng = np.random.default_rng(461)
    yy, xx = np.mgrid[0:n, 0:n]
    noise = fbm((n, n), (256, 64, 16, 4), (1.0, 0.5, 0.3, 0.15), 462)
    agg = fbm((n, n), (3, 1), (1.0, 0.5), 463)
    col = np.array([0.66, 0.65, 0.61]) * (0.9 + 0.08 * noise[..., None] + 0.05 * agg[..., None])
    joint = ((xx < 5) | (xx > n - 5) | (yy < 5) | (yy > n - 5)).astype(float)
    cut = ((np.abs(xx - n / 2) < 2) | (np.abs(yy - n / 2) < 2)).astype(float) * 0.6
    stain = np.clip(fbm((n, n), (128, 32), (1.0, 0.5), 464), 0, 1)
    col = col * (1 - 0.1 * stain[..., None])
    im = to_img(col)
    d = ImageDraw.Draw(im)
    for _ in range(5):                             # cracks
        x, y = rng.uniform(0, n, 2)
        a = rng.uniform(0, 6.3)
        pts = [(x, y)]
        for _ in range(40):
            a += rng.normal(0, 0.3)
            x, y = x + np.cos(a) * 9, y + np.sin(a) * 9
            pts.append((x, y))
        d.line(pts, fill=(70, 68, 62), width=2)
    a = np.asarray(im, float) / 255
    a = a * (1 - 0.55 * np.maximum(joint, cut)[..., None])
    # dirt collects in the joints
    dirt = np.asarray(to_img(np.maximum(joint, cut)).filter(ImageFilter.GaussianBlur(6)), float) / 255
    a = a * (1 - 0.2 * dirt[..., None]) + np.array([0.3, 0.27, 0.2]) * 0.2 * dirt[..., None]
    save(to_img(a), "concrete_yard")
    save(normal_from(1 - np.maximum(joint, cut) * 0.7 + 0.03 * noise, 3.0), "concrete_yard_normal")


def ceiling_tiles():
    n = 512                                        # 2.4 m: 4 x 4 tiles of 600 mm in a white T-bar grid
    yy, xx = np.mgrid[0:n, 0:n]
    noise = fbm((n, n), (64, 16, 4), (1.0, 0.5, 0.3), 471)
    speck = (fbm((n, n), (2, 1), (1, .5), 472) > 0.6) * 0.06
    col = np.array([0.80, 0.79, 0.74]) * (0.95 + 0.05 * noise[..., None] - speck[..., None])
    grid = ((np.mod(xx, n / 4) < 3) | (np.mod(yy, n / 4) < 3)).astype(float)
    stain = smooth(0.25, 0.55, fbm((n, n), (128, 48), (1.0, 0.5), 473))
    col = col * (1 - stain[..., None] * 0.3) + np.array([0.55, 0.45, 0.3]) * stain[..., None] * 0.3
    col = col * (1 - grid[..., None]) + np.array([0.86, 0.86, 0.84]) * grid[..., None]
    save(to_img(col), "ceiling_tiles")
    save(normal_from(1 - grid * 0.5 + 0.04 * noise, 2.0), "ceiling_tiles_normal")


def console_paint():
    n = 512                                        # 1 m: beige enamel, rows of switches and lamps, worn edges
    rng = np.random.default_rng(481)
    noise = fbm((n, n), (128, 32, 8), (1.0, 0.5, 0.25), 482)
    col = np.array([0.66, 0.63, 0.54]) * (0.92 + 0.08 * noise[..., None])
    im = to_img(col)
    d = ImageDraw.Draw(im)
    for row in range(4):
        y = 60 + row * 120
        d.rectangle([20, y - 30, n - 20, y + 30], fill=(150, 146, 132), outline=(90, 88, 80), width=3)
        for k in range(10):
            x = 50 + k * 45
            if rng.random() < 0.5:
                c = [(200, 60, 40), (60, 170, 80), (230, 200, 70), (240, 240, 230)][rng.integers(0, 4)]
                d.ellipse([x - 9, y - 9, x + 9, y + 9], fill=c, outline=(40, 40, 40), width=2)
            else:
                d.rectangle([x - 8, y - 14, x + 8, y + 14], fill=(50, 50, 52))
                d.rectangle([x - 4, y - 12, x + 4, y - 2], fill=(200, 200, 196))
    a = np.asarray(im, float) / 255
    wear = np.clip(fbm((n, n), (64, 16), (1, .5), 483), 0, 1)
    a = a * (1 - 0.12 * wear[..., None])
    save(to_img(a), "console_paint")
    save(normal_from(np.asarray(im.convert("L"), float) / 255, 2.0), "console_paint_normal")


PALETTE = ["red", "blue", "green", "yellow", "black", "white", "grey", "orange",
           "rubber", "chrome", "lamp_red", "lamp_green", "cream", "brown", "teal", "hazard"]
PALETTE_RGB = dict(red=(0.50, 0.08, 0.06), blue=(0.08, 0.20, 0.45), green=(0.10, 0.30, 0.12), yellow=(0.80, 0.62, 0.10),
                   black=(0.04, 0.04, 0.04), white=(0.80, 0.80, 0.77), grey=(0.34, 0.35, 0.36), orange=(0.80, 0.32, 0.06),
                   rubber=(0.05, 0.05, 0.05), chrome=(0.62, 0.63, 0.64), lamp_red=(0.9, 0.12, 0.08),
                   lamp_green=(0.2, 0.8, 0.3), cream=(0.72, 0.68, 0.58), brown=(0.30, 0.20, 0.12),
                   teal=(0.16, 0.36, 0.38), hazard=(0.85, 0.66, 0.05))


def palette():
    n = 64
    a = np.zeros((n, n, 3))
    for k, name in enumerate(PALETTE):
        r, c = divmod(k, 4)
        a[r * 16:(r + 1) * 16, c * 16:(c + 1) * 16] = PALETTE_RGB[name]
    save(to_img(a), "plant_palette")


def baked_tints():
    for src, dst, tint in (("concrete_smooth", "plant_concrete", (1.25, 1.3, 1.34)),
                           ("printed_concrete_weathered", "plant_concrete_stain", (1.08, 1.1, 1.06))):
        a = np.asarray(Image.open(os.path.join(OUT, src + ".png")).convert("RGB"), float) / 255
        save(to_img(a * np.array(tint)), dst)
        Image.open(os.path.join(OUT, src + "_normal.png")).save(os.path.join(OUT, dst + "_normal.png"), optimize=True)


# ------------------------------------------------------------------ the container park (container_park.py)
def weld_mesh():
    """Galvanized weld mesh on alpha, 1 m a repeat: verticals every 50 mm, horizontals every 200 mm (the park's
    fence panels; cards in both windings)."""
    n = 512
    yy, xx = np.mgrid[0:n, 0:n]
    wire = (np.mod(xx, n / 20) < 2.2) | (np.mod(yy, n / 5) < 2.6)
    noise = fbm((n, n), (64, 16), (1.0, 0.5), 501)
    rust = np.clip(fbm((n, n), (32, 8), (1.0, 0.6), 502), 0, 1) * 0.22
    col = np.array([0.58, 0.60, 0.60]) * (0.9 + 0.15 * noise[..., None])
    col = col * (1 - rust[..., None]) + np.array([0.42, 0.24, 0.12]) * rust[..., None]
    a = np.zeros((n, n, 4))
    a[..., :3] = col
    a[..., 3] = wire.astype(float)
    save(to_img(a, "RGBA"), "weld_mesh")


def ewaste_stack():
    """The fronts of stacked old electronics, 1.6 m a repeat: CRT monitors and TVs (cream and grey bezels, dark
    screens), PC towers (drive bays, buttons), keyboards on edge, cable tangles in the gaps."""
    n = 1024
    rng = np.random.default_rng(511)
    im = Image.new("RGB", (n, n), (34, 33, 32))
    d = ImageDraw.Draw(im)
    y = 0
    while y < n:
        h = int(rng.uniform(110, 190))
        x = int(rng.uniform(-40, 0))
        while x < n:
            kind = rng.random()
            if kind < 0.5:                               # a monitor or TV front
                w = int(h * rng.uniform(1.0, 1.35))
                bez = [(206, 198, 176), (168, 166, 160), (120, 118, 116), (60, 60, 62)][rng.integers(0, 4)]
                d.rectangle([x + 3, y + 3, x + w - 3, y + h - 3], fill=bez)
                b = int(w * 0.12)
                d.rounded_rectangle([x + b, y + b, x + w - b, y + h - int(b * 1.6)], radius=10,
                                    fill=tuple(int(v) for v in rng.integers(18, 40, 3)))
                d.rectangle([x + b + 6, y + b + 6, x + b + 26, y + b + 18], fill=(80, 96, 100))
                d.ellipse([x + w - b - 14, y + h - b, x + w - b - 4, y + h - b + 10], fill=(60, 140, 70))
            elif kind < 0.85:                            # a PC tower front
                w = int(h * rng.uniform(0.35, 0.5))
                body = [(196, 190, 170), (150, 148, 144), (52, 52, 54)][rng.integers(0, 3)]
                d.rectangle([x + 3, y + 3, x + w - 3, y + h - 3], fill=body)
                for k in range(3):
                    yy0 = y + 14 + k * 18
                    d.rectangle([x + 8, yy0, x + w - 8, yy0 + 12], fill=tuple(max(0, c - 40) for c in body))
                d.ellipse([x + w // 2 - 6, y + h - 40, x + w // 2 + 6, y + h - 28], fill=(90, 90, 90))
            else:                                        # a gap with cables
                w = int(rng.uniform(30, 80))
                for _ in range(6):
                    pts = [(x + rng.uniform(0, w), y + rng.uniform(0, h)) for _ in range(4)]
                    d.line(pts, fill=tuple(int(v) for v in rng.integers(10, 60, 3)), width=4, joint="curve")
            x += w + int(rng.uniform(0, 6))
        y += h + 4
    a = np.asarray(im, float) / 255
    grime = np.clip(fbm((n, n), (128, 32), (1, .5), 512), 0, 1)
    a = a * (1 - 0.25 * grime[..., None])
    out = to_img(a)
    save(out, "ewaste_stack")
    save(normal_from(np.asarray(out.convert("L"), float) / 255, 3.0), "ewaste_stack_normal")


def recycle_signs():
    """Recycling-park signboards with pictograms only (2 x 4 cells): glass (a bottle), paper (sheets), wood (a
    log), garden (a leaf), metal (a can), rubble (bricks), electronics (a monitor), hazardous (a drop)."""
    n = 256
    A = Image.new("RGB", (4 * n, 2 * n), (200, 200, 200))
    d = ImageDraw.Draw(A)
    cells = [((42, 120, 70), "bottle"), ((40, 84, 150), "paper"), ((120, 80, 46), "log"), ((70, 140, 60), "leaf"),
             ((90, 100, 110), "can"), ((150, 110, 80), "bricks"), ((60, 60, 140), "monitor"), ((210, 170, 40), "drop")]
    for k, (bg, pic) in enumerate(cells):
        r, c = divmod(k, 4)
        x0, y0 = c * n, r * n
        d.rectangle([x0, y0, x0 + n - 1, y0 + n - 1], fill=bg, outline=(236, 236, 230), width=12)
        w = (236, 236, 230)
        cx, cy = x0 + n / 2, y0 + n / 2
        if pic == "bottle":
            d.rounded_rectangle([cx - 30, cy - 40, cx + 30, cy + 80], radius=18, fill=w)
            d.rectangle([cx - 12, cy - 85, cx + 12, cy - 30], fill=w)
        elif pic == "paper":
            for k2 in range(3):
                d.rectangle([cx - 55 + k2 * 14, cy - 70 + k2 * 12, cx + 35 + k2 * 14, cy + 50 + k2 * 12], fill=w,
                            outline=bg, width=4)
        elif pic == "log":
            d.rectangle([cx - 80, cy - 30, cx + 60, cy + 30], fill=w)
            d.ellipse([cx + 35, cy - 30, cx + 95, cy + 30], fill=w, outline=bg, width=6)
            d.ellipse([cx + 55, cy - 12, cx + 75, cy + 12], outline=bg, width=4)
        elif pic == "leaf":
            d.ellipse([cx - 45, cy - 80, cx + 45, cy + 60], fill=w)
            d.line([(cx, cy - 60), (cx, cy + 90)], fill=bg, width=6)
        elif pic == "can":
            d.rounded_rectangle([cx - 40, cy - 70, cx + 40, cy + 75], radius=12, fill=w)
            d.rectangle([cx - 40, cy - 30, cx + 40, cy + 30], fill=bg)
            d.rectangle([cx - 30, cy - 22, cx + 30, cy + 22], fill=w)
        elif pic == "bricks":
            for row in range(3):
                for col in range(3):
                    xx = cx - 85 + col * 58 + (29 if row % 2 else 0)
                    yy = cy - 60 + row * 42
                    d.rectangle([xx, yy, xx + 52, yy + 36], fill=w)
        elif pic == "monitor":
            d.rectangle([cx - 70, cy - 60, cx + 70, cy + 40], fill=w)
            d.rectangle([cx - 54, cy - 46, cx + 54, cy + 26], fill=bg)
            d.rectangle([cx - 20, cy + 40, cx + 20, cy + 62], fill=w)
            d.rectangle([cx - 50, cy + 62, cx + 50, cy + 74], fill=w)
        elif pic == "drop":
            d.polygon([(cx, cy - 85), (cx + 55, cy + 15), (cx - 55, cy + 15)], fill=(30, 30, 30))
            d.ellipse([cx - 56, cy - 30, cx + 56, cy + 82], fill=(30, 30, 30))
    a = np.asarray(A, float) / 255
    noise = fbm((2 * n, 4 * n), (64, 16), (1.0, 0.5), 521)
    a = a * (0.92 + 0.08 * noise[..., None])
    save(to_img(a), "recycle_signs")


def main():
    os.makedirs(OUT, exist_ok=True)
    palette()
    baked_tints()
    decals()
    weeds()
    grating()
    steel_painted()
    egg_plates()
    mimic_panel()
    signs()
    water_scum()
    concrete_yard()
    ceiling_tiles()
    console_paint()
    weld_mesh()
    ewaste_stack()
    recycle_signs()


if __name__ == "__main__":
    main()
