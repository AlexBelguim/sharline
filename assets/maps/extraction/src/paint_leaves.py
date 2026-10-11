"""Per-species leaf cards for the extraction map's trees and shrubs, painted procedurally (system Python: numpy,
scipy, Pillow).

    python paint_leaves.py

Writes game/assets/maps/extraction/textures/tree_leaves.png (2048 x 2048, 4 x 4 cells of 512 px, sRGB, straight
alpha, every transparent texel filled with the nearest leaf colour) and tree_leaves_normal.png (linear, OpenGL
convention), plus a preview on grey in ../renders/tree_leaves_atlas.jpg. The hedge-card sheet
(game/assets/textures/foliage/hedge_cards.png) stays for hedges and bushes; trees get their own leaves in the same
painted style (soft flat shapes, a dark inner mass, lighter leaves on top, a light top and a darker base) and close
to the Showhome palette. Each cell is a cluster of leaves on a twig:

    0-2   oak       lobed leaves, dark green
    3-4   birch     small yellow-green triangular leaves on hanging twigs
    5-6   poplar    rounded glossy mid-green leaves, some turned to show their silvery underside
    7-9   pine      needle tufts
    10-11 apple     ovate mid-green leaves; 12: the same with apples and a few blossoms
    13    hawthorn  small, deeply lobed dark leaves with a few red haws
    14-15 hazel     round toothed leaves, fresh green

The cell layout matches foliage.rs's 4 x 4 card grid (build_tree_kit.py hedge_cell), so the same UV code serves
both sheets. The normal map is build_atlas.py's (a dome from each card's alpha plus fine relief).
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
OUT = os.path.join(ROOT, "game", "assets", "maps", "extraction", "textures")
sys.path.insert(0, os.path.join(ROOT, "assets", "fx", "foliage"))
from build_atlas import bleed, normal_map, preview, save_rgba  # noqa: E402

CELL = 512
SS = 2                      # supersampling
S = CELL * SS

# species: (leaf colour sRGB, highlight, shade, leaf count range, leaf length px at 512, shape, extra)
SPECIES = {
    "oak": dict(base=(74, 94, 40), light=(112, 132, 58), dark=(38, 52, 24), n=(13, 17), length=(120, 160),
                width=0.55, shape="oak", twig=(70, 58, 44)),
    "birch": dict(base=(128, 148, 58), light=(170, 182, 82), dark=(68, 84, 34), n=(30, 40), length=(52, 72),
                  width=0.75, shape="birch", twig=(80, 64, 50), hang=True),
    "poplar": dict(base=(92, 120, 54), light=(150, 172, 96), dark=(46, 66, 30), n=(15, 20), length=(95, 125),
                   width=0.85, shape="poplar", twig=(84, 76, 60), under=(152, 166, 142)),
    "pine": dict(base=(50, 76, 50), light=(86, 112, 72), dark=(26, 42, 30), n=(9, 12), length=(70, 110),
                 width=0.0, shape="needles", twig=(92, 62, 40)),
    "apple": dict(base=(88, 116, 50), light=(132, 156, 74), dark=(44, 62, 28), n=(14, 18), length=(95, 125),
                  width=0.48, shape="ovate", twig=(78, 62, 48)),
    "hawthorn": dict(base=(66, 88, 40), light=(102, 124, 56), dark=(32, 46, 22), n=(30, 40), length=(50, 68),
                     width=0.8, shape="hawthorn", twig=(66, 52, 40), berries=(150, 34, 30)),
    "hazel": dict(base=(104, 128, 52), light=(146, 166, 80), dark=(52, 70, 28), n=(11, 15), length=(115, 150),
                  width=0.85, shape="hazel", twig=(96, 74, 52)),
}
CELLS = ["oak", "oak", "oak", "birch", "birch", "poplar", "poplar", "pine", "pine", "pine", "apple", "apple",
         "apple_fruit", "hawthorn", "hazel", "hazel"]


def half_width(shape, t, r):
    """Leaf half-width (share of the leaf length) along its axis t in 0..1 (0 = stalk end)."""
    if shape == "oak":
        lobes = 0.62 + 0.38 * np.abs(np.sin(t * math.pi * 4.5 + r))
        return 0.30 * np.sin(math.pi * np.clip(t, 0, 1)) ** 0.7 * lobes * (0.6 + 0.4 * t)
    if shape == "birch":          # deltoid: wide near the base, a long point
        return 0.42 * (np.clip(t, 0, 1) ** 0.45) * (1 - np.clip(t, 0, 1)) ** 1.15 * 1.9
    if shape == "poplar":
        return 0.48 * np.sin(math.pi * np.clip(t, 0, 1) ** 0.8) ** 0.75
    if shape == "ovate":
        return 0.26 * np.sin(math.pi * np.clip(t, 0, 1) ** 0.85)
    if shape == "hawthorn":       # three deep lobes
        lobes = 0.35 + 0.65 * np.abs(np.sin(t * math.pi * 2.5 + 0.3))
        return 0.42 * np.sin(math.pi * np.clip(t, 0, 1)) ** 0.6 * lobes
    if shape == "hazel":          # round with a short point
        return 0.46 * np.sin(math.pi * np.clip(t, 0, 1) ** 0.75) ** 0.55
    return 0.3 * np.sin(math.pi * t)


def leaf_polygon(shape, length, rng, teeth):
    """Outline points of a leaf along +x (stalk at the origin), in px."""
    t = np.linspace(0.0, 1.0, 48)
    ph = rng.uniform(0, 6.28)
    w = half_width(shape, t, ph) * length
    if teeth:
        w = w * (1.0 + 0.06 * np.sign(np.sin(t * 60 + ph)))
    top = np.column_stack([t * length, w])
    bot = np.column_stack([t * length, -w * rng.uniform(0.85, 1.0)])[::-1]
    return np.vstack([top, bot])


def mix(a, b, k):
    return tuple(int(round(a[i] + (b[i] - a[i]) * k)) for i in range(3))


def paint_leaf(d, pos, ang, length, sp, rng, depth, underside=False):
    """One leaf in three painted layers: a dark rim, the body, and a lit inner patch shifted toward the light
    (up-left), with a midrib stroke; deeper leaves are darker."""
    shape = sp["shape"]
    poly = leaf_polygon(shape, length, rng, shape in ("birch", "hazel", "hawthorn"))
    c, s = math.cos(ang), math.sin(ang)
    R = np.array([[c, -s], [s, c]])
    value = rng.uniform(0.9, 1.1) * (0.62 + 0.38 * depth)
    base = sp["under"] if underside else sp["base"]
    body = tuple(int(min(255, v * value)) for v in base)
    rim = mix(body, sp["dark"], 0.55)
    lit = mix(body, (200, 210, 190) if underside else sp["light"], 0.35 + 0.45 * depth)
    centre = np.array([length * 0.5, 0.0])
    for layer, (scale, col, shift) in enumerate(((1.0, rim, 0.0), (0.86, body, 0.0), (0.55, lit, 0.12))):
        q = (poly - centre) * scale + centre
        P = q @ R.T + pos + np.array([-1.0, -1.0]) * shift * length
        d.polygon([tuple(v) for v in P], fill=col)
    rib_end = np.array([length * 0.9, 0.0]) @ R.T + pos
    d.line([tuple(pos), tuple(rib_end)], fill=mix(body, sp["dark"], 0.35), width=max(2, int(length * 0.03)))


def paint_tuft(d, pos, ang, length, sp, rng, depth):
    """A pine needle tuft seen from above: a short twig with needles fanning out along it and a brush at the tip."""
    c, s = math.cos(ang), math.sin(ang)
    end = pos + np.array([c, s]) * length
    for t in np.linspace(0.0, 1.0, 16):
        p = pos + (end - pos) * t
        for side in (-1, 1):
            a2 = ang + side * rng.uniform(0.45, 1.05)
            nl = rng.uniform(40, 64) * (1.0 - 0.3 * t)
            k = rng.uniform(0.0, 1.0) * (0.45 + 0.55 * depth)
            col = mix(sp["dark"], sp["light"], 0.15 + 0.75 * k)
            q = p + np.array([math.cos(a2), math.sin(a2)]) * nl
            d.line([tuple(p), tuple(q)], fill=col, width=7)
    for _ in range(16):
        a2 = ang + rng.uniform(-1.0, 1.0)
        q = end + np.array([math.cos(a2), math.sin(a2)]) * rng.uniform(36, 60)
        d.line([tuple(end), tuple(q)], fill=mix(sp["base"], sp["light"], rng.uniform(0.35, 1.0) * depth), width=7)


LEAF_COUNT = dict(oak=(24, 30), birch=(60, 74), poplar=(26, 32), pine=(30, 36), apple=(26, 32), hawthorn=(70, 86),
                  hazel=(18, 24))


def cell_image(kind, seed):
    rng = np.random.default_rng(seed)
    fruit = kind == "apple_fruit"
    name = "apple" if fruit else kind
    sp = SPECIES[name]
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    c = np.array([S / 2, S / 2])
    radius = S * 0.36
    # the dark inner mass (leaves deep in the cluster), soft-edged, as the hedge cards have
    mass = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    md = ImageDraw.Draw(mass)
    if name == "pine":          # the inner mass is dark needles too
        for _ in range(40):
            a = rng.uniform(-math.pi, math.pi)
            q = c + rng.normal(0, radius * 0.25, 2)
            paint_tuft(md, q, a, rng.uniform(50, 80) * SS, dict(sp, light=sp["base"]), rng, 0.2)
    else:
        for _ in range(12):
            q = c + rng.normal(0, radius * 0.16, 2)
            rr = radius * rng.uniform(0.24, 0.34)
            md.ellipse([q[0] - rr, q[1] - rr * 0.9, q[0] + rr, q[1] + rr * 0.9],
                       fill=mix(sp["dark"], sp["base"], 0.2) + (255,))
    im.alpha_composite(mass.filter(ImageFilter.GaussianBlur(SS * (1.0 if name == "pine" else 3.0))))
    d = ImageDraw.Draw(im)
    # short twigs from the middle out (mostly hidden under the leaves)
    for _ in range(5):
        a = rng.uniform(-math.pi, math.pi)
        tip = c + np.array([math.cos(a), math.sin(a)]) * radius * rng.uniform(0.6, 0.95)
        d.line([tuple(c + rng.normal(0, 6, 2)), tuple(tip)], fill=sp["twig"] + (255,), width=int(SS * 2.5))
    n = int(rng.integers(*LEAF_COUNT[name]))
    items = []
    for k in range(n):
        rr = radius * math.sqrt(rng.uniform(0.0, 1.0)) * 1.05
        a = rng.uniform(-math.pi, math.pi)
        at = c + np.array([math.cos(a), math.sin(a)]) * rr
        ang = a + rng.normal(0, 0.6) if rr > radius * 0.2 else rng.uniform(-math.pi, math.pi)
        if sp.get("hang"):
            ang = math.pi / 2 + rng.normal(0, 0.5)             # birch leaves hang from their twigs
        L = rng.uniform(*sp["length"]) * SS
        at = at - np.array([math.cos(ang), math.sin(ang)]) * L * 0.35   # the leaf grows out from the point
        items.append((rng.uniform(0.0, 1.0), at, ang, L))
    items.sort(key=lambda it: it[0])
    for depth, at, ang, L in items:
        if name == "pine":
            paint_tuft(d, at, ang, L * 1.05, sp, rng, 0.35 + 0.65 * depth)
        else:
            under = "under" in sp and rng.random() < 0.28
            paint_leaf(d, at, ang, L, sp, rng, 0.35 + 0.65 * depth, underside=under)
    if fruit:
        for _ in range(int(rng.integers(4, 7))):              # apples
            q = c + rng.normal(0, radius * 0.35, 2)
            rr = rng.uniform(26, 34) * SS / 2
            d.ellipse([q[0] - rr, q[1] - rr, q[0] + rr, q[1] + rr], fill=(150, 42, 32, 255))
            d.ellipse([q[0] - rr * 0.65, q[1] - rr * 0.75, q[0] + rr * 0.05, q[1] - rr * 0.05], fill=(204, 92, 62, 255))
        for _ in range(int(rng.integers(3, 6))):              # a few late blossoms
            q = c + rng.normal(0, radius * 0.45, 2)
            for p in range(5):
                a = p * 2 * math.pi / 5
                pq = q + np.array([math.cos(a), math.sin(a)]) * 12 * SS / 2
                d.ellipse([pq[0] - 9, pq[1] - 9, pq[0] + 9, pq[1] + 9], fill=(236, 220, 222, 255))
            d.ellipse([q[0] - 5, q[1] - 5, q[0] + 5, q[1] + 5], fill=(214, 186, 92, 255))
    if "berries" in sp:
        for _ in range(int(rng.integers(8, 14))):
            q = c + rng.normal(0, radius * 0.4, 2)
            rr = rng.uniform(8, 12) * SS / 2
            d.ellipse([q[0] - rr, q[1] - rr, q[0] + rr, q[1] + rr], fill=sp["berries"] + (255,))
    im = im.filter(ImageFilter.GaussianBlur(SS * 0.7))
    # down to the cell, premultiplied so edges keep their colour
    a = np.asarray(im, float) / 255.0
    a[..., :3] *= a[..., 3:4]
    small = Image.fromarray((a * 255).astype(np.uint8), "RGBA").resize((CELL, CELL), Image.LANCZOS)
    p = np.asarray(small, float) / 255.0
    al = p[..., 3:4]
    p[..., :3] = np.where(al > 1e-4, p[..., :3] / np.maximum(al, 1e-4), 0.0)
    p[..., 3] = np.clip((p[..., 3] - 0.15) / 0.6, 0.0, 1.0)
    return p


def main():
    atlas = np.zeros((4 * CELL, 4 * CELL, 4))
    for i, kind in enumerate(CELLS):
        cx, cy = i % 4, i // 4
        atlas[cy * CELL:(cy + 1) * CELL, cx * CELL:(cx + 1) * CELL] = cell_image(kind, 700 + i * 13)
    atlas = bleed(atlas)
    os.makedirs(OUT, exist_ok=True)
    save_rgba(os.path.join(OUT, "tree_leaves.png"), atlas)
    save_rgba(os.path.join(OUT, "tree_leaves_normal.png"), normal_map(atlas))
    prev = os.path.join(HERE, "..", "renders", "tree_leaves_atlas.png")
    preview(prev, atlas)
    Image.open(prev).convert("RGB").resize((1024, 1024), Image.LANCZOS).save(prev[:-4] + ".jpg", quality=88)
    os.remove(prev)
    print("tree_leaves.png, tree_leaves_normal.png")


if __name__ == "__main__":
    main()
