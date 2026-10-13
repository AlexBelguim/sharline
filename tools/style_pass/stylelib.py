"""Shared colour maths for the texture style pass (DIRECTION_LOG 31): OKLab conversions, the style metrics
(MEASURE.md) and the vibrant grade (grade.py). numpy + OpenCV only, no GPU.

Every filter wraps around the image edges, so a tiling texture still tiles after the grade.
"""
import math

import cv2
import numpy as np
from PIL import Image

# ---------------------------------------------------------------------------------------------- colour


def srgb_to_linear(c):
    c = np.asarray(c, np.float32)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4).astype(np.float32)


def linear_to_srgb(c):
    c = np.clip(np.asarray(c, np.float32), 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055).astype(np.float32)


_M1 = np.array([[0.4122214708, 0.5363325363, 0.0514459929],
                [0.2119034982, 0.6806995451, 0.1073969566],
                [0.0883024619, 0.2817188376, 0.6299787005]], np.float32)
_M2 = np.array([[0.2104542553, 0.7936177850, -0.0040720468],
                [1.9779984951, -2.4285922050, 0.4505937099],
                [0.0259040371, 0.7827717662, -0.8086757660]], np.float32)
_M1I = np.linalg.inv(_M1).astype(np.float32)
_M2I = np.linalg.inv(_M2).astype(np.float32)


def linear_to_oklab(rgb):
    lms = rgb @ _M1.T
    lms = np.cbrt(np.maximum(lms, 0.0))
    return (lms @ _M2.T).astype(np.float32)


def oklab_to_linear(lab):
    lms = lab @ _M2I.T
    return ((lms ** 3) @ _M1I.T).astype(np.float32)


def srgb_to_oklab(srgb):
    return linear_to_oklab(srgb_to_linear(srgb))


def oklab_to_srgb(lab):
    return linear_to_srgb(fit_gamut(lab))


def fit_gamut(lab, iters=10):
    """Linear RGB of `lab`, with the chroma of out-of-gamut pixels pulled in (hue and lightness kept)."""
    rgb = oklab_to_linear(lab)
    bad = np.any((rgb < -1e-4) | (rgb > 1 + 1e-4), axis=-1)
    if not bad.any():
        return np.clip(rgb, 0, 1)
    sub = lab[bad].copy()
    sub[:, 0] = np.clip(sub[:, 0], 0.0, 1.0)
    lo = np.zeros(len(sub), np.float32)
    hi = np.ones(len(sub), np.float32)
    for _ in range(iters):
        mid = (lo + hi) * 0.5
        t = sub.copy()
        t[:, 1:] *= mid[:, None]
        r = oklab_to_linear(t)
        ok = np.all((r >= -1e-4) & (r <= 1 + 1e-4), axis=-1)
        lo = np.where(ok, mid, lo)
        hi = np.where(ok, hi, mid)
    sub[:, 1:] *= lo[:, None]
    rgb[bad] = oklab_to_linear(sub)
    return np.clip(rgb, 0, 1)


# ---------------------------------------------------------------------------------------------- io


def load(path, max_side=None):
    """sRGB float32 (H, W, 3) in 0..1 and the alpha (H, W) or None."""
    im = Image.open(path)
    alpha = None
    if im.mode in ('RGBA', 'LA') or (im.mode == 'P' and 'transparency' in im.info):
        im = im.convert('RGBA')
        a = np.asarray(im, np.float32) / 255.0
        rgb, alpha = a[..., :3], a[..., 3]
    else:
        rgb = np.asarray(im.convert('RGB'), np.float32) / 255.0
    if max_side and max(rgb.shape[:2]) > max_side:
        s = max_side / max(rgb.shape[:2])
        size = (max(1, round(rgb.shape[1] * s)), max(1, round(rgb.shape[0] * s)))
        rgb = cv2.resize(rgb, size, interpolation=cv2.INTER_AREA)
        if alpha is not None:
            alpha = cv2.resize(alpha, size, interpolation=cv2.INTER_AREA)
    return rgb, alpha


# ---------------------------------------------------------------------------------------------- filters


def _pad(img, m):
    pad = ((m, m), (m, m)) + ((0, 0),) * (img.ndim - 2)
    return np.pad(img, pad, mode='wrap')


def gauss(img, sigma):
    """Gaussian blur that wraps around (tiling)."""
    if sigma <= 0:
        return img
    m = int(math.ceil(sigma * 3)) + 1
    m = min(m, min(img.shape[:2]))
    p = _pad(img, m)
    out = cv2.GaussianBlur(p, (0, 0), sigmaX=sigma, sigmaY=sigma, borderType=cv2.BORDER_REFLECT)
    return out[m:-m, m:-m]


def bilateral(img, sigma_space, sigma_color):
    """Edge-preserving smoothing (wrapping): the base layer keeps the strong edges (joints, seams, bricks)."""
    m = int(math.ceil(sigma_space * 2.5)) + 1
    p = _pad(img.astype(np.float32), m)
    d = 2 * m + 1
    out = cv2.bilateralFilter(p, d, sigma_color, sigma_space, borderType=cv2.BORDER_REFLECT)
    return out[m:-m, m:-m]


# ---------------------------------------------------------------------------------------------- metrics


def hsv_sat(srgb):
    mx = srgb.max(-1)
    mn = srgb.min(-1)
    return np.where(mx > 1e-4, (mx - mn) / np.maximum(mx, 1e-4), 0.0)


def metrics(srgb, alpha=None):
    """The style numbers of one image (albedo or concept frame), measured at <= 1024 px.

    sat      mean HSV saturation
    chroma   OKLCh chroma (x100): mean and 90th percentile
    L        OKLab lightness (x100): 5 / 50 / 95 percentiles, and its standard deviation (global contrast)
    hue_sd   chroma-weighted circular standard deviation of hue (degrees): how many hues
    hue_bins number of 30-degree hue bins holding >= 8 % of the chroma
    fine     fine-detail energy: std of L minus its 1.5 px blur (x100) — grain, photo noise
    mid      std of the 1.5 px blur minus the 6 px blur (x100) — shape detail (joints, seams)
    macro    std of the 24 px blur (x100) — large stains, blotches, grime patches
    cnoise   chroma noise: std of (a, b) minus their 2 px blur (x100)
    """
    lab = srgb_to_oklab(srgb)
    w = None
    if alpha is not None:
        w = alpha > 0.5
        if w.sum() < 64:
            w = None
    L, a, b = lab[..., 0], lab[..., 1], lab[..., 2]
    C = np.hypot(a, b)
    h = np.arctan2(b, a)
    sel = (lambda x: x[w]) if w is not None else (lambda x: x.ravel())
    Ls, Cs, hs = sel(L), sel(C), sel(h)
    S = sel(hsv_sat(srgb))
    cw = Cs + 1e-6
    R = np.hypot((cw * np.cos(hs)).sum(), (cw * np.sin(hs)).sum()) / cw.sum()
    hue_sd = math.degrees(math.sqrt(max(0.0, -2 * math.log(max(R, 1e-9)))))
    hist, _ = np.histogram(np.degrees(hs) % 360, bins=12, range=(0, 360), weights=Cs)
    hist = hist / max(hist.sum(), 1e-9)
    b1 = gauss(L, 1.5)
    b6 = gauss(L, 6.0)
    b24 = gauss(L, 24.0)
    ab = lab[..., 1:]
    cn = ab - gauss(ab, 2.0)
    return dict(
        sat=float(S.mean()),
        chroma=float(Cs.mean() * 100),
        chroma_p90=float(np.percentile(Cs, 90) * 100),
        L5=float(np.percentile(Ls, 5) * 100),
        L50=float(np.percentile(Ls, 50) * 100),
        L95=float(np.percentile(Ls, 95) * 100),
        Lsd=float(Ls.std() * 100),
        hue_sd=hue_sd,
        hue_bins=int((hist >= 0.08).sum()),
        fine=float(sel(L - b1).std() * 100),
        mid=float(sel(b1 - b6).std() * 100),
        macro=float(sel(b24).std() * 100),
        cnoise=float(np.sqrt((sel(cn[..., 0]) ** 2 + sel(cn[..., 1]) ** 2).mean()) * 100),
    )


KEYS = ['sat', 'chroma', 'chroma_p90', 'L5', 'L50', 'L95', 'Lsd', 'hue_sd', 'hue_bins', 'fine', 'mid', 'macro',
        'cnoise']


def summary(rows):
    """Median of each metric over a set."""
    return {k: float(np.median([r[k] for r in rows])) for k in KEYS} if rows else {}
