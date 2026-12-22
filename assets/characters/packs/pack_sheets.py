"""The packs' painted sheets: panel lines, fasteners and stencils on the modules' olive cases, woven canvas with stitching and
creases on the field backpack.

    python assets/characters/packs/pack_sheets.py        (needs numpy, scipy and Pillow; writes sheets/*.png)
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "machines"))
import marks  # noqa: E402

OUT = HERE / "sheets"
Z = 1.285  # the port's height: the shapes' z is from there
SIDE = (-0.34, -0.08)  # front: the packs lie behind the body
VIEWS = {
    "module_m": {"module_m_back": ("back", (-0.17, 0.17), (Z - 0.25, Z + 0.17), None),
                 "module_m_side": ("side", SIDE, (Z - 0.25, Z + 0.17), None)},
    "module_l": {"module_l_back": ("back", (-0.17, 0.17), (Z - 0.36, Z + 0.18), None),
                 "module_l_side": ("side", SIDE, (Z - 0.36, Z + 0.18), None)},
}
CLOTH = {"field_back": ("back", (-0.21, 0.21), (Z - 0.26, Z + 0.28)), "field_side": ("side", SIDE, (Z - 0.26, Z + 0.28))}


def sheets(name):
    if name == "field":
        return [dict(image=str(OUT / f"{n}.png"), height=str(OUT / f"{n}_h.png"), face=f, u=u, v=v, on="cloth", depth=0.0035, within=None)
                for n, (f, u, v) in CLOTH.items()]
    out = marks.sheets(OUT, VIEWS[name])
    return out


def modules():
    from marks import FADED, View
    ORANGE, IVORY = (206, 92, 26), (222, 212, 188)
    m = View(OUT, VIEWS["module_m"], "module_m_back")
    for s in (1, -1):
        m.line((s * 0.060, Z + 0.088), (s * 0.118, Z + 0.088), (s * 0.118, Z + 0.020), (s * 0.104, Z + 0.006), (s * 0.104, Z - 0.070), (s * 0.118, Z - 0.084),
               (s * 0.118, Z - 0.152), (s * 0.060, Z - 0.152))
        m.line((s * 0.064, Z - 0.030), (s * 0.104, Z - 0.030), w=0.0010)
        m.dots(*[(s * 0.112, Z + q) for q in (0.078, 0.028, -0.092, -0.144)], *[(s * 0.070, Z + q) for q in (0.080, -0.144)], r=0.0026)
        m.slot(s * 0.082, Z + 0.052, 0.012, 0.0022), m.slot(s * 0.082, Z + 0.044, 0.012, 0.0022), m.slot(s * 0.082, Z + 0.036, 0.012, 0.0022)
    m.write(-0.086, Z - 0.094, "DM-2", 0.0125, IVORY), m.write(-0.086, Z - 0.112, "64 PB", 0.0065, IVORY)
    m.hazard(0.066, Z - 0.112, 3, w=0.0085, h=0.013, rgb=ORANGE)
    m.write(0.084, Z - 0.054, "LINK SAFE", 0.0055, FADED)
    m.save()
    q = View(OUT, VIEWS["module_l"], "module_l_back")
    for s in (1, -1):
        q.line((s * 0.116, Z + 0.100), (s * 0.128, Z + 0.088), (s * 0.128, Z - 0.200), (s * 0.112, Z - 0.216))
        q.line((s * 0.020, Z - 0.270), (s * 0.076, Z - 0.270), (s * 0.076, Z - 0.306), w=0.0010)
        q.line((s * 0.030, Z + 0.118), (s * 0.070, Z + 0.118), (s * 0.076, Z + 0.126), w=0.0010)
        q.dots(*[(s * 0.121, Z + v) for v in (0.070, 0.0, -0.110, -0.180)], (s * 0.114, Z - 0.276), (s * 0.064, Z - 0.300), r=0.0026)
    q.write(-0.048, Z - 0.287, "DM-4", 0.0125, IVORY)
    q.hazard(0.030, Z - 0.294, 3, w=0.0085, h=0.013, rgb=ORANGE)
    q.write(0.0, Z + 0.128, "CAGE LOCKED", 0.0060, FADED)
    q.save()
    for n, views, v0, v1 in (("module_m_side", VIEWS["module_m"], -0.18, 0.09), ("module_l_side", VIEWS["module_l"], -0.31, 0.12)):
        s = View(OUT, views, n)
        s.line((-0.135, Z + v1), (-0.135, Z + v0), w=0.0010)
        s.line((-0.150, Z + v1 - 0.012), (-0.232, Z + v1 - 0.012), w=0.0010)
        s.line((-0.150, Z + v0 + 0.012), (-0.232, Z + v0 + 0.012), w=0.0010)
        s.dots((-0.128, Z + v1 - 0.02), (-0.128, Z + v0 + 0.02), (-0.238, Z + v1 - 0.02), (-0.238, Z + v0 + 0.02), r=0.0026)
        s.save()


def canvas():
    """Olive canvas: the weave, worn high spots, creases that gather at the straps, double stitching along the hems."""
    import numpy as np
    from PIL import Image, ImageDraw
    from scipy.ndimage import gaussian_filter
    M = 4200
    for n, (_, (u0, u1), (v0, v1)) in CLOTH.items():
        W, H = int((u1 - u0) * M), int((v1 - v0) * M)
        rng = np.random.default_rng(3 if "back" in n else 4)
        yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
        nz = lambda s, a=1.0: (lambda g: g / g.std() * a)(gaussian_filter(rng.standard_normal((H, W)).astype(np.float32), s))  # noqa: E731
        weave = np.sin(xx * 2 * np.pi / 5.0) * np.sin(yy * 2 * np.pi / 5.0)
        folds = nz((26, 70)) * 0.55 + nz((44, 100)) * 0.6 + nz((90, 36)) * 0.45
        ridge = np.clip(folds, -2.2, 2.2)
        h = 0.5 + 0.15 * ridge + 0.022 * weave + 0.015 * nz(22)
        tone = 1.0 + 0.04 * nz(90) + 0.018 * nz(5) + 0.05 * weave + 0.06 * np.clip(ridge, 0, 2) - 0.08 * np.clip(-ridge, 0, 2)
        base = np.array([88, 83, 46], np.float32)[None, None] * tone[..., None]
        fade = np.clip(nz(45) - 0.6, 0, 1.5)[..., None] * 0.10
        base = base * (1 - fade) + np.array([122, 114, 72], np.float32) * fade
        img = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8))
        hi = Image.fromarray(np.clip(h * 255, 0, 255).astype(np.uint8))
        d, g = ImageDraw.Draw(img), ImageDraw.Draw(hi)

        def stitch(a, b):
            (xa, ya), (xb, yb) = [((u - u0) * M, (v1 - v) * M) for u, v in (a, b)]
            ln = max(1.0, np.hypot(xb - xa, yb - ya))
            for i in range(int(ln // 15)):
                t0, t1 = i * 15 / ln, (i * 15 + 9) / ln
                seg = [(xa + (xb - xa) * t, ya + (yb - ya) * t) for t in (t0, t1)]
                d.line(seg, fill=(142, 130, 86), width=4)
                g.line(seg, fill=70, width=5)

        def hem(*pts):
            for a, b in zip(pts, pts[1:]):
                stitch(a, b)
                stitch((a[0] * 0.965, a[1] + 0.006), (b[0] * 0.965, b[1] + 0.006))

        if "back" in n:
            hem((-0.118, Z + 0.098), (-0.118, Z - 0.018), (0.118, Z - 0.018), (0.118, Z + 0.098))
            hem((-0.088, Z - 0.068), (-0.088, Z - 0.114), (0.088, Z - 0.114), (0.088, Z - 0.068))
            hem((-0.088, Z - 0.128), (-0.088, Z - 0.205), (0.088, Z - 0.205), (0.088, Z - 0.128))
        else:
            hem((-0.140, Z + 0.09), (-0.140, Z - 0.02)), hem((-0.232, Z - 0.104), (-0.152, Z - 0.104))
            hem((-0.226, Z - 0.116), (-0.226, Z - 0.198), (-0.158, Z - 0.198), (-0.158, Z - 0.116))
        img.convert("RGBA").save(OUT / f"{n}.png")
        hi.save(OUT / f"{n}_h.png")


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    modules()
    canvas()
