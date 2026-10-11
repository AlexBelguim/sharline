"""Body-paint colour variants of a baked TRELLIS vehicle texture (plain Python 3 with numpy + Pillow, no GPU).

  python assets/props/vehicles/_trellis/recolour.py <basecolor.jpg> <out_dir> <spec.json>

spec.json: {"body": {"hue": [lo, hi], "sat_min": s, "val": [lo, hi]},          # what counts as body paint (HSV, 0-1)
            ("sat_soft": the width of the saturation ramp, default 0.04; a near-neutral cream needs a narrow one)
            "roof": {...} (optional, same keys; only used by variants that set "roof"),
            "variants": {"clay": {"body": [r, g, b]}, "cream": {"body": [...], "roof": [...]}, ...}}   # sRGB 0-255

Only the masked paint changes: glass, cladding, light bar, tyres and the bake padding outside the masks keep their
pixels. Each masked pixel keeps its shading (its luminance relative to the median of its mask), so painted wear and
panel lines survive. The mask edge is soft (a 2 px feather plus a hue falloff), so there is no hard seam at the
boundary between paint and trim. Writes <out_dir>/<name>.jpg per variant and <out_dir>/masks.png for a check.
"""
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter


def to_lin(c):
    c = np.asarray(c, dtype=np.float32) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055) * 255.0


def hsv(rgb):
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    mx, mn = rgb.max(-1), rgb.min(-1)
    d = mx - mn
    h = np.zeros_like(mx)
    m = d > 1e-6
    rr = m & (mx == r)
    gg = m & (mx == g) & ~rr
    bb = m & ~rr & ~gg
    h[rr] = ((g - b)[rr] / d[rr]) % 6
    h[gg] = (b - r)[gg] / d[gg] + 2
    h[bb] = (r - g)[bb] / d[bb] + 4
    return h / 6.0, np.where(mx > 1e-6, d / np.maximum(mx, 1e-6), 0), mx


def mask(rgb01, rule, feather=2):
    h, s, v = hsv(rgb01)
    lo, hi = rule["hue"]
    centre, half = (lo + hi) / 2, (hi - lo) / 2
    dist = np.abs(((h - centre) + 0.5) % 1.0 - 0.5)
    w = np.clip((half + 0.03 - dist) / 0.03, 0, 1)  # soft hue edge
    w *= np.clip((s - rule.get("sat_min", 0)) / rule.get("sat_soft", 0.04), 0, 1)
    if "sat_max" in rule:
        w *= np.clip((rule["sat_max"] - s) / 0.04, 0, 1)
    vlo, vhi = rule.get("val", [0, 1])
    w *= np.clip((v - vlo) / 0.04, 0, 1) * np.clip((vhi - v) / 0.04, 0, 1)
    img = Image.fromarray((w * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(feather))
    return np.asarray(img, dtype=np.float32) / 255.0


M_XYZ = np.array([[0.4124, 0.3576, 0.1805], [0.2126, 0.7152, 0.0722], [0.0193, 0.1192, 0.9505]], dtype=np.float32)
WHITE = np.array([0.95047, 1.0, 1.08883], dtype=np.float32)


def lin_to_lab(lin):
    xyz = (lin @ M_XYZ.T) / WHITE
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1)


def lab_to_lin(lab):
    fy = (lab[..., 0] + 16) / 116
    f = np.stack([fy + lab[..., 1] / 500, fy, fy - lab[..., 2] / 200], -1)
    xyz = np.where(f > 0.2069, f ** 3, (f - 16 / 116) / 7.787) * WHITE
    return xyz @ np.linalg.inv(M_XYZ).T.astype(np.float32)


def paint(lin, w, target_srgb, keep=0.8):
    """Recolour the weighted pixels to the target in CIE Lab: the target's hue and chroma, and its lightness plus
    `keep` x each pixel's lightness offset from the mask median, so the shading and wear read the same in every
    colour (a multiplicative scale blows a light colour out to white on the brighter panels)."""
    lab = lin_to_lab(lin)
    sel = w > 0.8
    med = float(np.median(lab[..., 0][sel])) if sel.any() else float(lab[..., 0].mean())
    tgt = lin_to_lab(to_lin(target_srgb)[None, None, :])[0, 0]
    new = np.empty_like(lab)
    new[..., 0] = np.clip(tgt[0] + keep * (lab[..., 0] - med), 0, 100)
    new[..., 1] = tgt[1]
    new[..., 2] = tgt[2]
    out = np.clip(lab_to_lin(new), 0, 1)
    return lin * (1 - w[..., None]) + out * w[..., None]


def main():
    src, out, spec = Path(sys.argv[1]), Path(sys.argv[2]), json.load(open(sys.argv[3]))
    out.mkdir(parents=True, exist_ok=True)
    srgb = np.asarray(Image.open(src).convert("RGB"), dtype=np.float32)
    lin = to_lin(srgb)
    body = mask(srgb / 255.0, spec["body"])
    if "fill_neutral" in spec["body"]:
        # light, near-grey wear streaks inside the paint (the hue of a grey pixel means nothing): take the ones that
        # lie within a few pixels of the paint mask, so separate grey islands (wheel covers, trim) stay out
        fn = spec["body"]["fill_neutral"]
        h, s, v = hsv(srgb / 255.0)
        near = np.asarray(Image.fromarray((body > 0.5).astype(np.uint8) * 255).filter(
            ImageFilter.MaxFilter(2 * fn.get("dilate", 6) + 1)), dtype=np.float32) / 255.0
        lo, hi = fn.get("val", [0.5, 0.96])
        grey = (s <= fn.get("sat_max", 0.08)) & (v >= lo) & (v <= hi)
        body = np.maximum(body, near * grey)
    roof = mask(srgb / 255.0, spec["roof"]) if "roof" in spec else np.zeros_like(body)
    roof *= 1 - body
    dbg = np.stack([body, roof, np.zeros_like(body)], -1)
    Image.fromarray((dbg * 255).astype(np.uint8)).resize((1024, 1024)).save(out / "masks.png")
    stats = {"body_px": float(body.sum()), "roof_px": float(roof.sum())}
    for name, v in spec["variants"].items():
        res = lin.copy()
        if "body" in v:
            res = paint(res, body, v["body"])
        if "roof" in v:
            res = paint(res, roof, v["roof"])
        Image.fromarray(to_srgb(res).astype(np.uint8)).save(out / f"{name}.jpg", quality=92)
        stats[name] = str(out / f"{name}.jpg")
    print(json.dumps(stats, indent=1))


if __name__ == "__main__":
    main()
