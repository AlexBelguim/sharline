"""Body-paint colour variants of a baked TRELLIS vehicle texture (plain Python 3 with numpy + Pillow, no GPU).

  python assets/props/vehicles/_trellis/recolour.py <basecolor.jpg> <out_dir> <spec.json>

spec.json: {"body": {"hue": [lo, hi], "sat_min": s, "val": [lo, hi]},          # what counts as body paint (HSV, 0-1)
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
    w *= np.clip((s - rule.get("sat_min", 0)) / 0.04, 0, 1)
    if "sat_max" in rule:
        w *= np.clip((rule["sat_max"] - s) / 0.04, 0, 1)
    vlo, vhi = rule.get("val", [0, 1])
    w *= np.clip((v - vlo) / 0.04, 0, 1) * np.clip((vhi - v) / 0.04, 0, 1)
    img = Image.fromarray((w * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(feather))
    return np.asarray(img, dtype=np.float32) / 255.0


def paint(lin, w, target_srgb):
    """Recolour the weighted pixels to the target, keeping each pixel's luminance relative to the mask median."""
    lum = lin @ np.array([0.2126, 0.7152, 0.0722], dtype=np.float32)
    med = float(np.median(lum[w > 0.8])) if (w > 0.8).any() else float(lum.mean())
    tgt = to_lin(target_srgb)
    new = tgt[None, None, :] * (lum / max(med, 1e-4))[..., None]
    return lin * (1 - w[..., None]) + new * w[..., None]


def main():
    src, out, spec = Path(sys.argv[1]), Path(sys.argv[2]), json.load(open(sys.argv[3]))
    out.mkdir(parents=True, exist_ok=True)
    srgb = np.asarray(Image.open(src).convert("RGB"), dtype=np.float32)
    lin = to_lin(srgb)
    body = mask(srgb / 255.0, spec["body"])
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
