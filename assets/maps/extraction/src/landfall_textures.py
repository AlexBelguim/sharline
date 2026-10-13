"""Landfall Valley's finish textures (DIRECTION_LOG 40) from the picked Krea2 sources (gen_landfall_textures.py):

    python landfall_textures.py

Writes new files only (no existing texture is replaced): the VIBRANT copy into
game/assets/maps/extraction/textures_vibrant/<name>.png as generated (graded), the ORIGINAL style's into textures/
(quieter: less saturation, a little darker), and the shared normal maps into textures/<name>_normal.png.

- surfaces (terrain families, wrap both ways): lf_stubble (a harvested wheat field, rows along V like wheat_rows);
- strips (path ribbons: U runs across the path, 0 to 1 over its width plus a fringe each side; they wrap along V
  only; the alpha is a ragged edge that the kit's MASK cuts, so the terrain's grass shows between the tufts):
  lf_path_strip (trodden earth footpaths), lf_lane_strip (a farm track's two ruts: the grass between them is the
  terrain's own), lf_gravel_strip (crushed gravel lanes), lf_mud_strip (the river's wet margin at the water);
- cards (alpha cut out of the white backdrop, wrap along U): lf_maize_card (a row of maize, feet on the bottom
  edge), lf_reeds_card (a reed belt).

Every wrap is a minimum-error cut (the fjord's seamless(), image quilting's boundary), never a mirror.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "assets", "maps", "fjord_range", "src"))
from process_textures import _wrap_x, flatten, normal_map, seamless  # noqa: E402

SRC = os.path.join(HERE, "..", "_work", "landfall_src")
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
TEX = os.path.join(GAME, "textures")
VIB = os.path.join(GAME, "textures_vibrant")

# the picked sources (gen_landfall_textures.py seeds)
PICK = dict(stubble="stubble@442", bank_mud="bank_mud@431", path_dirt="path_dirt@401", track_lane="track_lane@413",
            gravel_track="gravel_track@421", maize_card="maize_card@451", reeds_card="reeds_card@461")
# the ORIGINAL style's copy: saturation and brightness factors against the vibrant one
ORIGINAL = (0.78, 0.92)


def load(key):
    path = os.path.join(SRC, PICK[key] + ".png")
    if not os.path.exists(path):
        return None
    return np.asarray(Image.open(path).convert("RGB"), np.float32) / 255.0


def sat(a, s, v=1.0):
    grey = a[..., :3].mean(axis=2, keepdims=True)
    out = a.copy()
    out[..., :3] = np.clip((grey + (a[..., :3] - grey) * s) * v, 0, 1)
    return out


def img(a):
    return Image.fromarray(np.uint8(np.clip(a, 0, 1) * 255 + 0.5))


def save(name, a, strength=None, size=None):
    """The vibrant copy, the original-style copy and (strength) the shared normal map."""
    v = img(a)
    if size:
        v = v.resize(size, Image.LANCZOS)
    v.save(os.path.join(VIB, name + ".png"))
    o = img(sat(np.asarray(v, np.float32) / 255.0, *ORIGINAL))
    o.save(os.path.join(TEX, name + ".png"))
    if strength:
        normal_map(v.convert("RGB"), strength).save(os.path.join(TEX, name + "_normal.png"))
    print("wrote", name, v.size)


def bleed(rgb, alpha, sigma=6.0):
    """Colour under the transparent pixels from the opaque ones nearby (normalised blur), so the mips' edges do not
    pick up the white backdrop."""
    w = (alpha > 0.5).astype(np.float32)
    num = np.stack([np.asarray(img(rgb[..., k] * w).filter(ImageFilter.GaussianBlur(sigma)), np.float32) / 255.0
                    for k in range(3)], axis=2)
    den = np.asarray(img(w).filter(ImageFilter.GaussianBlur(sigma)), np.float32)[..., None] / 255.0
    fill = num / np.maximum(den, 1e-3)
    return np.where(w[..., None] > 0, rgb, np.clip(fill, 0, 1))


def seamless_soft(a, frac=0.16, feather=18.0):
    """seamless() with a wide feather: crop rows drift a little in a generated image, and where the cut meets a
    row off its line a hard cut shows as a break every repeat; a soft one blends it."""
    b = _wrap_x(a, int(a.shape[1] * frac), feather)
    c = _wrap_x(np.transpose(b, (1, 0, 2)), int(b.shape[0] * frac), feather)
    return np.transpose(c, (1, 0, 2))


def straighten(a, reach=48, smooth=31):
    """Rows that run down the image (crop rows) made straight: each scanline is shifted by its best match to the
    middle band (a smoothed offset), then the shifted margins are cropped. Straight rows meet themselves across the
    V wrap, so the cut there shows no step."""
    h, w = a.shape[:2]
    lum = a[..., :3].mean(axis=2)
    lum = lum - lum.mean(axis=1, keepdims=True)
    ref = lum[h // 2 - 16:h // 2 + 16].mean(axis=0)
    shifts = np.zeros(h)
    core = slice(reach, w - reach)
    for y in range(h):
        best = max(range(-reach, reach + 1), key=lambda d: float(np.dot(lum[y, reach + d:w - reach + d], ref[core])))
        shifts[y] = best
    k = np.exp(-0.5 * (np.arange(-smooth, smooth + 1) / (smooth / 2.5)) ** 2)
    shifts = np.convolve(np.pad(shifts, smooth, mode="edge"), k / k.sum(), mode="same")[smooth:-smooth]
    x = np.arange(reach, w - reach)
    out = np.empty((h, w - 2 * reach, a.shape[2]), np.float32)
    for y in range(h):
        for c in range(a.shape[2]):
            out[y, :, c] = np.interp(x + shifts[y], np.arange(w), a[y, :, c])
    return out


def wrap_v(a, frac=0.14):
    """Wrap along V (rows) only: the minimum-error cut across the image's height."""
    t = np.transpose(a, (1, 0, 2))
    return np.transpose(_wrap_x(t, int(t.shape[1] * frac)), (1, 0, 2))


def noise_1d(n, rng, octaves=((6, 1.0), (17, 0.5), (41, 0.25))):
    """A periodic 1-D noise of n samples in [0, 1] (sums of random phases), so a strip's ragged edge wraps too."""
    x = np.arange(n) / n
    out = np.zeros(n)
    for f, amp in octaves:
        for _ in range(3):
            k = int(rng.integers(max(1, f // 2), f + 1))
            out += amp * np.sin(2 * np.pi * (k * x + rng.random()))
    out -= out.min()
    return out / max(out.max(), 1e-6)


# ------------------------------------------------------------------ the textures
def surfaces():
    a = load("stubble")
    if a is not None:
        a = straighten(np.asarray(img(a).resize((1200, 1200), Image.LANCZOS), np.float32) / 255.0)
        # the middle half (its rows the straightest), stretched along the rows back to square
        a = a[300:900]
        a = np.asarray(img(a).resize((a.shape[1], a.shape[1]), Image.LANCZOS), np.float32) / 255.0
        a = seamless_soft(flatten(sat(a, 0.92, 0.98), 0.45, 180), feather=10.0)
        save("lf_stubble", a, strength=1.6, size=(1024, 1024))


def strip(a, rng, core, fringe, earth=None, out=(512, 1024)):
    """An RGBA strip: `a` wrapped along V and fitted to `out`; alpha 1 over the core (U in [fringe, 1 - fringe]),
    a ragged edge through the fringe (a periodic noise per side, so the edge wraps), times the `earth` mask when
    given (where the source shows earth, not its own grass)."""
    if earth is not None:                       # one cut for both: the mask stays on its ruts
        a = np.concatenate([a, earth[..., None]], axis=2)
    a = wrap_v(a)
    if earth is not None:                       # resized apart (an RGBA resize premultiplies)
        earth = np.asarray(img(a[..., 3]).resize(out, Image.LANCZOS), np.float32) / 255.0
        a = a[..., :3]
    a = np.asarray(img(a).resize(out, Image.LANCZOS), np.float32) / 255.0
    h, w = a.shape[:2]
    u = (np.arange(w) + 0.5) / w
    left = fringe * (0.15 + 0.85 * noise_1d(h, rng))
    right = fringe * (0.15 + 0.85 * noise_1d(h, rng))
    tufts = noise_1d(h, rng, octaves=((60, 1.0), (140, 0.6)))
    edge_l = left[:, None] + 0.25 * fringe * (tufts[:, None] > 0.7)
    edge_r = right[:, None] + 0.25 * fringe * (tufts[::-1, None] > 0.7)
    alpha = ((u[None, :] > edge_l) & (u[None, :] < 1.0 - edge_r)).astype(np.float32)
    if earth is not None:
        alpha = alpha * (earth > 0.5)
    alpha = np.asarray(img(alpha).filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255.0
    rgb = bleed(a, alpha, 4.0)
    # the edge darkens a little where it meets the grass (trodden soil, a shadow under the tufts)
    shade = 1.0 - 0.18 * np.clip(1.0 - np.minimum(u[None, :] - edge_l, 1.0 - edge_r - u[None, :]) / (0.5 * fringe), 0, 1)
    rgb = rgb * shade[..., None]
    return np.concatenate([rgb, alpha[..., None]], axis=2)


def strips():
    rng = np.random.default_rng(40)
    a = load("path_dirt")
    if a is not None:
        a = flatten(sat(a, 1.0, 1.02), 0.4, 160)
        save("lf_path_strip", strip(a[:, 140:-140], rng, 0.64, 0.18))
    a = load("gravel_track")
    if a is not None:
        # wrapped both ways and laid twice across, four times along: stones of a few centimetres on a 4.5 m strip
        a = seamless(flatten(sat(a, 1.0, 1.03), 0.4, 160))
        a = np.tile(a, (4, 2, 1))
        save("lf_gravel_strip", strip(a, rng, 0.8, 0.1))
    a = load("bank_mud")
    if a is not None:
        # the river's wet margin at the water (dress.shore()): wrapped both ways, laid twice along, a wide ragged edge
        a = seamless(flatten(sat(a, 1.05, 1.06), 0.5, 160))
        save("lf_mud_strip", strip(np.tile(a, (2, 1, 1)), rng, 0.6, 0.24))
    a = load("track_lane")
    if a is not None:
        # the ruts: earth is warm and not green; crop round the two ruts (columns that are mostly earth)
        r, g_, b = a[..., 0], a[..., 1], a[..., 2]
        earth = ((r > g_ * 0.98) & (r > b * 1.15)).astype(np.float32)
        earth = np.asarray(img(earth).filter(ImageFilter.GaussianBlur(2.0)), np.float32) / 255.0
        cols = earth.mean(axis=0)
        on = np.flatnonzero(cols > 0.35)
        if len(on) >= 2:
            pad = int((on[-1] - on[0]) * 0.22)
            x0, x1 = max(0, on[0] - pad), min(a.shape[1], on[-1] + pad)
        else:
            x0, x1 = a.shape[1] // 5, a.shape[1] * 4 // 5
        print("track_lane ruts span columns", x0, x1)
        save("lf_lane_strip", strip(flatten(a[:, x0:x1], 0.3, 160), rng, 0.9, 0.06, earth=earth[:, x0:x1]))


def card(key, name, out, lift=1.0, gamma=1.0):
    """`lift`, `gamma`: brighter cards (a card row stands in its neighbour's shadow most of the day, and the source's
    stalks are painted in deep shade)."""
    a = load(key)
    if a is None:
        return
    lo = a.min(axis=2)
    spread = a.max(axis=2) - lo
    alpha = np.clip((0.9 - lo) / 0.12 + spread * 2.0, 0, 1)            # the white backdrop out
    alpha = np.asarray(img(alpha).filter(ImageFilter.MedianFilter(3)), np.float32) / 255.0
    a = np.clip(a ** gamma * lift, 0, 1)                               # (after the key: the backdrop stays out)
    rgb = bleed(a, alpha, 6.0)
    rgba = np.concatenate([rgb, alpha[..., None]], axis=2)
    rgba = _wrap_x(rgba, int(rgba.shape[1] * 0.12))                   # the row wraps along U
    # colour and alpha resized apart (an RGBA resize premultiplies: the backdrop's colour would go black)
    rgb = np.asarray(img(rgba[..., :3]).resize(out, Image.LANCZOS), np.float32) / 255.0
    alpha = np.asarray(img(rgba[..., 3]).resize(out, Image.LANCZOS), np.float32) / 255.0
    alpha[-2:] = alpha[-3:-2]                                          # the feet reach the bottom edge
    rgb = bleed(rgb, alpha, 3.0)
    save(name, np.concatenate([rgb, alpha[..., None]], axis=2))


def main():
    os.makedirs(VIB, exist_ok=True)
    surfaces()
    strips()
    card("maize_card", "lf_maize_card", (1024, 512), lift=1.18, gamma=0.8)
    card("reeds_card", "lf_reeds_card", (1024, 512), lift=1.1, gamma=0.9)


if __name__ == "__main__":
    main()
